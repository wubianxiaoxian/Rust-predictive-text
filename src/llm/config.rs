use serde::{Deserialize, Serialize};

/// Configuration for LLM integration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    /// Provider type (openai, openrouter, etc.)
    pub provider: String,
    /// API key
    pub api_key: String,
    /// Model name (e.g., "gpt-4", "claude-3")
    pub model: String,
    /// API endpoint (optional, for custom endpoints)
    pub endpoint: Option<String>,
    /// Max tokens per request
    pub max_tokens: usize,
    /// Temperature for generation
    pub temperature: f32,
    /// Timeout in seconds
    pub timeout_secs: u64,
}

impl Default for LLMConfig {
    fn default() -> Self {
        Self {
            provider: "openai".to_string(),
            api_key: String::new(),
            model: "gpt-3.5-turbo".to_string(),
            endpoint: None,
            max_tokens: 50,
            temperature: 0.7,
            timeout_secs: 10,
        }
    }
}

impl LLMConfig {
    pub fn openai(api_key: String) -> Self {
        Self {
            provider: "openai".to_string(),
            api_key,
            model: "gpt-3.5-turbo".to_string(),
            endpoint: Some("https://api.openai.com/v1/chat/completions".to_string()),
            ..Default::default()
        }
    }

    pub fn openrouter(api_key: String, model: String) -> Self {
        Self {
            provider: "openrouter".to_string(),
            api_key,
            model,
            endpoint: Some("https://openrouter.ai/api/v1/chat/completions".to_string()),
            ..Default::default()
        }
    }
}
