// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod lib;

use tauri::Manager;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = tauri::Builder::default();
    
    // Add all commands from lib.rs
    builder = builder.invoke_handler(tauri::generate_handler![
        lib::run_research_swarm,
        lib::generate_obsidian_canvas,
        lib::propose_action,
        lib::generate_pin,
        lib::send_package,
        lib::approve_and_execute_action,
        lib::trigger_dreaming_agent,
        lib::list_plugins,
        lib::reload_plugins,
        lib::execute_plugin_action,
        lib::export_encrypted_backup,
        lib::restore_encrypted_backup,
        lib::synthesize_document_moc,
        lib::start_capture_loop,
        lib::stop_capture_loop,
        lib::redact_text,
        lib::init_db,
        lib::send_to_llm,
        lib::write_daily_note,
        lib::create_structured_note,
    ]);
    
    builder
        .setup(|app| {
            // Initialize database and other modules
            crate::db::init_db(app.handle());
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
    
    Ok(())
}