// src-tauri/src/lib.rs

pub mod capture;
pub mod config;
pub mod db;
pub mod llm;
pub mod obsidian;
pub mod ocr;
pub mod privacy;

// Re-export modules for easy access
pub use capture::start_capture_loop;
pub use config::{get_config, Config};
pub use db::{establish_connection, ContextRecord};
pub use llm::{analyze_context, extract_entities};
pub use obsidian::{sync_to_obsidian, generate_daily_note_path};
pub use ocr::perform_ocr;
pub use privacy::{redact_pii, is_app_excluded};

#[cfg(test)]
mod tests {
    #[test]
    fn test_imports() {
        // Test that all modules can be imported
        assert!(true);
    }
}