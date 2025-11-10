use async_trait::async_trait;
use anyhow::{anyhow, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use super::{LLMConfig, LLMRequest, LLMResponse, LLMService};

/// Trait for LLM providers
#[async_trait]
pub trait LLMProvider: Send + Sync {
    async fn complete(&self, request: &LLMRequest) -> Result<LLMResponse>;
}

/// OpenAI provider
pub struct OpenAIProvider {
    config: LLMConfig,
    client: Client,
}

impl OpenAIProvider {
    pub fn new(config: LLMConfig) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()?;

        Ok(Self { config, client })
    }

    fn build_prompt(&self, input: &str, context: Option<&str>) -> String {
        if let Some(ctx) = context {
            format!(
                "Context: {}\n\nComplete the following text naturally: {}",
                ctx, input
            )
        } else {
            format!("Complete the following text naturally: {}", input)
        }
    }
}

#[async_trait]
impl LLMProvider for OpenAIProvider {
    async fn complete(&self, request: &LLMRequest) -> Result<LLMResponse> {
        let endpoint = self
            .config
            .endpoint
            .as_ref()
            .ok_or_else(|| anyhow!("No endpoint configured"))?;

        let payload = serde_json::json!({
            "model": self.config.model,
            "messages": [
                {
                    "role": "system",
                    "content": "You are a helpful text completion assistant. Provide natural, contextual completions."
                },
                {
                    "role": "user",
                    "content": request.prompt
                }
            ],
            "max_tokens": request.max_tokens,
            "temperature": request.temperature,
        });

        let response = self
            .client
            .post(endpoint)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(anyhow!("API error: {}", error_text));
        }

        let data: OpenAIResponse = response.json().await?;

        Ok(LLMResponse {
            text: data
                .choices
                .first()
                .map(|c| c.message.content.clone())
                .unwrap_or_default(),
            confidence: None,
            tokens_used: data.usage.map(|u| u.total_tokens),
        })
    }
}

#[async_trait]
impl LLMService for OpenAIProvider {
    async fn complete(&self, request: &LLMRequest) -> Result<LLMResponse> {
        LLMProvider::complete(self, request).await
    }

    async fn predict_next(&self, input: &str, context: &str) -> Result<Vec<String>> {
        let prompt = format!(
            "Context: {}\n\nWhat are the 3 most likely next words after: \"{}\"?\nProvide only the words, separated by commas.",
            context, input
        );

        let request = LLMRequest {
            prompt,
            max_tokens: 20,
            temperature: 0.5,
            context: None,
        };

        let response = self.complete(&request).await?;

        Ok(response
            .text
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect())
    }
}

/// OpenRouter provider
pub struct OpenRouterProvider {
    config: LLMConfig,
    client: Client,
}

impl OpenRouterProvider {
    pub fn new(config: LLMConfig) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()?;

        Ok(Self { config, client })
    }
}

#[async_trait]
impl LLMProvider for OpenRouterProvider {
    async fn complete(&self, request: &LLMRequest) -> Result<LLMResponse> {
        let endpoint = self
            .config
            .endpoint
            .as_ref()
            .ok_or_else(|| anyhow!("No endpoint configured"))?;

        let payload = serde_json::json!({
            "model": self.config.model,
            "messages": [
                {
                    "role": "user",
                    "content": request.prompt
                }
            ],
            "max_tokens": request.max_tokens,
            "temperature": request.temperature,
        });

        let response = self
            .client
            .post(endpoint)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .header("HTTP-Referer", "https://github.com/your-repo")
            .json(&payload)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(anyhow!("API error: {}", error_text));
        }

        let data: OpenAIResponse = response.json().await?;

        Ok(LLMResponse {
            text: data
                .choices
                .first()
                .map(|c| c.message.content.clone())
                .unwrap_or_default(),
            confidence: None,
            tokens_used: data.usage.map(|u| u.total_tokens),
        })
    }
}

// Response structures
#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Deserialize)]
struct Message {
    content: String,
}

#[derive(Debug, Deserialize)]
struct Usage {
    total_tokens: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_openai_provider_creation() {
        let config = LLMConfig::openai("test_key".to_string());
        let provider = OpenAIProvider::new(config);
        assert!(provider.is_ok());
    }

    #[test]
    fn test_openrouter_provider_creation() {
        let config = LLMConfig::openrouter("test_key".to_string(), "gpt-3.5-turbo".to_string());
        let provider = OpenRouterProvider::new(config);
        assert!(provider.is_ok());
    }
}
