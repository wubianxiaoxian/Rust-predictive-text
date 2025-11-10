//! # Rust Predictive System
//!
//! A high-performance, production-ready predictive text system with:
//! - Multi-algorithm prediction (frequency, N-gram, context-aware)
//! - Machine learning from user behavior
//! - LLM API integration (OpenAI, OpenRouter)
//! - RAG system (embeddings + BM25 hybrid search)
//! - Real-time performance optimizations

pub mod core;
pub mod engines;
pub mod context;
pub mod llm;
pub mod rag;
pub mod learning;
pub mod utils;

pub use core::{PredictiveSystem, Prediction, PredictionConfig};
pub use engines::{FrequencyEngine, NgramEngine, ContextEngine};
pub use context::{Context, ContextAnalyzer};
pub use llm::{LLMProvider, LLMConfig, OpenAIProvider};
pub use rag::{RAGSystem, Document, SearchResult};

use anyhow::Result;

/// Initialize the predictive system with default configuration
pub fn init() -> Result<PredictiveSystem> {
    PredictiveSystem::new(PredictionConfig::default())
}

/// Initialize with custom configuration
pub fn init_with_config(config: PredictionConfig) -> Result<PredictiveSystem> {
    PredictiveSystem::new(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_initialization() {
        let system = init();
        assert!(system.is_ok());
    }
}
