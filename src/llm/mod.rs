pub mod providers;
pub mod config;

pub use providers::{LLMProvider, OpenAIProvider, OpenRouterProvider};
pub use config::LLMConfig;

use async_trait::async_trait;
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Request to an LLM
#[derive(Debug, Clone, Serialize)]
pub struct LLMRequest {
    pub prompt: String,
    pub max_tokens: usize,
    pub temperature: f32,
    pub context: Option<String>,
}

/// Response from an LLM
#[derive(Debug, Clone, Deserialize)]
pub struct LLMResponse {
    pub text: String,
    pub confidence: Option<f64>,
    pub tokens_used: Option<usize>,
}

/// Trait for LLM providers
#[async_trait]
pub trait LLMService: Send + Sync {
    async fn complete(&self, request: &LLMRequest) -> Result<LLMResponse>;
    async fn predict_next(&self, input: &str, context: &str) -> Result<Vec<String>>;
}
