// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod privacy;
mod db;
mod llm;
mod obsidian;
mod agent;
mod automation;
mod p2p;
mod plugins;
mod crypto;
mod ingestor;
mod rag;
mod session;
mod ambient;
mod audio;
mod bridge;

use tauri::Manager;

// Research Swarm Commands
#[tauri::command]
async fn run_research_swarm(
    app_handle: tauri::AppHandle,
    topic: String,
    depth: i32
) -> Result<(), String> {
    let swarm_engine = agent::swarm::SwarmEngine::new("http://localhost:1234");
    
    match swarm_engine.run_research_swarm(app_handle, &topic, depth).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to run research swarm: {}", e)),
    }
}

// Canvas Generator Commands
#[tauri::command]
async fn generate_obsidian_canvas(
    app_handle: tauri::AppHandle,
    topic: String
) -> Result<(), String> {
    // In a real implementation this would:
    // 1. Query database for related notes
    // 2. Generate canvas layout
    // 3. Write to Obsidian Vault
    
    let obsidian_path = app_handle.path_resolver().app_config_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("MindLoom")
        .join("Canvases");
    
    // Create a mock canvas for demonstration
    let mut generator = obsidian::canvas::CanvasGenerator::new();
    
    // Mock nodes data - in reality this would come from database queries
    let mock_nodes = vec![
        obsidian::canvas::CanvasNode {
            id: "node1".to_string(),
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 150.0,
            title: "Research Topic".to_string(),
            content_preview: "Main research focus area".to_string(),
            color: Some("blue".to_string()),
        },
        obsidian::canvas::CanvasNode {
            id: "node2".to_string(),
            x: 300.0,
            y: 100.0,
            width: 200.0,
            height: 150.0,
            title: "Methodology".to_string(),
            content_preview: "Research approach and techniques".to_string(),
            color: Some("green".to_string()),
        },
        obsidian::canvas::CanvasNode {
            id: "node3".to_string(),
            x: 600.0,
            y: 200.0,
            width: 200.0,
            height: 150.0,
            title: "Findings".to_string(),
            content_preview: "Key research results and insights".to_string(),
            color: Some("purple".to_string()),
        },
    ];
    
    let output_path = obsidian_path.join(format!("{}.canvas", topic.replace(" ", "_")));
    
    match generator.generate_obsidian_canvas(&topic, mock_nodes, &output_path) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to generate canvas: {}", e)),
    }
}

// Automation Commands
#[tauri::command]
async fn propose_action(
    app_handle: tauri::AppHandle,
    context: String
) -> Result<automation::ProposedAction, String> {
    let engine = automation::AutomationEngine::new();
    
    match engine.propose_action(&app_handle, &context).await {
        Ok(action) => Ok(action),
        Err(e) => Err(format!("Failed to propose action: {}", e)),
    }
}

// P2P Commands
#[tauri::command]
fn generate_pin() -> String {
    p2p::P2PServer::generate_pin()
}

#[tauri::command]
async fn send_package(
    app_handle: tauri::AppHandle,
    host: &str,
    port: u16,
    pin: &str,
    title: &str,
    description: &str
) -> Result<(), String> {
    // In a real implementation, this would:
    // 1. Create a package from the selected knowledge
    // 2. Encrypt it with the PIN-derived key  
    // 3. Send it to the target host
    
    let client = p2p::P2PClient::new(host.to_string(), port, pin.to_string());
    
    // Mock data for demonstration
    let mock_data = b"Sample knowledge package content".to_vec();
    let package = p2p::Package::new(title, description, mock_data);
    
    match client.send_package(&package).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to send package: {}", e)),
    }
}

#[tauri::command]
async fn approve_and_execute_action(
    app_handle: tauri::AppHandle,
    action_id: String
) -> Result<String, String> {
    let engine = automation::AutomationEngine::new();
    
    match engine.approve_and_execute_action(&app_handle, &action_id).await {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Failed to execute action: {}", e)),
    }
}

// Dreaming Agent Commands
#[tauri::command]
async fn trigger_dreaming_agent(
    app_handle: tauri::AppHandle
) -> Result<(), String> {
    match agent::dreamer::trigger_dreaming_agent(&app_handle).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to trigger dreaming agent: {}", e)),
    }
}

