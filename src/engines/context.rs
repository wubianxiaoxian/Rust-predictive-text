use anyhow::Result;
use dashmap::DashMap;
use std::collections::VecDeque;
use std::sync::Arc;

use crate::context::Context;
use crate::core::Prediction;

/// Context-aware prediction engine
/// Uses application context, user behavior, and semantic understanding
pub struct ContextEngine {
    /// Window size for context history
    window_size: usize,
    /// Context patterns: (context_key) -> (word -> count)
    context_patterns: Arc<DashMap<String, DashMap<String, usize>>>,
    /// Recent user patterns
    user_patterns: Arc<DashMap<String, Vec<String>>>,
}

impl ContextEngine {
    pub fn new(window_size: usize) -> Self {
        Self {
            window_size,
            context_patterns: Arc::new(DashMap::new()),
            user_patterns: Arc::new(DashMap::new()),
        }
    }

    /// Learn from input with context
    pub fn learn(&mut self, input: &str, context: &Context) -> Result<()> {
        let words = self.tokenize(input);
        if words.is_empty() {
            return Ok(());
        }

        // Learn from application context
        if let Some(app) = &context.application {
            let context_key = self.make_context_key(app, &context.context_type);

            for word in &words {
                let word_lower = word.to_lowercase();
                self.context_patterns
                    .entry(context_key.clone())
                    .or_insert_with(|| DashMap::new())
                    .entry(word_lower)
                    .and_modify(|count| *count += 1)
                    .or_insert(1);
            }
        }

        // Learn user patterns
        if let Some(user_id) = &context.user_id {
            self.user_patterns
                .entry(user_id.clone())
                .and_modify(|history| {
                    history.extend(words.iter().map(|s| s.to_string()));
                    if history.len() > self.window_size * 10 {
                        history.drain(0..self.window_size);
                    }
                })
                .or_insert_with(|| words.iter().map(|s| s.to_string()).collect());
        }

        Ok(())
    }

    /// Predict based on context
    pub fn predict(&self, input: &str, context: &Context) -> Result<Vec<Prediction>> {
        let mut predictions = Vec::new();

        // Get context-based predictions
        if let Some(app) = &context.application {
            let context_key = self.make_context_key(app, &context.context_type);

            if let Some(patterns) = self.context_patterns.get(&context_key) {
                let prefix = input.to_lowercase();
                let total: usize = patterns.iter().map(|entry| *entry.value()).sum();

                for entry in patterns.iter() {
                    let word = entry.key();
                    if word.starts_with(&prefix) || prefix.is_empty() {
                        let count = *entry.value();
                        let confidence = (count as f64 / total as f64) * 0.8; // Slight reduction for context predictions

                        predictions.push(Prediction::new(
                            word.clone(),
                            confidence,
                            "context".to_string(),
                        ));
                    }
                }
            }
        }

        // Boost predictions based on user history
        if let Some(user_id) = &context.user_id {
            if let Some(history) = self.user_patterns.get(user_id) {
                predictions = self.boost_with_user_history(predictions, &history);
            }
        }

        // Sort by confidence
        predictions.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());

        Ok(predictions)
    }

    /// Boost predictions based on user history
    fn boost_with_user_history(
        &self,
        mut predictions: Vec<Prediction>,
        history: &[String],
    ) -> Vec<Prediction> {
        let recent_words: std::collections::HashSet<_> = history
            .iter()
            .rev()
            .take(self.window_size)
            .map(|s| s.to_lowercase())
            .collect();

        for pred in &mut predictions {
            if recent_words.contains(&pred.text) {
                pred.confidence *= 1.3; // 30% boost for recently used words
                pred.confidence = pred.confidence.min(1.0);
            }
        }

        predictions
    }

    /// Create a context key
    fn make_context_key(&self, app: &str, context_type: &str) -> String {
        format!("{}:{}", app, context_type)
    }

    /// Tokenize input into words
    fn tokenize(&self, input: &str) -> Vec<&str> {
        input
            .split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
            .filter(|s| !s.is_empty())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_learning() {
        let mut engine = ContextEngine::new(10);
        let mut context = Context::default();
        context.application = Some("VSCode".to_string());
        context.context_type = "code".to_string();

        engine.learn("function variable return", &context).unwrap();

        assert!(!engine.context_patterns.is_empty());
    }

    #[test]
    fn test_context_prediction() {
        let mut engine = ContextEngine::new(10);
        let mut context = Context::default();
        context.application = Some("Email".to_string());
        context.context_type = "email".to_string();

        // Learn email-specific patterns
        engine.learn("regards sincerely thanks", &context).unwrap();

        let predictions = engine.predict("", &context).unwrap();
        assert!(!predictions.is_empty());
    }
}
