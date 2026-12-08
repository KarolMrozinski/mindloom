// src-tauri/src/capture/mod.rs

use std::sync::Arc;
use std::time::{Duration, SystemTime};
use crate::db::{ContextRecord, establish_connection, insert_context_record};
use crate::privacy::redact_text;
use crate::llm::{process_context_with_lm_studio, LLMContext};
use crate::obsidian::save_to_obsidian;
use crate::config::Config;

pub struct CaptureEngine {
    config: Arc<Config>,
}

impl CaptureEngine {
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    // Main capture loop function
    pub async fn start_capture_loop(&self) -> Result<(), Box<dyn std::error::Error>> {
        let conn = establish_connection()?;
        
        loop {
            // Take screenshot and capture clipboard
            if let Ok(record) = self.capture_context().await {
                // Insert into database with FTS index
                insert_context_record(&conn, &record)?;
                
                // Process context with LLM
                let llm_context = LLMContext {
                    window_title: record.window_title.clone(),
                    process_name: record.process_name.clone(),
                    extracted_text: record.extracted_text.clone(),
                    clipboard_content: record.clipboard_content.clone(),
                };

                if let Ok(response) = process_context_with_lm_studio(&llm_context, &self.config.lm_studio_base_url).await {
                    // Save to Obsidian vault
                    save_to_obsidian(
                        &response,
                        &self.config.obsidian_vault_path,
                        &record.window_title,
                        &record.process_name,
                    )?;
                }
            }

            tokio::time::sleep(Duration::from_secs(self.config.capture_interval_seconds)).await;
        }
    }

    async fn capture_context(&self) -> Result<ContextRecord, Box<dyn std::error::Error>> {
        // In a real implementation this would:
        // 1. Get active window title and process name
        // 2. Take screenshot if needed (with deduplication)
        // 3. Capture clipboard content
        
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)?
            .as_secs() as i64;

        // Placeholder implementation - in real app this would be actual system calls
        let window_title = "Placeholder Window".to_string();
        let process_name = "placeholder.exe".to_string();

        // For now, use placeholder content
        let extracted_text = format!("This is captured context from {}. Content was processed at {}.", 
                                    &window_title, timestamp);
        
        // Redact sensitive data based on excluded apps
        let redacted_text = redact_text(&extracted_text, &self.config.excluded_apps);

        Ok(ContextRecord {
            id: None,
            timestamp,
            window_title,
            process_name,
            screenshot_path: None,
            clipboard_content: Some("Clipboard content".to_string()),
            extracted_text: redacted_text,
            summary: None, // Will be filled by LLM
        })
    }
}