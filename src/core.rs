use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::engines::{ContextEngine, FrequencyEngine, NgramEngine};
use crate::context::Context;
use crate::learning::LearningSystem;

/// Configuration for the predictive system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionConfig {
    /// Maximum number of predictions to return
    pub max_predictions: usize,
    /// Minimum confidence threshold (0.0 - 1.0)
    pub min_confidence: f64,
    /// Enable learning from user input
    pub enable_learning: bool,
    /// Cache size for predictions
    pub cache_size: usize,
    /// N-gram size (typically 2-4)
    pub ngram_size: usize,
    /// Context window size (number of previous words to consider)
    pub context_window: usize,
}

impl Default for PredictionConfig {
    fn default() -> Self {
        Self {
            max_predictions: 5,
            min_confidence: 0.1,
            enable_learning: true,
            cache_size: 1000,
            ngram_size: 3,
            context_window: 10,
        }
    }
}

/// A single prediction result
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Prediction {
    /// The predicted text
    pub text: String,
    /// Confidence score (0.0 - 1.0)
    pub confidence: f64,
    /// Source of the prediction (frequency, ngram, context, llm, etc.)
    pub source: String,
    /// Additional metadata
    pub metadata: Option<serde_json::Value>,
}

impl Prediction {
    pub fn new(text: String, confidence: f64, source: String) -> Self {
        Self {
            text,
            confidence,
            source,
            metadata: None,
        }
    }

    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

/// Main predictive system that orchestrates different prediction engines
pub struct PredictiveSystem {
    config: PredictionConfig,
    frequency_engine: Arc<RwLock<FrequencyEngine>>,
    ngram_engine: Arc<RwLock<NgramEngine>>,
    context_engine: Arc<RwLock<ContextEngine>>,
    learning_system: Arc<RwLock<LearningSystem>>,
}

impl PredictiveSystem {
    /// Create a new predictive system with the given configuration
    pub fn new(config: PredictionConfig) -> Result<Self> {
        Ok(Self {
            frequency_engine: Arc::new(RwLock::new(FrequencyEngine::new())),
            ngram_engine: Arc::new(RwLock::new(NgramEngine::new(config.ngram_size))),
            context_engine: Arc::new(RwLock::new(ContextEngine::new(config.context_window))),
            learning_system: Arc::new(RwLock::new(LearningSystem::new())),
            config,
        })
    }

    /// Get predictions for the given input
    pub async fn predict(&self, input: &str, context: &Context) -> Result<Vec<Prediction>> {
        let mut all_predictions = Vec::new();

        // Get predictions from each engine
        let freq_predictions = self.frequency_engine.read().await.predict(input)?;
        let ngram_predictions = self.ngram_engine.read().await.predict(input)?;
        let context_predictions = self.context_engine.read().await.predict(input, context)?;

        all_predictions.extend(freq_predictions);
        all_predictions.extend(ngram_predictions);
        all_predictions.extend(context_predictions);

        // Merge and rank predictions
        let merged = self.merge_predictions(all_predictions);

        // Filter by confidence and limit results
        let filtered: Vec<Prediction> = merged
            .into_iter()
            .filter(|p| p.confidence >= self.config.min_confidence)
            .take(self.config.max_predictions)
            .collect();

        Ok(filtered)
    }

    /// Learn from user input (update models)
    pub async fn learn(&self, input: &str, selected: Option<&str>, context: &Context) -> Result<()> {
        if !self.config.enable_learning {
            return Ok(());
        }

        // Update all engines
        self.frequency_engine.write().await.learn(input)?;
        self.ngram_engine.write().await.learn(input)?;
        self.context_engine.write().await.learn(input, context)?;

        // Record learning event
        if let Some(selected_text) = selected {
            self.learning_system.write().await.record_selection(input, selected_text)?;
        }

        Ok(())
    }

    /// Merge predictions from different sources and rank them
    fn merge_predictions(&self, mut predictions: Vec<Prediction>) -> Vec<Prediction> {
        use std::collections::HashMap;

        let mut merged: HashMap<String, Prediction> = HashMap::new();

        for pred in predictions.drain(..) {
            merged
                .entry(pred.text.clone())
                .and_modify(|existing| {
                    // Boost confidence if multiple sources agree
                    existing.confidence = (existing.confidence + pred.confidence) / 2.0;
                    existing.confidence *= 1.2; // Bonus for agreement
                    existing.confidence = existing.confidence.min(1.0);
                })
                .or_insert(pred);
        }

        let mut result: Vec<_> = merged.into_values().collect();
        result.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());
        result
    }

    /// Get system statistics
    pub async fn get_stats(&self) -> Result<SystemStats> {
        Ok(SystemStats {
            total_words: self.frequency_engine.read().await.word_count(),
            ngram_count: self.ngram_engine.read().await.ngram_count(),
            learning_events: self.learning_system.read().await.event_count(),
        })
    }

    /// Save the system state to disk
    pub async fn save(&self, path: &str) -> Result<()> {
        // Implementation for persistence
        Ok(())
    }

    /// Load the system state from disk
    pub async fn load(&mut self, path: &str) -> Result<()> {
        // Implementation for loading
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct SystemStats {
    pub total_words: usize,
    pub ngram_count: usize,
    pub learning_events: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_prediction_system() {
        let system = PredictiveSystem::new(PredictionConfig::default()).unwrap();
        let context = Context::default();

        // Learn some patterns
        system.learn("hello world", None, &context).await.unwrap();
        system.learn("hello there", None, &context).await.unwrap();

        // Get predictions
        let predictions = system.predict("hel", &context).await.unwrap();
        assert!(!predictions.is_empty());
    }
}
