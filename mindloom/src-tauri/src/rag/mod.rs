use std::collections::HashMap;

use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};
use tokio_stream::Stream;
use futures_util::stream::StreamExt;
use tauri::Manager;

use crate::db::Database;
use crate::llm::LlmClient;
use crate::privacy::PrivacyEngine;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: i64,
    pub content: String,
    pub similarity_score: f32,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RrfResult {
    pub id: i64,
    pub content: String,
    pub score: f32,
    pub metadata: HashMap<String, serde_json::Value>,
}

pub struct RagEngine {
    db: Database,
    llm_client: LlmClient,
    privacy_engine: PrivacyEngine,
}

impl RagEngine {
    pub fn new(db: Database, llm_client: LlmClient, privacy_engine: PrivacyEngine) -> Self {
        Self {
            db,
            llm_client,
            privacy_engine,
        }
    }

    /// Performs hybrid search combining FTS5 and vector similarity
    pub async fn hybrid_search(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<RrfResult>, Box<dyn std::error::Error>> {
        // Get results from both sources - FTS5 full text search and vector similarity
        let fts_results = self.db.search_fts(query, limit).await?;
        let vector_results = self.db.search_vectors(query, limit).await?;

        // Combine using Reciprocal Rank Fusion (RRF)
        let mut combined: HashMap<i64, RrfResult> = HashMap::new();

        // Process FTS results
        for result in fts_results {
            let id = result.id;
            let score = 1.0 / (1.0 + result.rank as f32); // Reciprocal rank scoring

            if combined.contains_key(&id) {
                combined.get_mut(&id).unwrap().score += score;
            } else {
                combined.insert(
                    id,
                    RrfResult {
                        id,
                        content: result.content,
                        score,
                        metadata: result.metadata,
                    },
                );
            }
        }

        // Process vector results
        for result in vector_results {
            let id = result.id;
            let score = 1.0 / (1.0 + result.rank as f32); // Reciprocal rank scoring

            if combined.contains_key(&id) {
                combined.get_mut(&id).unwrap().score += score;
            } else {
                combined.insert(
                    id,
                    RrfResult {
                        id,
                        content: result.content,
                        score,
                        metadata: result.metadata,
                    },
                );
            }
        }

        // Sort by combined scores (descending)
        let mut results: Vec<RrfResult> = combined.into_values().collect();
        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

        Ok(results)
    }

    pub async fn stream_rag_query(
        &self,
        query: String,
        app_handle: tauri::AppHandle,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Get top 5 most relevant context chunks
        let results = self.hybrid_search(&query, 5).await?;
        
        if results.is_empty() {
            return Ok(());
        }

        // Format the context for LLM
        let formatted_context: Vec<String> = results.iter()
            .map(|r| format!("Context ID {}: {}\nMetadata: {:?}", r.id, r.content, r.metadata))
            .collect();

        let prompt = format!(
            "You are a helpful AI assistant with access to my personal knowledge base. 
            I will provide you with context from my recent activities and memories.
            
            Context:
            {}
            
            Question: {}

            Please provide a comprehensive response based on the information provided.",
            formatted_context.join("\n\n"),
            query
        );

        // Stream LLM response using reqwest client
        let stream = self.llm_client.stream_chat(&prompt).await?;
        
        // Send tokens as they become available
        tokio::pin!(stream);
        while let Some(chunk) = stream.next().await {
            match chunk {
                Ok(token) => {
                    if !token.trim().is_empty() {
                        app_handle.emit("rag-token", token.to_string()).unwrap();
                    }
                }
                Err(e) => {
                    eprintln!("Error in LLM streaming: {}", e);
                    break;
                }
            }
        }

        Ok(())
    }
}