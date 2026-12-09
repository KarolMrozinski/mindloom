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
    db: Database,
    privacy_engine: PrivacyEngine,
    is_running: Arc<Mutex<bool>>,
}

impl Clone for CaptureEngine {
    fn clone(&self) -> Self {
        Self {
            db: self.db.clone(),
            privacy_engine: self.privacy_engine.clone(),
            is_running: self.is_running.clone(),
        }
    }
}

impl CaptureEngine {
    pub fn new(db: Database, privacy_engine: PrivacyEngine) -> Self {
        Self {
            db,
            privacy_engine,
            is_running: Arc::new(Mutex::new(false)),
        }
    }

    /// Start the capture engine loop
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut is_running = self.is_running.lock().await;
        
        if *is_running {
            return Ok(()); // Already running
        }
        
        *is_running = true;
        drop(is_running);

        // Spawn the background task
        let db_clone = self.db.clone();
        let privacy_engine_clone = self.privacy_engine.clone();
        let is_running_clone = self.is_running.clone();

        tokio::spawn(async move {
            loop {
                {
                    let running = is_running_clone.lock().await;
                    if !*running {
                        break;
                    }
                    drop(running);
                }

                // Capture screen and clipboard
                if let Err(e) = Self::capture_cycle(&db_clone, &privacy_engine_clone).await {
                    eprintln!("Capture cycle error: {}", e);
                }

                // Wait for next capture interval (5 seconds)
                sleep(Duration::from_secs(5)).await;
            }
        });

        Ok(())
    }

    /// Single capture cycle - captures screen and clipboard
    async fn capture_cycle(
        db: &Database, 
        privacy_engine: &PrivacyEngine
    ) -> Result<(), Box<dyn std::error::Error>> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Capture screen (simplified implementation)  
        let mut metadata = HashMap::new();
        
        // Try to capture clipboard content
        if let Ok(mut clipboard) = Clipboard::new() {
            match clipboard.get_text() {
                Ok(text_content) => {
                    // Clean the text with privacy engine
                    let clean_text = privacy_engine.clean_text(&text_content);
                    
                    // Store clipboard event  
                    db.store_clipboard_event(timestamp, clean_text.clone(), None).await?;
                    
                    // Also store as capture event for context 
                    metadata.insert("source".to_string(), serde_json::Value::String("clipboard".to_string()));
                    
                    let mut event_metadata = HashMap::<String, serde_json::Value>::new();
                    event_metadata.insert("app".to_string(), serde_json::Value::String("clipboard".to_string()));
                    event_metadata.insert("content_type".to_string(), serde_json::Value::String("text".to_string()));

                    db.store_capture_event(
                        timestamp,
                        clean_text.clone(),
                        "clipboard".to_string(),
                        Some("clipboard".to_string()),
                        event_metadata
                    ).await?;
                }
                Err(e) => {
                    eprintln!("Clipboard capture error: {}", e);
                }
            }
        }

        // Simulate screen capture (in a real implementation this would use xcap or similar)
        let screen_content = "Screen capture content - This is simulated data for demonstration purposes.".to_string();
        
        // Clean content with privacy engine
        let clean_screen_content = privacy_engine.clean_text(&screen_content);
        
        metadata.insert("source".to_string(), serde_json::Value::String("screen".to_string()));
        
        let mut event_metadata = HashMap::<String, serde_json::Value>::new();
        event_metadata.insert("app".to_string(), serde_json::Value::String("simulated_screen_capture".to_string()));
        event_metadata.insert("content_type".to_string(), serde_json::Value::String("screen_capture".to_string()));

        db.store_capture_event(
            timestamp,
            clean_screen_content.clone(),
            "screen".to_string(),
            Some("simulated_screen_capture".to_string()),
            event_metadata
        ).await?;

        Ok(())
    }

    /// Stop the capture engine 
    pub async fn stop(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut is_running = self.is_running.lock().await;
        *is_running = false;
        Ok(())
    }
}