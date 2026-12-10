use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};
use arboard::Clipboard;

use crate::db::Database;
use crate::privacy::PrivacyEngine;

#[derive(Debug, Clone)]
pub struct CaptureEvent {
    pub id: i64,
    pub timestamp: u64,
    pub content: String,
    pub event_type: String,
    pub metadata: HashMap<String, serde_json::Value>,
    pub app_name: Option<String>,
}

pub struct CaptureEngine {
    db_path: std::path::PathBuf,
    privacy_engine: PrivacyEngine,
    is_running: Arc<Mutex<bool>>,
}

impl Clone for CaptureEngine {
    fn clone(&self) -> Self {
        Self {
            db_path: self.db_path.clone(),
            privacy_engine: self.privacy_engine.clone(),
            is_running: self.is_running.clone(),
        }
    }
}

impl CaptureEngine {
    pub fn new(handle: tauri::AppHandle, privacy_engine: PrivacyEngine) -> Result<Self, Box<dyn std::error::Error>> {
        let db_path = handle.path_resolver().app_data_dir()
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join("mindloom.db");
        
        // Ensure the directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).unwrap_or_default();
        }
        
        Ok(Self {
            db_path,
            privacy_engine,
            is_running: Arc::new(Mutex::new(false)),
        })
    }

    pub async fn start(&self, interval_seconds: u64) -> Result<(), Box<dyn std::error::Error>> {
        let mut is_running = self.is_running.lock().await;
        if *is_running {
            return Ok(()); // Already running
        }
        
        *is_running = true;
        drop(is_running);

        // Spawn the background task
        let db_path_clone = self.db_path.clone();
        let privacy_engine_clone = self.privacy_engine.clone();
        let interval_duration = Duration::from_secs(interval_seconds);
        
        tokio::spawn(async move {
            loop {
                if let Err(e) = CaptureEngine::capture_loop(&db_path_clone, &privacy_engine_clone).await {
                    eprintln!("Capture loop error: {}", e);
                }
                
                sleep(interval_duration).await;
            }
        });

        Ok(())
    }

    async fn capture_loop(db_path: &std::path::PathBuf, privacy_engine: &PrivacyEngine) -> Result<(), Box<dyn std::error::Error>> {
        // Initialize database connection
        let db = Database::new_from_path(db_path)?;
        
        let mut clipboard = Clipboard::new()?;
        let current_clipboard_content = clipboard.get_text().unwrap_or_else(|_| String::new());
        
        let window_title = get_active_window_title();
        let app_name = get_active_app_name();
        
        // Create and save context item
        let capture_event = CaptureEvent {
            id: 0,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            content: current_clipboard_content,
            event_type: "clipboard".to_string(),
            metadata: HashMap::new(),
            app_name: Some(app_name),
        };

        // Privacy redaction
        let privacy_redacted = privacy_engine.redact(&capture_event.content);
        
        // Save to database
        db.save_context_item(
            &capture_event.event_type,
            capture_event.app_name.as_deref(),
            &privacy_redacted,
            None,  // No metadata for clipboard events
        )?;
        
        Ok(())
    }

    pub async fn stop(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut is_running = self.is_running.lock().await;
        *is_running = false;
        Ok(())
    }
}

// Helper functions - these would actually implement platform-specific calls
fn get_active_window_title() -> String {
    // Placeholder implementation
    "Active Window".to_string()
}

fn get_active_app_name() -> String {
    // Placeholder implementation  
    "Unknown App".to_string()
}