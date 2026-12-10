// src-tauri/src/lib.rs

#![cfg_attr(mobile, no_main)]

mod capture;
mod privacy;
mod db;
mod llm;
mod obsidian;
mod session;
mod rag;
mod ambient;
mod audio;
mod bridge;

use std::sync::Arc;
use tauri::{Manager, State};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<db::Database>>,
    pub privacy_engine: Arc<Mutex<privacy::PrivacyEngine>>,
    pub llm_client: Arc<Mutex<llm::LlmClient>>,
    pub session_aggregator: Arc<Mutex<session::SessionAggregator>>,
    pub rag_engine: Arc<Mutex<rag::RagEngine>>,
    pub ambient_engine: Arc<Mutex<ambient::AmbientEngine>>,
    pub bridge_state: Arc<Mutex<bridge::BridgeState>>,
}

#[cfg_attr(mobile, mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .setup(|app| {
            // Initialize database
            let db = db::Database::new();
            
            // Initialize privacy engine  
            let privacy_engine = privacy::PrivacyEngine::new();
            
            // Initialize LLM client
            let llm_client = llm::LlmClient::new("http://localhost:1234/v1/chat/completions");
            
            // Initialize session aggregator
            let session_aggregator = session::SessionAggregator::new(db.clone());
            
            // Initialize RAG engine 
            let rag_engine = rag::RagEngine::new(db.clone(), llm_client.clone(), privacy_engine.clone());
            
            // Initialize ambient engine  
            let ambient_engine = ambient::AmbientEngine::new();
            
            // Initialize Obsidian manager
            let obsidian_manager = obsidian::ObsidianManager::new("/path/to/vault".to_string());
            
            // Get API token from config or generate one
            let api_token = "mindloom-api-token-12345".to_string(); // In production this would come from config.rs
            
            // Initialize bridge state
            let bridge_state = bridge::BridgeState::new(
                db.clone(),
                privacy_engine.clone(), 
                llm_client.clone(),
                obsidian_manager,
                api_token
            );
            
            // Store in app state
            let app_state = AppState {
                db: Arc::new(Mutex::new(db)),
                privacy_engine: Arc::new(Mutex::new(privacy_engine)),
                llm_client: Arc::new(Mutex::new(llm_client)),
                session_aggregator: Arc::new(Mutex::new(session_aggregator)),
                rag_engine: Arc::new(Mutex::new(rag_engine)),
                ambient_engine: Arc::new(Mutex::new(ambient_engine)),
                bridge_state: Arc::new(Mutex::new(bridge_state)),
            };
            
            app.manage(app_state);
            
            // Start background tasks including bridge server
            let handle = app.handle();
            let bridge_state_clone = app_state.bridge_state.clone();
            
            tokio::spawn(async move {
                start_background_tasks(handle, bridge_state_clone).await;
            });
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            capture_context,
            stream_rag_query, 
            synthesize_session,
            get_current_session,
            check_ambient_context
        ])
        .system_tray(tauri::SystemTray::new())
        .on_system_tray_event(|app, event| {
            match event {
                tauri::SystemTrayEvent::LeftClick { position: _, size: _ } => {
                    // Show main window or toggle visibility
                    if let Some(window) = app.get_window("main") {
                        window.show().unwrap();
                    }
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("error while running tauri application");

    app.run(|_app_handle, event| match event {
        tauri::RunEvent::Exit => {
            // Cleanup tasks on exit
        }
        _ => {}
    });
}

// Background task that runs continuously in the background
async fn start_background_tasks(handle: tauri::AppHandle, bridge_state: Arc<Mutex<bridge::BridgeState>>) {
    loop {
        // Capture context every 5 seconds  
        if let Some(window) = handle.get_window("main") {
            window.emit("context-captured", "background capture").unwrap();
        }
        
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
    }
}

// Tauri commands
#[tauri::command]
async fn capture_context(
    app_state: State<'_, AppState>,
) -> Result<(), String> {
    let mut db = app_state.db.lock().await;
    let context = capture::capture_context().await.map_err(|e| e.to_string())?;
    
    // Save to database
    db.save_context(&context).await.map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
async fn stream_rag_query(
    app_state: State<'_, AppState>,
    query: String,
) -> Result<(), String> {
    let rag_engine = app_state.rag_engine.lock().await;
    rag_engine.stream_rag_query(query, app_state.0.handle()).await.map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
async fn synthesize_session(
    app_state: State<'_, AppState>,
) -> Result<(), String> {
    let mut session_aggregator = app_state.session_aggregator.lock().await;
    session_aggregator.synthesize_current_session().await.map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
async fn get_current_session(
    app_state: State<'_, AppState>,
) -> Result<Option<i64>, String> {
    let session_aggregator = app_state.session_aggregator.lock().await;
    Ok(session_aggregator.get_current_session_id())
}

#[tauri::command]
async fn check_ambient_context(
    app_state: State<'_, AppState>,
    content: String,
) -> Result<(), String> {
    let ambient_engine = app_state.ambient_engine.lock().await;
    ambient_engine.check_context(&content).await.map_err(|e| e.to_string())?;
    
    Ok(())
}