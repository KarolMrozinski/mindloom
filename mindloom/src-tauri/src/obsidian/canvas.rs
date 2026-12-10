use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasNode {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub title: String,
    pub content_preview: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CanvasGenerator {}

impl CanvasGenerator {
    pub fn new() -> Self {
        CanvasGenerator {}
    }
    
    pub fn generate_obsidian_canvas(
        &mut self,
        topic: &str,
        nodes: Vec<CanvasNode>,
        output_path: &std::path::Path
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Create the canvas JSON structure
        let mut edges = vec![];
        
        // Add connections between consecutive nodes (simplified)
        for i in 0..nodes.len().saturating_sub(1) {
            edges.push(CanvasEdge {
                id: format!("edge_{}_{}", i, i + 1),
                source_node_id: nodes[i].id.clone(),
                target_node_id: nodes[i + 1].id.clone(),
                type_: "arrow".to_string(),
            });
        }
        
        let canvas_json = serde_json::json!({
            "nodes": nodes,
            "edges": edges,
            "meta": {
                "topic": topic,
                "generated_at": chrono::Utc::now().to_rfc3339()
            }
        });
        
        // Create parent directory if it doesn't exist
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        // Write to file  
        let mut file = File::create(output_path)?;
        writeln!(file, "{}", serde_json::to_string_pretty(&canvas_json)?)?;
        
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CanvasEdge {
    id: String,
    source_node_id: String,
    target_node_id: String,
    type_: String,
}