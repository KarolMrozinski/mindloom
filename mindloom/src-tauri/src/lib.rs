// Re-exports for the Tauri backend
pub use config::Config;
pub use db::Database;
pub use llm::LlmClient;
pub use obsidian::ObsidianEngine;
pub use privacy::PrivacyEngine;
pub use capture::CaptureEngine;
pub use rag::RagEngine;
pub use session::SessionAggregator;

// Import all modules
mod config;
mod db;
mod llm;
mod obsidian;
mod privacy;
mod capture;
mod rag;
mod session;

use tauri::{Manager, State};
use tokio::task;

#[tauri::command]
async fn ask_memory_stream(
    query: String,
    app_handle: tauri::AppHandle,
    db: State<'_, Database>,
    llm_client: State<'_, LlmClient>,
    privacy_engine: State<'_, PrivacyEngine>,
    rag_engine: State<'_, RagEngine>
) -> Result<(), String> {
    let rag_engine = rag_engine.clone();
    let app_handle = app_handle.clone();
    
    // Spawn background task for streaming
    task::spawn(async move {
        if let Err(e) = rag_engine.stream_rag_query(query, app_handle).await {
            eprintln!("Error in ask_memory_stream: {}", e);
        }
    });
    
    Ok(())
}

#[tauri::command]
async fn start_obsidian_indexing(
    vault_path: String,
    db: State<'_, Database>,
    privacy_engine: State<'_, PrivacyEngine>,
    obsidian_indexer: State<'_, ObsidianIndexer>
) -> Result<(), String> {
    let vault_path = std::path::PathBuf::from(vault_path);
    
    match ObsidianIndexer::new(db.clone(), privacy_engine.clone(), vault_path) {
        Ok(indexer) => {
            // Start watching
            if let Err(e) = indexer.start_watching().await {
                eprintln!("Error starting obsidian watcher: {}", e);
            }
            
            // Index all files
            if let Err(e) = indexer.index_vault().await {
                eprintln!("Error indexing vault: {}", e);
            }
            
            Ok(())
        },
        Err(e) => Err(format!("Failed to create indexer: {}", e))
    }
}

#[tauri::command]
async fn find_similar_obsidian_note(
    query: String,
    threshold: f32,
    obsidian_indexer: State<'_, ObsidianIndexer>
) -> Result<Option<(String, String)>, String> {
    match obsidian_indexer.find_similar_note(&query, threshold).await {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Error finding similar note: {}", e))
    }
}

#[tauri::command]
async fn create_session_summary(
    session_id: i64,
    db: State<'_, Database>,
    llm_client: State<'_, LlmClient>,
    privacy_engine: State<'_, PrivacyEngine>,
    obsidian_engine: State<'_, ObsidianEngine>
) -> Result<(), String> {
    // Get all context from the session
    match db.get_session_context(session_id).await {
        Ok(context_items) => {
            if !context_items.is_empty() {
                // Create a summary using LLM
                let prompt = format!(
                    "Based on this activity log, create a structured markdown note:
                    
                    Activity Log:
                    {}
                    
                    Please create a comprehensive note with:
                    1. A title that reflects the main topic
                    2. YAML frontmatter with tags (session, summary), duration_mins (calculate from timestamps)
                    3. Executive summary of the work done 
                    4. Key insights or findings
                    5. Any code snippets extracted
                    6. References to other notes using [[NoteName]] syntax",
                    context_items.iter().map(|item| format!("{}: {}", item.timestamp, item.content)).collect::<Vec<_>>().join("\n")
                );
                
                // Generate the note content
                match llm_client.chat(&prompt).await {
                    Ok(response) => {
                        // Save to Obsidian using obsidian engine  
                        if let Err(e) = obsidian_engine.save_session_note(
                            &response,
                            session_id,
                            context_items
                        ).await {
                            eprintln!("Error saving session note: {}", e);
                        }
                        
                        Ok(())
                    },
                    Err(e) => Err(format!("Failed to generate summary: {}", e))
                }
            } else {
                Ok(())
            }
        },
        Err(e) => Err(format!("Error getting session context: {}", e))
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .setup(|app| {
            // Initialize the database
            let db = Database::new();
            
            // Create all engines
            let config = Config::load()?;
            let privacy_engine = PrivacyEngine::new(&config.privacy)?;
            let llm_client = LlmClient::new(&config.llm);
            let obsidian_engine = ObsidianEngine::new(&config.obsidian)?;  
            let capture_engine = CaptureEngine::new(
                db.clone(),
                privacy_engine.clone()
            );
            
            // Start background tasks
            let capture_engine_clone = capture_engine.clone();
            task::spawn(async move {
                if let Err(e) = capture_engine_clone.start().await {
                    eprintln!("Capture engine error: {}", e);
                }
            });
            
            app.manage(db);
            app.manage(privacy_engine);
            app.manage(llm_client);
            app.manage(obsidian_engine);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ask_memory_stream,
            start_obsidian_indexing, 
            find_similar_obsidian_note,
            create_session_summary
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
    
    Ok(())
}