// Plugin Commands
#[tauri::command]
async fn list_plugins(
    app_handle: tauri::AppHandle
) -> Result<Vec<plugins::PluginInfo>, String> {
    match plugins::list_plugins(&app_handle).await {
        Ok(plugins) => Ok(plugins),
        Err(e) => Err(format!("Failed to list plugins: {}", e)),
    }
}

#[tauri::command]
async fn reload_plugins(
    app_handle: tauri::AppHandle
) -> Result<(), String> {
    match plugins::reload_plugins(&app_handle).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to reload plugins: {}", e)),
    }
}

#[tauri::command]
async fn execute_plugin_action(
    app_handle: tauri::AppHandle,
    plugin_id: String,
    payload: serde_json::Value
) -> Result<serde_json::Value, String> {
    match plugins::execute_plugin_action(&app_handle, &plugin_id, payload).await {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Failed to execute plugin action: {}", e)),
    }
}

// Crypto Backup Commands
#[tauri::command]
async fn export_encrypted_backup(
    app_handle: tauri::AppHandle,
    password: String,
    target_path: String
) -> Result<(), String> {
    match crypto::backup::export_encrypted_backup(&app_handle, &password, &target_path).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to export encrypted backup: {}", e)),
    }
}

#[tauri::command]
async fn restore_encrypted_backup(
    app_handle: tauri::AppHandle,
    password: String,
    source_path: String
) -> Result<(), String> {
    match crypto::backup::restore_encrypted_backup(&app_handle, &password, &source_path).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to restore encrypted backup: {}", e)),
    }
}

// Ingestor Commands  
#[tauri::command]
async fn synthesize_document_moc(
    app_handle: tauri::AppHandle,
    file_path: String
) -> Result<(), String> {
    match ingestor::synthesize_document_moc(&app_handle, &file_path).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to synthesize document MOC: {}", e)),
    }
}

// Capture Commands
#[tauri::command]
async fn start_capture_loop(
    app_handle: tauri::AppHandle
) -> Result<(), String> {
    match capture::start_capture_loop(&app_handle).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to start capture loop: {}", e)),
    }
}

#[tauri::command]
async fn stop_capture_loop(
    app_handle: tauri::AppHandle
) -> Result<(), String> {
    match capture::stop_capture_loop(&app_handle).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to stop capture loop: {}", e)),
    }
}

// Privacy Commands
#[tauri::command]
fn redact_text(
    text: String,
    exclude_apps: Vec<String>
) -> Result<String, String> {
    match privacy::redact_text(&text, &exclude_apps) {
        Ok(redacted) => Ok(redacted),
        Err(e) => Err(format!("Failed to redact text: {}", e)),
    }
}

// Database Commands
#[tauri::command]
fn init_db(
    app_handle: tauri::AppHandle
) -> Result<(), String> {
    match db::init_db(&app_handle) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to initialize database: {}", e)),
    }
}

// LLM Commands
#[tauri::command]
async fn send_to_llm(
    app_handle: tauri::AppHandle,
    prompt: String
) -> Result<String, String> {
    match llm::send_to_llm(&app_handle, &prompt).await {
        Ok(response) => Ok(response),
        Err(e) => Err(format!("Failed to send to LLM: {}", e)),
    }
}

// Obsidian Commands
#[tauri::command]
async fn write_daily_note(
    app_handle: tauri::AppHandle,
    content: String
) -> Result<(), String> {
    match obsidian::write_daily_note(&app_handle, &content).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to write daily note: {}", e)),
    }
}

#[tauri::command]
async fn create_structured_note(
    app_handle: tauri::AppHandle,
    title: String,
    content: String
) -> Result<(), String> {
    match obsidian::create_structured_note(&app_handle, &title, &content).await {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to create structured note: {}", e)),
    }
}

// Export all commands for use in main.rs
pub fn export_commands() -> Vec<tauri::InvokeHandler> {
    vec![
        run_research_swarm,
        generate_obsidian_canvas,
        propose_action,
        generate_pin,
        send_package,
        approve_and_execute_action,
        trigger_dreaming_agent,
        list_plugins,
        reload_plugins,
        execute_plugin_action,
        export_encrypted_backup,
        restore_encrypted_backup,
        synthesize_document_moc,
        start_capture_loop,
        stop_capture_loop,
        redact_text,
        init_db,
        send_to_llm,
        write_daily_note,
        create_structured_note,
    ]
}