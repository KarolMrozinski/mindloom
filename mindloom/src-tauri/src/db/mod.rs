// src-tauri/src/db/mod.rs

use rusqlite::{Connection, Result as SqlResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContextRecord {
    pub id: Option<i64>,
    pub timestamp: i64,
    pub window_title: String,
    pub process_name: String,
    pub screenshot_path: Option<String>, // Optional path to saved image
    pub clipboard_content: Option<String>,
    pub extracted_text: String, // OCR'd content or clipboard text
    pub summary: Option<String>,
}

pub fn init_db(conn: &Connection) -> SqlResult<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS context_records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp INTEGER NOT NULL,
            window_title TEXT NOT NULL,
            process_name TEXT NOT NULL,
            screenshot_path TEXT,
            clipboard_content TEXT,
            extracted_text TEXT NOT NULL,
            summary TEXT
        )",
        [],
    )?;

    // Enable FTS5 for full-text search on extracted text and summaries
    conn.execute_batch("
        CREATE VIRTUAL TABLE IF NOT EXISTS context_fts USING fts5(
            window_title, process_name, extracted_text, summary
        );
    ")?;
    
    Ok(())
}

pub fn establish_connection() -> SqlResult<Connection> {
    let conn = Connection::open("mindloom.db")?;
    init_db(&conn)?;
    Ok(conn)
}

pub fn insert_context_record(conn: &Connection, record: &ContextRecord) -> SqlResult<i64> {
    let mut stmt = conn.prepare_cached(
        "INSERT INTO context_records 
         (timestamp, window_title, process_name, screenshot_path, clipboard_content, extracted_text, summary)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"
    )?;

    let id = stmt.insert((
        record.timestamp,
        &record.window_title,
        &record.process_name,
        record.screenshot_path.as_deref(),
        record.clipboard_content.as_deref(),
        &record.extracted_text,
        record.summary.as_deref()
    ))?;

    // Insert into FTS table
    let mut fts_stmt = conn.prepare_cached(
        "INSERT INTO context_fts (window_title, process_name, extracted_text, summary)
         VALUES (?1, ?2, ?3, ?4)"
    )?;
    
    fts_stmt.insert((
        &record.window_title,
        &record.process_name,
        &record.extracted_text,
        record.summary.as_deref()
    ))?;

    Ok(id)
}

pub fn search_context_records(conn: &Connection, query: &str) -> SqlResult<Vec<ContextRecord>> {
    let mut stmt = conn.prepare_cached(
        "SELECT id, timestamp, window_title, process_name, screenshot_path, clipboard_content, extracted_text, summary
         FROM context_records 
         JOIN context_fts ON context_records.id = context_fts.rowid
         WHERE context_fts MATCH ?1
         ORDER BY timestamp DESC"
    )?;

    let mut records = Vec::new();
    let mut rows = stmt.query([query])?;
    
    while let Some(row) = rows.next()? {
        records.push(ContextRecord {
            id: Some(row.get(0)?),
            timestamp: row.get(1)?,
            window_title: row.get(2)?,
            process_name: row.get(3)?,
            screenshot_path: row.get(4)?,
            clipboard_content: row.get(5)?,
            extracted_text: row.get(6)?,
            summary: row.get(7)?,
        });
    }

    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_db_creation() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // Test that tables exist
        let count: i32 = conn.query_row("SELECT COUNT(*) FROM context_records", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 0);

        let count: i32 = conn.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='context_fts'", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn test_insert_and_search() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // Insert a record
        let record = ContextRecord {
            id: None,
            timestamp: 1234567890,
            window_title: "Test Window".to_string(),
            process_name: "test.exe".to_string(),
            screenshot_path: Some("/path/to/screenshot.png".to_string()),
            clipboard_content: Some("Clipboard text".to_string()),
            extracted_text: "Extracted OCR content".to_string(),
            summary: Some("Summary of context".to_string()),
        };

        let id = insert_context_record(&conn, &record).unwrap();
        assert_eq!(id, 1);

        // Search for record
        let results = search_context_records(&conn, "OCR").unwrap();
        assert!(!results.is_empty());
    }
}