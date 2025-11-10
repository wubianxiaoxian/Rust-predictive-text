use anyhow::Result;
use dashmap::DashMap;
use std::sync::Arc;

use crate::core::Prediction;

/// Frequency-based prediction engine
/// Learns word frequencies and predicts based on occurrence patterns
pub struct FrequencyEngine {
    /// Word frequency map
    word_freq: Arc<DashMap<String, usize>>,
    /// Total word count for probability calculation
    total_count: usize,
}

impl FrequencyEngine {
    pub fn new() -> Self {
        Self {
            word_freq: Arc::new(DashMap::new()),
            total_count: 0,
        }
    }

    /// Learn from input text
    pub fn learn(&mut self, input: &str) -> Result<()> {
        let words = self.tokenize(input);

        for word in words {
            let word_lower = word.to_lowercase();
            self.word_freq
                .entry(word_lower)
                .and_modify(|count| *count += 1)
                .or_insert(1);
            self.total_count += 1;
        }

        Ok(())
    }

    /// Predict based on prefix matching
    pub fn predict(&self, prefix: &str) -> Result<Vec<Prediction>> {
        if prefix.is_empty() {
            return Ok(Vec::new());
        }

        let prefix_lower = prefix.to_lowercase();
        let mut predictions = Vec::new();

        // Find all words starting with the prefix
        for entry in self.word_freq.iter() {
            if entry.key().starts_with(&prefix_lower) {
                let freq = *entry.value();
                let confidence = self.calculate_confidence(freq);

                predictions.push(Prediction::new(
                    entry.key().clone(),
                    confidence,
                    "frequency".to_string(),
                ));
            }
        }

        // Sort by confidence (descending)
        predictions.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());

        Ok(predictions)
    }

    /// Calculate confidence score based on frequency
    fn calculate_confidence(&self, freq: usize) -> f64 {
        if self.total_count == 0 {
            return 0.0;
        }

        let probability = freq as f64 / self.total_count as f64;

        // Apply logarithmic scaling to make differences more significant
        let confidence = (probability * 1000.0).ln() / 10.0;
        confidence.max(0.0).min(1.0)
    }

    /// Tokenize input into words
    fn tokenize(&self, input: &str) -> Vec<&str> {
        input
            .split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// Get total word count
    pub fn word_count(&self) -> usize {
        self.word_freq.len()
    }

    /// Get frequency of a specific word
    pub fn get_frequency(&self, word: &str) -> usize {
        self.word_freq
            .get(&word.to_lowercase())
            .map(|v| *v)
            .unwrap_or(0)
    }
}

impl Default for FrequencyEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frequency_learning() {
        let mut engine = FrequencyEngine::new();

        engine.learn("hello world").unwrap();
        engine.learn("hello there").unwrap();
        engine.learn("hello").unwrap();

        assert_eq!(engine.get_frequency("hello"), 3);
        assert_eq!(engine.get_frequency("world"), 1);
    }

    #[test]
    fn test_frequency_prediction() {
        let mut engine = FrequencyEngine::new();

        engine.learn("apple banana apple cherry apple").unwrap();

        let predictions = engine.predict("a").unwrap();
        assert!(!predictions.is_empty());

        // "apple" should have highest confidence
        assert_eq!(predictions[0].text, "apple");
    }
}
