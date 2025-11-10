use anyhow::Result;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Event recorded when user selects a prediction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionEvent {
    pub input: String,
    pub selected: String,
    pub timestamp: u64,
    pub confidence: Option<f64>,
}

/// Learning system that improves predictions based on user behavior
pub struct LearningSystem {
    /// Selection history
    selections: Arc<DashMap<String, Vec<SelectionEvent>>>,
    /// User preferences: input_pattern -> preferred_completion
    preferences: Arc<DashMap<String, String>>,
    /// Total number of learning events
    event_count: usize,
}

impl LearningSystem {
    pub fn new() -> Self {
        Self {
            selections: Arc::new(DashMap::new()),
            preferences: Arc::new(DashMap::new()),
            event_count: 0,
        }
    }

    /// Record a selection event
    pub fn record_selection(&mut self, input: &str, selected: &str) -> Result<()> {
        let event = SelectionEvent {
            input: input.to_string(),
            selected: selected.to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            confidence: None,
        };

        self.selections
            .entry(input.to_string())
            .or_insert_with(Vec::new)
            .push(event);

        // Update preferences
        self.update_preferences(input, selected);

        self.event_count += 1;

        Ok(())
    }

    /// Update user preferences based on selection patterns
    fn update_preferences(&mut self, input: &str, selected: &str) {
        if let Some(mut selections) = self.selections.get_mut(input) {
            // Count frequencies
            let mut freq_map: std::collections::HashMap<String, usize> =
                std::collections::HashMap::new();

            for event in selections.iter() {
                *freq_map.entry(event.selected.clone()).or_insert(0) += 1;
            }

            // Find most common selection
            if let Some((most_common, _)) =
                freq_map.iter().max_by_key(|(_, count)| *count)
            {
                self.preferences
                    .insert(input.to_string(), most_common.clone());
            }
        }
    }

    /// Get preferred completion for input
    pub fn get_preference(&self, input: &str) -> Option<String> {
        self.preferences.get(input).map(|v| v.clone())
    }

    /// Get total number of learning events
    pub fn event_count(&self) -> usize {
        self.event_count
    }

    /// Get selection history for an input
    pub fn get_history(&self, input: &str) -> Vec<SelectionEvent> {
        self.selections
            .get(input)
            .map(|v| v.clone())
            .unwrap_or_default()
    }

    /// Calculate selection confidence for a prediction
    pub fn calculate_selection_confidence(&self, input: &str, prediction: &str) -> f64 {
        if let Some(history) = self.selections.get(input) {
            let total = history.len();
            let matches = history
                .iter()
                .filter(|e| e.selected == prediction)
                .count();

            if total > 0 {
                return matches as f64 / total as f64;
            }
        }

        0.0
    }
}

impl Default for LearningSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_learning_system() {
        let mut system = LearningSystem::new();

        system.record_selection("hel", "hello").unwrap();
        system.record_selection("hel", "hello").unwrap();
        system.record_selection("hel", "help").unwrap();

        assert_eq!(system.event_count(), 3);

        let preference = system.get_preference("hel");
        assert_eq!(preference, Some("hello".to_string()));
    }

    #[test]
    fn test_selection_confidence() {
        let mut system = LearningSystem::new();

        system.record_selection("test", "testing").unwrap();
        system.record_selection("test", "testing").unwrap();
        system.record_selection("test", "test").unwrap();

        let confidence = system.calculate_selection_confidence("test", "testing");
        assert!((confidence - 0.666).abs() < 0.01);
    }
}
