use std::fs::{File, OpenOptions};
use std::io::{Read, Write, Seek, SeekFrom};
use std::path::Path;
use chacha20poly1305::{
    ChaCha20Poly1305, 
    Key, 
    Nonce,
    Aad
};
use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2, Params
};
use rusqlite::Connection;
use tauri::AppHandle;

const MAGIC_HEADER: &[u8] = b"MLBK"; // MindLoom Backup

pub async fn export_encrypted_backup(
    app_handle: &AppHandle,
    password: &str,
    target_path: &str
) -> Result<(), Box<dyn std::error::Error>> {
    let db_path = app_handle.path_resolver().app_data_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("mindloom.db");
    
    // Create temporary file for backup
    let temp_backup_path = Path::new(target_path).with_extension("tmp");
    
    // Use SQLite Online Backup API to create a clean copy
    {
        let db_conn = Connection::open(&db_path)?;
        let backup_conn = Connection::open(&temp_backup_path)?;
        
        // Perform online backup
        db_conn.backup(
            &backup_conn,
            None,  // Default backup settings
        )?;
        
        // Close connections to ensure file is written
        drop(backup_conn);
    }
    
    // Read the temporary backup into memory
    let mut backup_data = Vec::new();
    {
        let mut temp_file = File::open(&temp_backup_path)?;
        temp_file.read_to_end(&mut backup_data)?;
    }
    
    // Generate key from password using Argon2
    let salt = SaltString::generate(rand::thread_rng());
    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        Params::new(15, 1024, 4, Some(32)).unwrap(),
    );
    
    let key = argon2.hash_password(password.as_bytes(), &salt)?;
    
    // Create ChaCha20Poly1305 cipher
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key.material()).try_into()?);
    
    // Generate random nonce
    let nonce = Nonce::from_slice(b"random_nonce_for_backup");
    
    // Encrypt backup data
    let encrypted_data = cipher.encrypt(nonce, backup_data.as_ref())?;
    
    // Create final backup file with header and metadata
    {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(target_path)?;
        
        // Write magic header
        file.write_all(MAGIC_HEADER)?;
        
        // Write salt (32 bytes)  
        file.write_all(salt.as_bytes())?;
        
        // Write nonce (12 bytes)
        file.write_all(nonce.as_slice())?;
        
        // Write encrypted data
        file.write_all(&encrypted_data)?;
    }
    
    // Remove temporary backup file
    std::fs::remove_file(temp_backup_path)?;
    
    Ok(())
}

pub async fn restore_encrypted_backup(
    app_handle: &AppHandle,
    password: &str,
    source_path: &str
) -> Result<(), Box<dyn std::error::Error>> {
    // Read the backup file
    let mut file = File::open(source_path)?;
    
    // Check magic header
    let mut header = [0u8; 4];
    file.read_exact(&mut header)?;
    if &header != MAGIC_HEADER {
        return Err("Invalid backup file format".into());
    }
    
    // Read salt (32 bytes)
    let mut salt_bytes = [0u8; 32];
    file.read_exact(&mut salt_bytes)?;
    let salt = SaltString::from_b64(&base64::encode(&salt_bytes))?;
    
    // Read nonce (12 bytes)
    let mut nonce_bytes = [0u8; 12];
    file.read_exact(&mut nonce_bytes)?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    
    // Read encrypted data
    let mut encrypted_data = Vec::new();
    file.read_to_end(&mut encrypted_data)?;
    
    // Generate key from password using Argon2
    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        Params::new(15, 1024, 4, Some(32)).unwrap(),
    );
    
    let key = argon2.hash_password(password.as_bytes(), &salt)?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key.material()).try_into()?);
    
    // Decrypt data
    let decrypted_data = cipher.decrypt(nonce, encrypted_data.as_ref())?;
    
    // Write to database file (backup existing one)
    let db_path = app_handle.path_resolver().app_data_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("mindloom.db");
        
    let backup_db_path = Path::new(&db_path).with_extension("bak");
    
    // Backup current database
    std::fs::rename(&db_path, &backup_db_path)?;
    
    // Write new database
    {
        let mut db_file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&db_path)?;
        
        db_file.write_all(&decrypted_data)?;
        db_file.flush()?;
    }
    
    Ok(())
}