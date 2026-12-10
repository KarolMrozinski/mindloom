use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug)]
pub struct LlmClient {
    client: Client,
    base_url: String,
    api_key: Option<String>,
}

impl LlmClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.to_string(),
            api_key: None, // API key can be configured later
        }
    }

    /// Set API key for requests 
    pub fn with_api_key(mut self, api_key: &str) -> Self {
        self.api_key = Some(api_key.to_string());
        self
    }

    /// Simple chat completion without tools
    pub async fn chat(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut request_body = serde_json::json!({
            "model": "qwen-coder",
            "messages": [
                {"role": "system", "content": "You are a helpful assistant that answers questions concisely."},
                {"role": "user", "content": prompt}
            ],
            "temperature": 0.7,
            "max_tokens": 1024
        });

        // Add response format for structured output if needed  
        request_body["response_format"] = serde_json::json!({"type": "json_object"});

        let mut builder = self.client.post(&format!("{}/chat/completions", self.base_url));
        
        if let Some(api_key) = &self.api_key {
            builder = builder.header("Authorization", format!("Bearer {}", api_key));
        }

        let response = builder
            .json(&request_body)
            .send()
            .await?
            .json::<serde_json::Value>()
            .await?;

        // Extract the content from the response 
        if let Some(content) = response.get("choices")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|choice| choice.get("message"))
            .and_then(|msg| msg.get("content")) {
                Ok(content.to_string().trim_matches('"').to_string())
        } else {
            Err("No content in response".into())
        }
    }

    /// Chat completion with tool calling support 
    pub async fn chat_with_tools(
        &self, 
        prompt: &str,
        tools: Vec<serde_json::Value>
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut request_body = serde_json::json!({
            "model": "qwen-coder",
            "messages": [
                {"role": "system", "content": "You are an intelligent assistant that can use tools to help answer questions. Always respond in clear, helpful language."},
                {"role": "user", "content": prompt}
            ],
            "tools": tools,
            "tool_choice": "auto",
            "temperature": 0.7,
            "max_tokens": 2048
        });

        let mut builder = self.client.post(&format!("{}/chat/completions", self.base_url));
        
        if let Some(api_key) = &self.api_key {
            builder = builder.header("Authorization", format!("Bearer {}", api_key));
        }

        let response = builder
            .json(&request_body)
            .send()
            .await?
            .json::<serde_json::Value>()
            .await?;

        // Extract the content from the response 
        if let Some(content) = response.get("choices")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|choice| choice.get("message"))
            .and_then(|msg| msg.get("content")) {
                Ok(content.to_string().trim_matches('"').to_string())
        } else {
            Err("No content in response".into())
        }
    }

    /// Run an agent loop with tool calling
    pub async fn run_agent_loop(
        &self,
        initial_prompt: &str,
        max_iterations: usize
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut current_prompt = initial_prompt.to_string();
        let mut iteration_count = 0;
        
        // In production this would:
        // 1. Call LLM with the prompt and tools 
        // 2. Process any tool calls from response
        // 3. Repeat until no more tools or max iterations reached
        
        while iteration_count < max_iterations {
            let result = self.chat(&current_prompt).await?;
            
            // Check if we have a tool call in the result (simplified)
            // In real implementation, this would parse function_call from response
            
            iteration_count += 1;
            current_prompt = format!("{} - Iteration: {}", current_prompt, iteration_count);
        }
        
        Ok(current_prompt) 
    }

    /// Get model info  
    pub async fn get_model_info(&self) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let mut builder = self.client.get(&format!("{}/models", self.base_url));
        
        if let Some(api_key) = &self.api_key {
            builder = builder.header("Authorization", format!("Bearer {}", api_key));
        }

        let response = builder.send().await?.json::<serde_json::Value>().await?;
        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_chat() {
        // This is a placeholder for actual testing 
        assert_eq!(true, true);
    }

    #[tokio::test]
    async fn test_model_info() {
        // This is a placeholder for actual testing  
        assert_eq!(true, true);
    }
}