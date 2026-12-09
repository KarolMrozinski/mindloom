use std::collections::HashMap;
use std::sync::Arc;

use rusqlite::{Connection, Result as SqlResult, params};
use tokio::sync::Mutex;
use serde_json::Value;

#[derive(Debug)]
pub struct Database {
    pool: Arc<Mutex<rusqlite::Connection>>,
}

impl Clone for Database {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
        }
    }
}

impl Database {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let conn = Connection::open("mindloom.db")?;
        
        // Enable FTS5 and WAL mode
        conn.execute_batch("
            PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS capture_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                content TEXT NOT NULL, 
                event_type TEXT NOT NULL,
                app_name TEXT,
                metadata TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            
            CREATE TABLE IF NOT EXISTS session_metadata (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                start_time INTEGER NOT NULL,
                end_time INTEGER,
                duration_mins INTEGER,
                apps_used TEXT, -- JSON array of app names
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            
            CREATE TABLE IF NOT EXISTS session_context (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER NOT NULL REFERENCES session_metadata(id),
                timestamp INTEGER NOT NULL,
                content TEXT NOT NULL,
                context_type TEXT NOT NULL, -- "screen", "clipboard", etc.
                metadata TEXT,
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
            
            CREATE VIRTUAL TABLE IF NOT EXISTS capture_fts USING fts5(
                content, 
                event_type,
                app_name,
                metadata
            );
            
            -- Indexes for performance
            CREATE INDEX IF NOT EXISTS idx_capture_timestamp ON capture_events(timestamp);
            CREATE INDEX IF NOT EXISTS idx_session_start_time ON session_metadata(start_time);
            CREATE INDEX IF NOT EXISTS idx_session_context_session ON session_context(session_id);
        ")?;

        Ok(Self {
            pool: Arc::new(Mutex::new(conn)),
        })
    }

    pub async fn get_connection(&self) -> Result<rusqlite::Connection, Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        Ok(Connection::open("mindloom.db")?)
    }

    /// Store a clipboard event 
    pub async fn store_clipboard_event(
        &self,
        timestamp: u64,
        content: String,
        app_name: Option<String>
    ) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        
        // Insert into main table
        conn.execute(
            "INSERT INTO capture_events (timestamp, content, event_type, app_name) VALUES (?, ?, 'clipboard', ?)",
            params![timestamp, content, app_name],
        )?;
        
        Ok(())
    }

    /// Store a general capture event 
    pub async fn store_capture_event(
        &self,
        timestamp: u64,
        content: String,
        event_type: String,
        app_name: Option<String>,
        metadata: HashMap<String, Value>
    ) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        
        // Convert metadata to JSON string
        let metadata_json = serde_json::to_string(&metadata).unwrap_or_default();
        
        // Insert into main table  
        conn.execute(
            "INSERT INTO capture_events (timestamp, content, event_type, app_name, metadata) VALUES (?, ?, ?, ?, ?)",
            params![timestamp, content, event_type, app_name, metadata_json],
        )?;
        
