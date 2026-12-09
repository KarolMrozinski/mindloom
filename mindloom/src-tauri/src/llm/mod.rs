use std::collections::HashMap;

use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};
use tokio_stream::Stream;
use futures_util::stream::StreamExt;

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    pub model_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    pub response_format: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub choices: Vec<Choice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Choice {
    pub delta: Delta,
    pub index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Delta {
    pub content: Option<String>,
}

pub struct LlmClient {
    client: Client,
    config: LlmConfig,
}

impl LlmClient {
    pub fn new(config: &LlmConfig) -> Self {
        let client = Client::new();
        
        Self {
            client,
            config: config.clone(),
        }
    }

    /// Make a regular chat completion request
    pub async fn chat(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are an intelligent assistant helping with personal knowledge management. Always respond clearly and concisely.".to_string()
            },
            ChatMessage {
                role: "user".to_string(), 
                content: prompt.to_string()
            }
        ];

        let request = ChatRequest {
            model: self.config.model_name.clone(),
            messages,
            stream: false,
            response_format: Some(serde_json::json!({
                "type": "json_object"
            }))
        };

        // Build URL for chat completions
        let url = format!("{}/chat/completions", self.config.base_url.trim_end_matches('/'));
        
        let mut builder = self.client.post(&url)
            .header("Content-Type", "application/json");
            
        if let Some(api_key) = &self.config.api_key {
            builder = builder.header("Authorization", format!("Bearer {}", api_key));
        }

        // Send request
        let response: ChatResponse = builder
            .json(&request)
            .send()
            .await?
            .json()
            .await?;

        // Extract content from the first choice
        if let Some(choice) = response.choices.first() {
            Ok(choice.delta.content.clone().unwrap_or_default())
        } else {
            Ok("No response generated.".to_string())
        }
    }

    /// Stream chat completion tokens (for real-time RAG responses)
    pub async fn stream_chat(&self, prompt: &str) -> Result<impl Stream<Item = Result<String, reqwest::Error>>, Box<dyn std::error::Error>> {
        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are an intelligent assistant helping with personal knowledge management. Always respond clearly and concisely.".to_string()
            },
            ChatMessage {
                role: "user".to_string(), 
                content: prompt.to_string()
            }
        ];

        let request = ChatRequest {
            model: self.config.model_name.clone(),
            messages,
            stream: true, // Enable streaming
            response_format: None // No specific format for streaming responses
        };

        // Build URL for chat completions  
        let url = format!("{}/chat/completions", self.config.base_url.trim_end_matches('/'));
        
        let mut builder = self.client.post(&url)
            .header("Content-Type", "application/json");
            
        if let Some(api_key) = &self.config.api_key {
            builder = builder.header("Authorization", format!("Bearer {}", api_key));
        }

        // Send request and get response stream
        let response: Response = builder
            .json(&request)
            .send()
            .await?;

        // Create a custom stream from the server-sent events 
        let stream = response.bytes_stream().map(|result| {
            match result {
                Ok(bytes) => {
                    // Parse each line as SSE (Server-Sent Event)
                    if let Ok(sse_line) = std::str::from_utf8(&bytes) {
                        // Extract the delta content from data field
                        if sse_line.starts_with("data:") {
                            let json_str = &sse_line[5..].trim();
                            if json_str == "[DONE]" {
                                return Err(reqwest::Error::new(std::io::ErrorKind::Other, "Stream ended"));
                            }
                            
                            // Try to parse the JSON
                            match serde_json::from_str::<ChatResponse>(json_str) {
                                Ok(response) => {
                                    if let Some(choice) = response.choices.first() {
                                        if let Some(content) = &choice.delta.content {
                                            return Ok(content.clone());
                                        }
                                    }
                                    return Err(reqwest::Error::new(std::io::ErrorKind::Other, "No content in stream"));
                                },
                                Err(_) => return Err(reqwest::Error::new(std::io::ErrorKind::Other, format!("Failed to parse JSON: {}", json_str))),
                            }
                        } else {
                            // Not a data line, skip
                            Ok(String::new())
                        }
                    } else {
                        Err(reqwest::Error::new(std::io::ErrorKind::Other, "Invalid UTF-8 in stream"))
                    }
                },
                Err(e) => Err(e),
            }
        });

        Ok(stream)
    }
}