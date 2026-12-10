// src-tauri/src/bridge/mod.rs

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{post, get},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

// Request structure for ingest endpoint
#[derive(Serialize, Deserialize, Debug)]
pub struct IngestRequest {
    pub url: String,
    pub title: String,
    pub content: String,
    pub selection: Option<String>,
    pub action: String, // "index" or "synthesize_to_obsidian"
}

// Response structure  
#[derive(Serialize, Deserialize, Debug)]
pub struct IngestResponse {
    pub success: bool,
    pub message: String,
    pub note_path: Option<String>,
}

// State for the bridge server
#[derive(Clone)]
pub struct BridgeState {
    pub db: Arc<tokio::sync::Mutex<crate::db::Database>>,
    pub privacy_engine: Arc<tokio::sync::Mutex<crate::privacy::PrivacyEngine>>,
    pub llm_client: Arc<tokio::sync::Mutex<crate::llm::LlmClient>>,
    pub obsidian_manager: crate::obsidian::ObsidianManager,
    pub api_token: String,
}

impl BridgeState {
    pub fn new(
        db: Arc<tokio::sync::Mutex<crate::db::Database>>,
        privacy_engine: Arc<tokio::sync::Mutex<crate::privacy::PrivacyEngine>>,
        llm_client: Arc<tokio::sync::Mutex<crate::llm::LlmClient>>,
        obsidian_manager: crate::obsidian::ObsidianManager,
        api_token: String,
    ) -> Self {
        Self {
            db,
            privacy_engine,
            llm_client,
            obsidian_manager,
            api_token,
        }
    }

    // Process an ingest request  
    pub async fn process_ingest(&self, req: IngestRequest) -> Result<IngestResponse, Box<dyn std::error::Error>> {
        // Apply privacy redaction to content
        let mut privacy_engine = self.privacy_engine.lock().await;
        let redacted_content = privacy_engine.redact_text(&req.content).await;

        // Store in database with metadata 
        let mut db = self.db.lock().await; 
        let note_path = db.save_web_content(
            &req.url, 
            &req.title,
            &redacted_content,
            req.selection.as_deref(),
            &req.action
        ).await?;

        // If action is to synthesize to obsidian, do that now
        let mut note_path_result = Some(note_path.clone());
        if req.action == "synthesize_to_obsidian" {
            // Process with LLM to generate structured note 
            let llm_client = self.llm_client.lock().await;
            
            // Generate a note using the LLM (simplified for this example)
            let generated_content = format!("# {}\n\n{}", req.title, redacted_content);
            let obsidian_result = self.obsidian_manager.create_note(
                "MindLoom/Web/".to_string(), 
                &req.title.replace("/", "_"), 
                &generated_content
            ).await;

            if let Ok(path) = obsidian_result {
                note_path_result = Some(path); 
            }
        }

        Ok(IngestResponse {
            success: true,
            message: "Content ingested successfully".to_string(),
            note_path: note_path_result, 
        })
    }
}

// Handler for the ingest endpoint
async fn handle_ingest(
    State(state): State<BridgeState>,
    headers: HeaderMap,
    Json(payload): Json<IngestRequest>
) -> impl IntoResponse {
    // Verify API token in Authorization header
    let auth_header = headers.get("authorization").and_then(|h| h.to_str().ok());
    
    if let Some(auth_value) = auth_header {
        if !auth_value.starts_with("Bearer ") || 
           auth_value[7..].trim() != state.api_token {
            return (StatusCode::UNAUTHORIZED, "Invalid API token");
        }
    } else {
        return (StatusCode::UNAUTHORIZED, "Missing API token");
    }

    // Process the ingest request
    match state.process_ingest(payload).await {
        Ok(response) => (StatusCode::OK, Json(response)),
        Err(e) => {
            eprintln!("Error processing ingest: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
        }
    }
}

// Start the bridge HTTP server
pub async fn start_bridge_server(
    state: BridgeState,
    port: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    // Create router with CORS enabled for localhost only  
    let app = Router::new()
        .route("/api/v1/ingest", post(handle_ingest))
        .with_state(state)
        .layer(CorsLayer::permissive());

    // Bind to localhost on specified port
    let listener = TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
    
    println!("Bridge server listening on http://127.0.0.1:{}", port);
    
    axum::serve(listener, app).await?;

    Ok(())
}