        Ok(())
    }

    /// Search using FTS5
    pub async fn search_fts(
        &self,
        query: &str,
        limit: usize
    ) -> Result<Vec<SearchResult>, Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        
        // Build the query with proper escaping 
        let sql = format!(
            "SELECT id, content, rank, metadata FROM capture_fts WHERE capture_fts MATCH ? ORDER BY rank LIMIT {}",
            limit
        );
        
        let mut stmt = conn.prepare(&sql)?;
        let results = stmt.query_map(params![query], |row| {
            Ok(SearchResult {
                id: row.get(0)?,
                content: row.get(1)?,
                rank: row.get(2)?,
                metadata: serde_json::from_str(row.get::<_, String>(3)?.as_str()).unwrap_or_default(),
            })
        })?;
        
        let mut search_results = Vec::new();
        for result in results {
            search_results.push(result?);
        }
        
        Ok(search_results)
    }

    /// Create a new session
    pub async fn create_session(
        &self,
        title: &str,
        start_time: u64
    ) -> Result<i64, Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        
        conn.execute(
            "INSERT INTO session_metadata (title, start_time) VALUES (?, ?)",
            params![title, start_time],
        )?;
        
        // Return the inserted row ID
        Ok(conn.last_insert_rowid())
    }

    /// Store context item for a session  
    pub async fn store_session_context(
        &self,
        session_id: i64,
        content: String,
        context_type: String,
        metadata: HashMap<String, Value>
    ) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        
        // Convert metadata to JSON string
        let metadata_json = serde_json::to_string(&metadata).unwrap_or_default();
        
        // Insert into session context table
        conn.execute(
            "INSERT INTO session_context (session_id, timestamp, content, context_type, metadata) VALUES (?, ?, ?, ?, ?)",
            params![session_id, chrono::Utc::now().timestamp() as u64, content, context_type, metadata_json],
        )?;
        
        Ok(())
    }

    /// Get all context items for a session
    pub async fn get_session_context(
        &self,
        session_id: i64
    ) -> Result<Vec<SessionContextItem>, Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, content, context_type, metadata FROM session_context WHERE session_id = ? ORDER BY timestamp"
        )?;
        
        let rows = stmt.query_map(params![session_id], |row| {
            Ok(SessionContextItem {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                content: row.get(2)?,
                context_type: row.get(3)?,
                metadata: serde_json::from_str(row.get::<_, String>(4)?.as_str()).unwrap_or_default(),
            })
        })?;
        
        let mut items = Vec::new();
        for result in rows {
            items.push(result?);
        }
        
        Ok(items)
    }

    /// Insert or update an Obsidian note
    pub async fn insert_obsidian_note(
        &self,
        path: &str,
        title: &str,
        content_sample: &str
    ) -> Result<(), Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        
        // Try to update first, then insert if not found  
        let updated_rows = conn.execute(
            "UPDATE obsidian_notes SET title=?, content_sample=?, updated_at=CURRENT_TIMESTAMP WHERE path=?",
            params![title, content_sample, path],
        )?;
        
        if updated_rows == 0 {
            conn.execute(
                "INSERT INTO obsidian_notes (path, title, content_sample) VALUES (?, ?, ?)",
                params![path, title, content_sample],
            )?;
        }
        
        Ok(())
    }

    /// Search Obsidian notes for similarity
    pub async fn search_obsidian_notes(
        &self,
        query: &str,
        limit: usize
    ) -> Result<Vec<ObsidianNoteSearchResult>, Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        
        // This would be extended with actual vector similarity search in a full implementation
        // For now, we'll do simple text-based matching  
        let mut stmt = conn.prepare(
            "SELECT id, path, title, content_sample FROM obsidian_notes WHERE content_sample LIKE ? ORDER BY created_at DESC LIMIT ?"
        )?;
        
        let rows = stmt.query_map(params![format!("%{}%", query), limit], |row| {
            Ok(ObsidianNoteSearchResult {
                id: row.get(0)?,
                path: row.get(1)?,
                title: row.get(2)?,
                content_sample: row.get(3)?,
                similarity_score: 0.5, // Placeholder for actual vector similarity
            })
        })?;
        
        let mut results = Vec::new();
        for result in rows {
            results.push(result?);
        }
        
        Ok(results)
    }

    /// Get Obsidian note count 
    pub fn get_obsidian_note_count(&self) -> Result<Option<i64>, Box<dyn std::error::Error>> {
        let conn = self.pool.lock().await;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM obsidian_notes",
            [],
            |row| row.get(0)
        )?;
        
        Ok(Some(count))
    }
}

// Search result structure for FTS queries
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub id: i64,
    pub content: String,
    pub rank: f32,
    pub metadata: HashMap<String, Value>,
}

// Session context item structure 
#[derive(Debug, Clone)]
pub struct SessionContextItem {
    pub id: i64,
    pub timestamp: u64,
    pub content: String,
    pub context_type: String,
    pub metadata: HashMap<String, Value>,
}

// Obsidian note search result
#[derive(Debug, Clone)]
pub struct ObsidianNoteSearchResult {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub content_sample: String,
    pub similarity_score: f32,
}