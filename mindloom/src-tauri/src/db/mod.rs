use rusqlite::{Connection, Result as SqlResult};
use std::path::Path;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(handle: tauri::AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let db_path = handle.path_resolver().app_data_dir()
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join("mindloom.db");
        
        // Ensure the directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).unwrap_or_default();
        }
        
        let conn = Connection::open(&db_path)?;
        
        // Create tables with corrected syntax - removed comments from CREATE TABLE statements
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS capture_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
                event_type TEXT NOT NULL,
                app_name TEXT,
                content TEXT,
                metadata TEXT,
                vector BLOB -- for semantic search
            );
            
            CREATE TABLE IF NOT EXISTS session_metadata (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                start_time DATETIME DEFAULT CURRENT_TIMESTAMP,
                end_time DATETIME,
                context_summary TEXT
            );
            
            CREATE TABLE IF NOT EXISTS session_context (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER REFERENCES session_metadata(id),
                event_id INTEGER REFERENCES capture_events(id),
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            
            CREATE TABLE IF NOT EXISTS obsidian_notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT UNIQUE NOT NULL,
                title TEXT NOT NULL,
                content_sample TEXT,
                vector BLOB, -- for semantic search
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            
            CREATE VIRTUAL TABLE IF NOT EXISTS capture_events_fts USING fts5(
                event_type,
                app_name,
                content,
                metadata
            );
            "#
        )?;
        
        Ok(Database { conn })
    }
    
    pub fn new_from_path(db_path: &std::path::Path) -> Result<Self, Box<dyn std::error::Error>> {
        let conn = Connection::open(&db_path)?;
        
        // Create tables with corrected syntax - removed comments from CREATE TABLE statements
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS capture_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
                event_type TEXT NOT NULL,
                app_name TEXT,
                content TEXT,
                metadata TEXT,
                vector BLOB -- for semantic search
            );
            
            CREATE TABLE IF NOT EXISTS session_metadata (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                start_time DATETIME DEFAULT CURRENT_TIMESTAMP,
                end_time DATETIME,
                context_summary TEXT
            );
            
            CREATE TABLE IF NOT EXISTS session_context (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER REFERENCES session_metadata(id),
                event_id INTEGER REFERENCES capture_events(id),
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            
            CREATE TABLE IF NOT EXISTS obsidian_notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT UNIQUE NOT NULL,
                title TEXT NOT NULL,
                content_sample TEXT,
                vector BLOB, -- for semantic search
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            
            CREATE VIRTUAL TABLE IF NOT EXISTS capture_events_fts USING fts5(
                event_type,
                app_name,
                content,
                metadata
            );
            "#
        )?;
        
        Ok(Database { conn })
    }
    
    pub fn get_connection(&self) -> &Connection {
        &self.conn
    }
    
    pub fn get_connection_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }
}

pub fn init_db(handle: tauri::AppHandle) -> SqlResult<()> {
    let db_path = handle.path_resolver().app_data_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("mindloom.db");
    
    // Ensure the directory exists
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).unwrap_or_default();
    }
    
    let conn = Connection::open(&db_path)?;
    
    // Create tables with corrected syntax - removed comments from CREATE TABLE statements
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS capture_events (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
            event_type TEXT NOT NULL,
            app_name TEXT,
            content TEXT,
            metadata TEXT,
            vector BLOB -- for semantic search
        );
        
        CREATE TABLE IF NOT EXISTS session_metadata (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            start_time DATETIME DEFAULT CURRENT_TIMESTAMP,
            end_time DATETIME,
            context_summary TEXT
        );
        
        CREATE TABLE IF NOT EXISTS session_context (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER REFERENCES session_metadata(id),
            event_id INTEGER REFERENCES capture_events(id),
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        
        CREATE TABLE IF NOT EXISTS obsidian_notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            path TEXT UNIQUE NOT NULL,
            title TEXT NOT NULL,
            content_sample TEXT,
            vector BLOB, -- for semantic search
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        
        CREATE VIRTUAL TABLE IF NOT EXISTS capture_events_fts USING fts5(
            event_type,
            app_name,
            content,
            metadata
        );
        "#
    )?;
    
    Ok(())
}

pub fn save_context_item(
    db: &Database,
    event_type: &str,
    app_name: Option<&str>,
    content: &str,
    metadata: Option<&str>
) -> SqlResult<i64> {
    let conn = db.get_connection_mut();
    
    let mut stmt = conn.prepare_cached(
        "INSERT INTO capture_events (event_type, app_name, content, metadata) VALUES (?, ?, ?, ?)"
    )?;
    
    let result = stmt.insert((event_type, app_name, content, metadata))?;
    Ok(result)
}

pub fn get_context_items(conn: &Connection, limit: i32) -> SqlResult<Vec<(i64, String, String, String)>> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, event_type, app_name, content FROM capture_events ORDER BY timestamp DESC LIMIT ?"
    )?;
    
    let rows = stmt.query_map([limit], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?
        ))
    })?;
    
    let mut results = Vec::new();
    for row in rows
        .map_err(|e| rusqlite::Error::from(e))?
        .flatten() {
        results.push(row);
    }
    
    Ok(results)
}

pub fn get_context_items_by_type(conn: &Connection, event_type: &str, limit: i32) -> SqlResult<Vec<(i64, String, String, String)>> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, event_type, app_name, content FROM capture_events WHERE event_type = ? ORDER BY timestamp DESC LIMIT ?"
    )?;
    
    let rows = stmt.query_map([event_type, limit], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?
        ))
    })?;
    
    let mut results = Vec::new();
    for row in rows
        .map_err(|e| rusqlite::Error::from(e))?
        .flatten() {
        results.push(row);
    }
    
    Ok(results)
}

pub fn insert_fts_content(conn: &mut Connection, id: i64, event_type: &str, app_name: Option<&str>, content: &str) -> SqlResult<()> {
    let mut stmt = conn.prepare_cached(
        "INSERT INTO capture_events_fts(docid, event_type, app_name, content) VALUES (?, ?, ?, ?)"
    )?;
    
    stmt.execute([id, event_type, app_name.unwrap_or(""), content])?;
    Ok(())
}

pub fn search_context(conn: &Connection, query: &str, limit: i32) -> SqlResult<Vec<(i64, String, String, String)>> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, event_type, app_name, content FROM capture_events_fts WHERE capture_events_fts MATCH ? ORDER BY rank LIMIT ?"
    )?;
    
    let rows = stmt.query_map([query, limit], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?
        ))
    })?;
    
    let mut results = Vec::new();
    for row in rows
        .map_err(|e| rusqlite::Error::from(e))?
        .flatten() {
        results.push(row);
    }
    
    Ok(results)
}

pub fn search_context_with_vectors(conn: &Connection, query_embedding: &[f32], limit: i32) -> SqlResult<Vec<(i64, String, String, String)>> {
    // This is a placeholder for vector search functionality
    // In a real implementation this would use cosine similarity with BLOB vectors
    Ok(Vec::new())
}