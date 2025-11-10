use anyhow::Result;
use dashmap::DashMap;
use std::collections::VecDeque;
use std::sync::Arc;

use crate::core::Prediction;

/// N-gram based prediction engine
/// Uses sequences of words to predict the next word
pub struct NgramEngine {
    /// N-gram size (e.g., 2 for bigram, 3 for trigram)
    n: usize,
    /// N-gram frequency map: (prefix words) -> (next word -> count)
    ngrams: Arc<DashMap<String, DashMap<String, usize>>>,
}

impl NgramEngine {
    pub fn new(n: usize) -> Self {
        Self {
            n: n.max(2), // Minimum bigram
            ngrams: Arc::new(DashMap::new()),
        }
    }

    /// Learn from input text
    pub fn learn(&mut self, input: &str) -> Result<()> {
        let words = self.tokenize(input);
        if words.len() < 2 {
            return Ok(());
        }

        // Use sliding window to extract n-grams
        for window in words.windows(self.n) {
            let prefix = self.make_key(&window[0..window.len() - 1]);
            let next_word = window[window.len() - 1].to_lowercase();

            self.ngrams
                .entry(prefix)
                .or_insert_with(|| DashMap::new())
                .entry(next_word)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }

        Ok(())
    }

    /// Predict the next word based on input context
    pub fn predict(&self, input: &str) -> Result<Vec<Prediction>> {
        let words = self.tokenize(input);
        if words.is_empty() {
            return Ok(Vec::new());
        }

        // Extract the last (n-1) words as context
        let context_len = (self.n - 1).min(words.len());
        let context = &words[words.len() - context_len..];
        let key = self.make_key(context);

        let mut predictions = Vec::new();

        if let Some(next_words) = self.ngrams.get(&key) {
            let total: usize = next_words.iter().map(|entry| *entry.value()).sum();

            for entry in next_words.iter() {
                let word = entry.key();
                let count = *entry.value();
                let confidence = count as f64 / total as f64;

                predictions.push(Prediction::new(
                    word.clone(),
                    confidence,
                    format!("{}-gram", self.n),
                ));
            }
        }

        // Sort by confidence (descending)
        predictions.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());

        Ok(predictions)
    }

    /// Create a key from word sequence
    fn make_key(&self, words: &[&str]) -> String {
        words
            .iter()
            .map(|w| w.to_lowercase())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Tokenize input into words
    fn tokenize(&self, input: &str) -> Vec<&str> {
        input
            .split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// Get total n-gram count
    pub fn ngram_count(&self) -> usize {
        self.ngrams.len()
    }

    /// Get the n value
    pub fn get_n(&self) -> usize {
        self.n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ngram_learning() {
        let mut engine = NgramEngine::new(3);

        engine.learn("the quick brown fox").unwrap();
        engine.learn("the quick red fox").unwrap();

        assert!(engine.ngram_count() > 0);
    }

    #[test]
    fn test_ngram_prediction() {
        let mut engine = NgramEngine::new(3);

        // Learn some patterns
        engine.learn("hello world today").unwrap();
        engine.learn("hello world tomorrow").unwrap();
        engine.learn("hello world").unwrap();

        // Predict what comes after "hello world"
        let predictions = engine.predict("hello world").unwrap();
        assert!(!predictions.is_empty());
    }

    #[test]
    fn test_bigram() {
        let mut engine = NgramEngine::new(2);

        engine.learn("cat dog cat dog cat dog").unwrap();

        let predictions = engine.predict("cat").unwrap();
        assert!(!predictions.is_empty());
        assert_eq!(predictions[0].text, "dog");
    }
}
