// src-tauri/src/obsidian/mod.rs

use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ObsidianConfig {
    pub vault_path: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Entity {
    pub name: String,
    pub category: String,
    pub description: Option<String>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContextSummary {
    pub content_type: String,
    pub summary: String,
    pub entities: Vec<Entity>,
}

impl ContextSummary {
    // Generate a YAML frontmatter string for Obsidian
    pub fn to_yaml_frontmatter(&self) -> String {
        let mut result = "---\n".to_string();
        
        if !self.content_type.is_empty() {
            result.push_str(&format!("type: {}\n", self.content_type));
        }
        
        // Add any entity-specific metadata
        for entity in &self.entities {
            if !entity.description.as_ref().unwrap_or(&"".to_string()).is_empty() {
                result.push_str(&format!(
                    "{}_description: {}\n",
                    entity.category.to_lowercase(),
                    entity.description.as_ref().unwrap()
                ));
            }
            
            // Add metadata as YAML
            if !entity.metadata.as_object().unwrap_or(&serde_json::Map::new()).is_empty() {
                result.push_str(&format!("{}:\n", entity.category.to_lowercase()));
                for (key, value) in entity.metadata.as_object().unwrap_or(&serde_json::Map::new()) {
                    // Simple YAML serialization
                    let yaml_value = match value {
                        serde_json::Value::String(s) => format!("  {}: \"{}\"", key, s),
                        _ => format!("  {}: {}", key, value.to_string()),
                    };
                    result.push_str(&format!("{}\n", yaml_value));
                }
            }
        }

        // Add summary
        if !self.summary.is_empty() {
            let summary_lines: Vec<&str> = self.summary.lines().collect();
            if summary_lines.len() > 1 {
                result.push_str("summary: |\n");
                for line in summary_lines {
                    result.push_str(&format!("  {}\n", line));
                }
            } else {
                result.push_str(&format!("summary: \"{}\"\n", self.summary));
            }
        }

        result.push_str("---\n\n");
        result
    }
}

pub fn save_to_obsidian(
    context_summary: &ContextSummary,
    vault_path: &str,
    window_title: &str,
    process_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let vault = PathBuf::from(vault_path);
    
    // Ensure the vault exists
    if !vault.exists() || !vault.is_dir() {
        return Err("Invalid Obsidian Vault path".into());
    }
    
    // Create daily note directory
    let now = chrono::Utc::now();
    let date_str = now.format("%Y-%m-%d").to_string();
    let daily_note_path = vault.join("Daily Notes").join(&date_str).with_extension("md");
    
    // Ensure parent directories exist for the daily note
    if let Some(parent) = daily_note_path.parent() {
        fs::create_dir_all(parent)?;
    }
    
    // Create or append to daily note with summary context
    let mut daily_note_content = String::new();
    if daily_note_path.exists() {
        daily_note_content = fs::read_to_string(&daily_note_path)?;
    }

    // Append new section with current context summary
    let timestamp = now.format("%H:%M").to_string();
    let title_line = format!("## Context from {} ({})", window_title, timestamp);
    
    let mut content = String::new();
    if !daily_note_content.is_empty() {
        content.push('\n');
    }
    content.push_str(&title_line);
    content.push('\n');
    content.push_str(&context_summary.to_yaml_frontmatter());
    content.push_str(&format!("\n{}\n", context_summary.summary));

    // Append to file
    fs::write(&daily_note_path, format!("{}{}", daily_note_content, content))?;
    
    // Create structured base files in appropriate directories based on type
    let category_dir = match context_summary.content_type.as_str() {
        "Task" => "Tasks",
        "Article/Research" => "Research", 
        "Documentation" => "Docs",
        _ => "Notes"
    };
    
    // Construct the path for structured base file
    let base_path = vault.join("MindLoom").join(category_dir);
    fs::create_dir_all(&base_path)?;
    
    let filename = format!("{}.md", sanitize_filename(&context_summary.summary));
    let full_path = base_path.join(filename);
    
    // Generate content with frontmatter and body
    let mut final_content = context_summary.to_yaml_frontmatter();
    final_content.push_str(&format!("\n{}\n", context_summary.summary));

    fs::write(full_path, final_content)?;

    Ok(())
}

fn sanitize_filename(name: &str) -> String {
    // Remove invalid characters for filenames on all systems
    name.chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        .collect::<String>()
        .trim_end_matches('.')
        .to_string()
}