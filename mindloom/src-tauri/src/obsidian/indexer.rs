use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use notify::{RecursiveMode, Watcher};
use tokio::sync::Mutex;
use rusqlite::Connection;

use crate::db::Database;
use crate::privacy::PrivacyEngine;

pub struct ObsidianIndexer {
    db: Database,
    privacy_engine: PrivacyEngine,
    vault_path: PathBuf,
    watcher: Arc<Mutex<notify::RecommendedWatcher>>,
}

impl ObsidianIndexer {
    pub fn new(
        db: Database, 
        privacy_engine: PrivacyEngine,
        vault_path: PathBuf
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let watcher = notify::recommended_watcher(|res| {
            match res {
                Ok(event) => {
                    println!("Obsidian file change detected: {:?}", event);
                }
                Err(e) => eprintln!("Watcher error: {:?}", e),
            }
        })?;

        Ok(Self {
            db,
            privacy_engine,
            vault_path,
            watcher: Arc::new(Mutex::new(watcher)),
        })
    }

    pub async fn start_watching(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Watch the entire vault directory for changes
        self.watcher.lock().await.watch(
            &self.vault_path,
            RecursiveMode::Recursive
        )?;
        
        Ok(())
    }

    /// Index all markdown files in the Obsidian Vault 
    pub async fn index_vault(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut conn = self.db.get_connection().await?;
        
        // Get all .md files from vault
        let md_files = self.find_md_files(&self.vault_path).await?;
        
        for file_path in &md_files {
            if let Ok(content) = tokio::fs::read_to_string(file_path).await {
                // Extract title from frontmatter or filename
                let title = self.extract_title_from_file(file_path, &content)?;
                
                // Process content with privacy engine to remove PII
                let clean_content = self.privacy_engine.clean_text(&content);
                
                // Store in database for vector search (we'll store the first 1000 chars as sample)
                let sample_content = clean_content.chars().take(1000).collect::<String>();
                
                // Insert or update the note reference
                self.db.insert_obsidian_note(
                    &file_path.to_string_lossy().to_string(),
                    &title,
                    &sample_content,
                ).await?;
            }
        }

        Ok(())
    }

    /// Find all markdown files in directory recursively 
    async fn find_md_files(&self, dir: &Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
        let mut md_files = Vec::new();
        
        if dir.is_dir() {
            let mut entries = tokio::fs::read_dir(dir).await?;
            
            while let Some(entry) = entries.next_entry().await? {
                let path = entry.path();
                
                if path.is_dir() {
                    // Skip common non-content directories
                    if !["node_modules", ".git", ".obsidian"].contains(&path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")) 
                    {
                        md_files.extend(self.find_md_files(&path).await?);
                    }
                } else if path.extension().map_or(false, |ext| ext == "md") {
                    md_files.push(path);
                }
            }
        }
        
        Ok(md_files)
    }

    /// Extract title from markdown file (frontmatter or filename)
    fn extract_title_from_file(&self, file_path: &Path, content: &str) -> Result<String, Box<dyn std::error::Error>> {
        // Try to get title from frontmatter
        if let Some(frontmatter_end) = content.find("---\n") {
            if let Some(title_start) = content[frontmatter_end + 4..].find("title:") {
                let start_pos = frontmatter_end + 4 + title_start;
                if let Some(newline_pos) = content[start_pos..].find('\n') {
                    let end_pos = start_pos + newline_pos;
                    let line = &content[start_pos..end_pos];
                    if let Some(title) = line.strip_prefix("title:") {
                        return Ok(title.trim().to_string());
                    }
                }
            }
        }
        
        // Fallback to filename
        let filename = file_path.file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled")
            .to_string();
        
        Ok(filename)
    }

    /// Check if a note exists in Obsidian vault with high similarity  
    pub async fn find_similar_note(
        &self,
        query: &str,
        threshold: f32
    ) -> Result<Option<(String, String)>, Box<dyn std::error::Error>> {
        // Use the database to search for similar content
        let results = self.db.search_obsidian_notes(query, 1).await?;
        
        if !results.is_empty() {
            let result = &results[0];
            if result.similarity_score >= threshold {
                return Ok(Some((result.path.clone(), result.title.clone())));
            }
        }
        
        Ok(None)
    }

    pub async fn get_vault_stats(&self) -> Result<(usize, usize), Box<dyn std::error::Error>> {
        let mut conn = self.db.get_connection().await?;
        let count: i64 = self.db.get_obsidian_note_count()?
            .unwrap_or(0);
        
        // Count total files in vault (recursive)
        let md_files = self.find_md_files(&self.vault_path).await?;
        Ok((count as usize, md_files.len()))
    }
}