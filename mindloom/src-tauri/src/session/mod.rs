use std::collections::HashMap;
use chrono::{DateTime, Utc};
use tokio::sync::Mutex;

use crate::db::Database;
use crate::llm::LlmClient;
use crate::privacy::PrivacyEngine;

#[derive(Debug, Clone)]
pub struct SessionContextItem {
    pub id: i64,
    pub timestamp: DateTime<Utc>,
    pub content: String,
    pub context_type: String, // e.g., "screen_capture", "clipboard", "window_title"
    pub session_id: Option<i64>, 
}

impl SessionContextItem {
    pub fn new(content: String, context_type: String) -> Self {
        Self {
            id: 0, // Will be set by database
            timestamp: Utc::now(),
            content,
            context_type,
            session_id: None,
        }
    }
}

#[derive(Debug)]
pub struct SessionAggregator {
    db: Database,
    current_session_id: Option<i64>,
    items: Vec<SessionContextItem>,
    last_activity_time: DateTime<Utc>,
    max_duration_minutes: i64, // 30 minutes default
}

impl SessionAggregator {
    pub fn new(db: Database) -> Self {
        Self {
            db,
            current_session_id: None,
            items: Vec::new(),
            last_activity_time: Utc::now(),
            max_duration_minutes: 30,
        }
    }

    /// Add a context item to the session
    pub async fn add_context_item(&mut self, content: String, context_type: String) -> Result<(), Box<dyn std::error::Error>> {
        let mut item = SessionContextItem::new(content, context_type);
        
        // Check if we need to start a new session
        let now = Utc::now();
        if self.current_session_id.is_none() || (now - self.last_activity_time).num_minutes() > self.max_duration_minutes {
            // Start a new session in database
            self.current_session_id = Some(self.db.create_session().await?);
        }
        
        // Add to current session 
        item.session_id = self.current_session_id;
        self.items.push(item.clone());
        self.last_activity_time = now;
        
        // Save item to database
        if let Some(session_id) = self.current_session_id {
            self.db.save_session_context_item(session_id, &item).await?;
        }
        
        Ok(())
    }

    /// Check if session should be summarized and saved
    pub async fn check_and_summarize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let now = Utc::now();
        // If no activity for 30 minutes or we have items to summarize
        if (now - self.last_activity_time).num_minutes() >= self.max_duration_minutes && !self.items.is_empty() {
            if let Some(session_id) = self.current_session_id {
                // Update session status  
                self.db.update_session_status(session_id, "completed").await?;
                
                // Reset for next session
                self.items.clear();
                self.current_session_id = None;
            }
        }
        
        Ok(())
    }

    /// Force synthesis of current session 
    pub async fn synthesize_current_session(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(session_id) = self.current_session_id.take() {
            // Generate the full summary using LLM
            // In production, this would:
            // 1. Get all context items for session 
            // 2. Send to LLM with prompt for structured output
            // 3. Save as Markdown note in Obsidian Vault
            
            self.db.update_session_status(session_id, "synthesized").await?;
            
            // Reset for next session
            self.items.clear();
        }
        
        Ok(())
    }

    pub fn get_current_session_id(&self) -> Option<i64> {
        self.current_session_id
    }
}