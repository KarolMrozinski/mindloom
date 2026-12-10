use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub tool_name: String,
    pub result: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value, // JSON schema
}

// Available tools for the LLM agent  
lazy_static::lazy_static! {
    static ref TOOLS: Vec<ToolDefinition> = vec![
        ToolDefinition {
            name: "search_memory".to_string(),
            description: "Search through captured context and clipboard history".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "query": {"type": "string", "description": "Search query"},
                    "time_range": {"type": "string", "description": "Time range for search"}
                },
                "required": ["query"]
            })
        },
        ToolDefinition {
            name: "read_obsidian_note".to_string(),
            description: "Read content of an existing Obsidian note".to_string(), 
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "title": {"type": "string", "description": "Title of the note to read"}
                },
                "required": ["title"]
            })
        },
        ToolDefinition {
            name: "create_obsidian_database_entry".to_string(),
            description: "Create a new structured note in Obsidian with YAML frontmatter".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "folder": {"type": "string", "description": "Folder path"},
                    "title": {"type": "string", "description": "Note title"}, 
                    "yaml_metadata": {"type": "object", "description": "YAML metadata"},
                    "markdown_body": {"type": "string", "description": "Markdown content"}
                },
                "required": ["folder", "title", "markdown_body"]
            })
        },
        ToolDefinition {
            name: "append_to_daily_note".to_string(),
            description: "Append content to today's daily note".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "content": {"type": "string", "description": "Content to append"}
                },
                "required": ["content"]
            })
        }
    ];
}

/// Execute a tool call and return result
pub async fn execute_tool_call(
    tool_call: &ToolCall,
) -> Result<ToolResult, Box<dyn std::error::Error>> {
    // In production this would:
    // 1. Call actual backend functions for each tool
    // 2. Return structured results
    
    let result = match tool_call.name.as_str() {
        "search_memory" => {
            // Simulate search result 
            serde_json::json!({
                "results": [
                    {"id": 1, "content": "Project planning notes", "type": "note"},
                    {"id": 2, "content": "Meeting summary from yesterday", "type": "session"}
                ]
            })
        },
        "read_obsidian_note" => {
            // Simulate reading note
            serde_json::json!({
                "title": "Project Planning",
                "content": "# Project Plan\nThis is the main project plan document.",
                "metadata": {"tags": ["project", "planning"], "created": "2026-12-09"}
            })
        },
        "create_obsidian_database_entry" => {
            // Simulate creating note
            serde_json::json!({
                "status": "success",
                "file_path": "MindLoom/Projects/project_plan.md"
            })
        },
        "append_to_daily_note" => {
            // Simulate appending to daily note  
            serde_json::json!({
                "status": "appended",
                "content_added": tool_call.arguments.get("content").unwrap_or(&serde_json::Value::Null).to_string()
            })
        },
        _ => serde_json::json!({"error": format!("Unknown tool: {}", tool_call.name)})
    };
    
    Ok(ToolResult {
        tool_name: tool_call.name.clone(),
        result,
    })
}

/// Get all available tools
pub fn get_available_tools() -> &'static Vec<ToolDefinition> {
    &TOOLS
}