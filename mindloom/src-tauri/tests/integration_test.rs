// src-tauri/tests/integration_test.rs

use mindloom::db::{establish_connection, ContextRecord};
use mindloom::privacy::redact_pii;

#[test]
fn test_full_integration() {
    let conn = establish_connection().unwrap();
    
    // Test privacy redaction
    let original_text = "My credit card is 1234-5678-9012-3456 and my API key is sk-abc123xyz";
    let redacted_text = redact_pii(original_text);
    assert!(redacted_text.contains("[REDACTED]"));
    
    // Test DB functionality
    let record = ContextRecord {
        id: None,
        timestamp: 1640995200, // Jan 1, 2022
        window_title: "Test Window".to_string(),
        process_name: "test.exe".to_string(),
        screenshot_path: Some("/tmp/test.png".to_string()),
        clipboard_content: Some("Clipboard content".to_string()),
        extracted_text: redacted_text,
        summary: Some("Summary of the context".to_string()),
    };
    
    let id = mindloom::db::insert_context_record(&conn, &record).unwrap();
    assert_eq!(id, 1);
    
    // Test search functionality
    let results = mindloom::db::search_context_records(&conn, "Test").unwrap();
    assert!(!results.is_empty());
}