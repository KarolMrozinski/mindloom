// src-tauri/src/llm/mod.rs

use serde::{Deserialize, Serialize};
use serde_json::json;
use reqwest;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LLMContext {
    pub window_title: String,
    pub process_name: String,
    pub extracted_text: String,
    pub clipboard_content: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LLMResponse {
    #[serde(rename = "type")]
    pub response_type: String,
    pub content: String,
    pub entities: Vec<LLMEntity>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LLMEntity {
    pub name: String,
    pub category: String,
    pub description: Option<String>,
    pub metadata: serde_json::Value,
}

impl Default for LLMResponse {
    fn default() -> Self {
        Self {
            response_type: "summary".to_string(),
            content: "".to_string(),
            entities: vec![],
        }
    }
}

pub async fn process_context_with_lm_studio(
    context: &LLMContext,
    base_url: &str
) -> Result<LLMResponse, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    // Build system prompt with structured output format
    let system_prompt = r#"
You are an expert AI assistant that analyzes context data from a productivity tool.
Your task is to:

1. Classify the content type (Code, Documentation, Product, Offer, Article/Research, Task, Contact)
2. Extract entities of various types in YAML frontmatter format
3. Generate a clear summary with actionable items

Respond only in valid JSON format with:
{
  "type": "<classification>",
  "content": "<summary>",
  "entities": [
    {
      "name": "<entity_name>",
      "category": "<type>", 
      "description": "<optional_description>",
      "metadata": {}
    }
  ]
}

Example output for a task:
{
  "type": "Task",
  "content": "Review the new API documentation and create test cases.",
  "entities": [
    {
      "name": "API Documentation",
      "category": "Documentation",
      "description": "New REST API specifications"
    }
  ]
}
"#;

    let prompt = format!(
        r#"Analyze this context:
Window Title: {}
Process Name: {}
Content:
{}

Classify and extract entities in JSON format."#,
        context.window_title, 
        context.process_name, 
        context.extracted_text
    );

    // Try to get a response from LM Studio
    let response = client.post(format!("{}/chat/completions", base_url))
        .json(&json!({
            "model": "Qwen-Coder",
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": prompt}
            ],
            "response_format": {"type": "json_object"}
        }))
        .send()
        .await?;

    let json_response: serde_json::Value = response.json().await?;
    
    // Parse the JSON response
    if let Some(content) = json_response.get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|msg| msg.get("content")) {
        
        // Attempt to parse the content as JSON
        let parsed: Result<LLMResponse, _> = serde_json::from_str(content.as_str().unwrap_or("{}"));
        
        match parsed {
            Ok(response) => Ok(response),
            Err(_) => {
                eprintln!("Failed to parse LLM response as JSON. Raw response: {:?}", content);
                
                // Return default fallback
                Ok(LLMResponse {
                    response_type: "summary".to_string(),
                    content: format!("Raw analysis result:\n{}", content.as_str().unwrap_or("")),
                    entities: vec![],
                })
            }
        }
    } else {
        eprintln!("LLM returned unexpected JSON structure");
        
        // Return default fallback
        Ok(LLMResponse::default())
    }
}