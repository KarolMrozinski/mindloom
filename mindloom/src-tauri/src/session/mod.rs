use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

use crate::db::Database;
use crate::llm::LlmClient;
use crate::privacy::PrivacyEngine;

#[derive(Debug, Clone)]
pub struct SessionContextItem {
    pub id: i64,
    pub timestamp: u64,
    pub content: String,
    pub context_type: String, // "screen", "clipboard", "window"
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct Session {
    pub id: i64,
    pub start_time: u64,
    pub end_time: Option<u64>,
    pub title: String,
    pub items: Vec<SessionContextItem>,
    pub apps_used: Vec<String>,
    pub duration_mins: u32, // calculated
}

pub struct SessionAggregator {
    db: Database,
    llm_client: LlmClient,
    privacy_engine: PrivacyEngine,
    active_sessions: Mutex<HashMap<i64, Session>>,
}

impl SessionAggregator {
    pub fn new(db: Database, llm_client: LlmClient, privacy_engine: PrivacyEngine) -> Self {
        Self {
            db,
            llm_client,
            privacy_engine,
            active_sessions: Mutex::new(HashMap::new()),
        }
    }

    /// Start a new session or continue existing one
    pub async fn start_session(&self, title: &str) -> Result<i64, Box<dyn std::error::Error>> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
            
        // Create new session in database
        let session_id = self.db.create_session(title, now).await?;
        
        // Initialize active session
        let mut sessions = self.active_sessions.lock().await;
        sessions.insert(
            session_id,
            Session {
                id: session_id,
                start_time: now,
                end_time: None,
                title: title.to_string(),
                items: Vec::new(),
                apps_used: Vec::new(),
                duration_mins: 0,
            }
        );
        
        Ok(session_id)
    }

    /// Add context item to current session
    pub async fn add_context_item(
        &self, 
        session_id: i64, 
        content: String, 
        context_type: &str,
        metadata: HashMap<String, serde_json::Value>
    ) -> Result<(), Box<dyn std::error::Error>> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
            
        // Store in database
        self.db.store_session_context(session_id, content.clone(), context_type.to_string(), metadata.clone()).await?;
        
        // Update active session if exists
        let mut sessions = self.active_sessions.lock().await;
        if let Some(session) = sessions.get_mut(&session_id) {
            let item = SessionContextItem {
                id: 0,
                timestamp: now,
                content,
                context_type: context_type.to_string(),
                metadata,
            };
            
            session.items.push(item);
            
            // Add app to used apps if not already present
            if let Some(app_name) = metadata.get("app").and_then(|v| v.as_str()) {
                if !session.apps_used.contains(&app_name.to_string()) {
                    session.apps_used.push(app_name.to_string());
                }
            }
        }
        
        Ok(())
    }

    /// Check if we should create a new session due to context change or time limit
    pub async fn check_session_boundary(
        &self, 
        current_context: &str,
        app_name: Option<&str>
    ) -> Result<Option<i64>, Box<dyn std::error::Error>> {
        let mut sessions = self.active_sessions.lock().await;
        
        // Check if we should start a new session (time limit or context change)
        if !sessions.is_empty() {
            for (_, session) in sessions.iter_mut() {
                // If it's been more than 30 minutes, create a new one
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                    
                if now - session.start_time > 1800 { // 30 minutes in seconds
                    return Ok(Some(session.id));
                }
                
                // Check for context change (simple keyword matching)
                let current_keywords = ["project", "task", "work", "meeting", "code"];
                let session_keywords = [
                    "design", 
                    "research",
                    "development", 
                    "planning"
                ];
                
                let has_context_change = current_keywords.iter().any(|kw| current_context.to_lowercase().contains(kw))
                    && session_keywords.iter().any(|kw| session.title.to_lowercase().contains(kw));
                    
                if has_context_change {
                    return Ok(Some(session.id));
                }
            }
        }
        
        Ok(None)
    }

    /// Synthesize and save the complete session note
    pub async fn synthesize_session(
        &self, 
        session_id: i64,
        obsidian_engine: &crate::obsidian::ObsidianEngine
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut sessions = self.active_sessions.lock().await;
        
        if let Some(session) = sessions.get(&session_id) {
            // Get all context items for this session from DB
            let context_items = self.db.get_session_context(session_id).await?;
            
            if !context_items.is_empty() {
                // Prepare prompt to create a comprehensive summary note 
                let mut content_builder = String::new();
                
                for item in &context_items {
                    content_builder.push_str(&format!("{}: {}\n\n", item.timestamp, item.content));
                }
                
                let prompt = format!(
                    "Based on this activity log from my working session, create a comprehensive markdown note:
                    
                    Session Context:
                    {}
                    
                    Please create a structured note with:
                    1. A meaningful title based on the main topic
                    2. YAML frontmatter including tags (session, summary), apps_used list, duration_mins, project name if any
                    3. Executive summary of what was accomplished 
                    4. Key insights or findings
                    5. Any code snippets extracted
                    6. References to other notes using [[NoteName]] syntax
                    
                    Format the response as a complete markdown document with proper YAML frontmatter.",
                    content_builder
                );
                
                // Generate note content via LLM
                let response = self.llm_client.chat(&prompt).await?;
                
                // Save to Obsidian (this will use session metadata for file naming)
                if let Err(e) = obsidian_engine.save_session_note(
                    &response,
                    session_id, 
                    context_items
                ).await {
                    eprintln!("Error saving session note: {}", e);
                }
            }
            
            // Remove from active sessions
            sessions.remove(&session_id);
        }
        
        Ok(())
    }

    /// Get current active session info
    pub async fn get_active_session_info(&self) -> Vec<Session> {
        let sessions = self.active_sessions.lock().await;
        sessions.values().cloned().collect()
    }
}