use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::db::SessionContextItem;

#[derive(Debug)]
pub struct ObsidianConfig {
    pub vault_path: String,
}

#[derive(Debug)]
pub struct ObsidianEngine {
    config: ObsidianConfig,
}

impl ObsidianEngine {
    pub fn new(config: &ObsidianConfig) -> Result<Self, Box<dyn std::error::Error>> {
        // Validate that the vault path exists
        if !Path::new(&config.vault_path).exists() {
            return Err(format!("Obsidian vault path does not exist: {}", config.vault_path).into());
        }

        Ok(Self {
            config: config.clone(),
        })
    }

    /// Save a session note to Obsidian vault 
    pub async fn save_session_note(
        &self,
        content: &str,  
        session_id: i64,
        context_items: Vec<SessionContextItem>
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Create the file path for this session note
        let now = chrono::Utc::now();
        let date_str = now.format("%Y-%m-%d").to_string();
        let time_str = now.format("%H-%M-%S").to_string();
        
        // Extract a meaningful title from context items or use default
        let title = self.extract_session_title(&context_items, &date_str);
        
        // Format the filename  
        let filename = format!("{}.md", self.sanitize_filename(&format!("{} - {}", date_str, title)));
        
        // Create directory structure for session notes (e.g., MindLoom/Sessions/)
        let note_path = Path::new(&self.config.vault_path)
            .join("MindLoom")
            .join("Sessions") 
            .join(&filename);
            
        // Ensure directories exist
        if let Some(parent) = note_path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Create the full markdown content with YAML frontmatter
        let markdown_content = self.create_session_markdown(content, &title, session_id, context_items);

        // Write to file
        fs::write(&note_path, markdown_content)?;

        Ok(())
    }
    
    /// Extract a meaningful title from session context items
    fn extract_session_title(&self, context_items: &[SessionContextItem], default_date: &str) -> String {
        // Look for project or task related keywords in content 
        let mut projects = Vec::new();
        let mut tasks = Vec::new();
        
        for item in context_items {
            let lower_content = item.content.to_lowercase();
            
            if lower_content.contains("project") || lower_content.contains("work") {
                projects.push(&item.content);
            }
            
            if lower_content.contains("task") || lower_content.contains("todo") {
                tasks.push(&item.content); 
            }
        }
        
        // Prefer project or task name over date
        if !projects.is_empty() {
            return format!("Project: {}", self.extract_simple_title(projects[0]));
        } else if !tasks.is_empty() {
            return format!("Task: {}", self.extract_simple_title(tasks[0])); 
        }
        
        // Fallback to date with simple description  
        default_date.to_string()
    }

    /// Simple title extraction helper
    fn extract_simple_title(&self, content: &str) -> String {
        let mut words = content.split_whitespace();
        if let Some(first_word) = words.next() {
            return first_word.to_string(); // Return first word as simple title
        }
        
        "Session".to_string()
    }

    /// Sanitize filename for filesystem compatibility  
    fn sanitize_filename(&self, name: &str) -> String {
        let mut result = name.to_string();
        
        // Replace invalid characters with underscore
        result = result.chars().map(|c| {
            match c {
                '<' | '>' | ':' | '"' | '|' | '?' | '*' | '/' | '\\' => '_',
                _ => c,
            }
        }).collect();

        // Remove leading/trailing dots and spaces  
        result = result.trim().to_string();
        
        // Truncate if too long (250 chars max)
        if result.len() > 250 {
            let mut truncated = result[..247].to_string(); 
            truncated.push_str("...");
            result = truncated;
        }
        
        result
    }

    /// Create the full markdown content with YAML frontmatter for a session note  
    fn create_session_markdown(
        &self,
        content: &str,
        title: &str, 
        session_id: i64,
        context_items: Vec<SessionContextItem>
    ) -> String {
        // Calculate duration from first to last item
        let duration_mins = if !context_items.is_empty() {
            let start_time = context_items.first().unwrap().timestamp;
            let end_time = context_items.last().unwrap().timestamp;
            ((end_time - start_time) / 60) as u32 // Convert seconds to minutes 
        } else {
            0
        };

        // Extract unique apps from context items  
        let mut apps_used = Vec::new();
        for item in &context_items {
            if let Some(app_name) = item.metadata.get("app").and_then(|v| v.as_str()) {
                if !apps_used.contains(&app_name.to_string()) {
                    apps_used.push(app_name.to_string());
                }
            }
        }

        // Format YAML frontmatter
        let mut yaml_parts = vec![
            "---".to_string(),
            format!("title: \"{}\"", title),
            "tags:".to_string(), 
            "  - session",
            "  - summary", 
            format!("apps_used: [{}]", apps_used.join(", ")),
            format!("duration_mins: {}", duration_mins),
            format!("session_id: {}", session_id), 
            "---".to_string(),
        ];

        // Add content  
        let mut markdown_content = yaml_parts.join("\n");
        markdown_content.push('\n');
        
        if !content.trim().is_empty() {
            markdown_content.push_str(content);
        }
        
        markdown_content
    }

    /// Create daily note file with summary 
    pub async fn create_daily_note(
        &self,
        content: &str,
        date: &str
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Create path for daily notes directory
        let note_path = Path::new(&self.config.vault_path)
            .join("Daily Notes")
            .join(format!("{}.md", date));
            
        // Ensure directories exist
        if let Some(parent) = note_path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Format the content with YAML frontmatter  
        let mut yaml_parts = vec![
            "---".to_string(),
            format!("title: \"Daily Summary - {}\"", date),
            "tags:".to_string(), 
            "  - daily",
            "  - summary", 
            "---".to_string(),
        ];

        // Add content
        let mut markdown_content = yaml_parts.join("\n");
        markdown_content.push('\n');
        markdown_content.push_str(content);
        
        // Write to file  
        fs::write(&note_path, markdown_content)?;
        
        Ok(())
    }

    /// Generate a backlink reference from one note to another 
    pub fn create_backlink(&self, target_note: &str) -> String {
        format!("[[{}]]", target_note)
    }
}