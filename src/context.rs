use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Context information for predictions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    /// Current application (e.g., "VSCode", "Mail", "Slack")
    pub application: Option<String>,
    /// Type of context (e.g., "code", "email", "chat", "document")
    pub context_type: String,
    /// User identifier
    pub user_id: Option<String>,
    /// Additional metadata
    pub metadata: HashMap<String, String>,
    /// Previous text in the current session
    pub previous_text: Vec<String>,
    /// Current cursor position
    pub cursor_position: usize,
}

impl Default for Context {
    fn default() -> Self {
        Self {
            application: None,
            context_type: "general".to_string(),
            user_id: None,
            metadata: HashMap::new(),
            previous_text: Vec::new(),
            cursor_position: 0,
        }
    }
}

impl Context {
    pub fn new(context_type: String) -> Self {
        Self {
            context_type,
            ..Default::default()
        }
    }

    pub fn with_application(mut self, app: String) -> Self {
        self.application = Some(app);
        self
    }

    pub fn with_user(mut self, user_id: String) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn add_metadata(&mut self, key: String, value: String) {
        self.metadata.insert(key, value);
    }

    pub fn add_previous_text(&mut self, text: String) {
        self.previous_text.push(text);
        // Keep only last 50 entries
        if self.previous_text.len() > 50 {
            self.previous_text.remove(0);
        }
    }
}

/// Analyzes context to extract meaningful information
pub struct ContextAnalyzer;

impl ContextAnalyzer {
    /// Detect the context type from application name
    pub fn detect_context_type(app_name: &str) -> String {
        match app_name.to_lowercase().as_str() {
            name if name.contains("code") || name.contains("vim") || name.contains("idea") => {
                "code".to_string()
            }
            name if name.contains("mail") || name.contains("outlook") => "email".to_string(),
            name if name.contains("slack") || name.contains("discord") => "chat".to_string(),
            name if name.contains("word") || name.contains("pages") => "document".to_string(),
            name if name.contains("terminal") || name.contains("iterm") => "terminal".to_string(),
            _ => "general".to_string(),
        }
    }

    /// Extract keywords from text
    pub fn extract_keywords(text: &str) -> Vec<String> {
        text.split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
            .filter(|s| s.len() > 3) // Filter short words
            .map(|s| s.to_lowercase())
            .collect()
    }

    /// Determine if context is technical
    pub fn is_technical_context(context: &Context) -> bool {
        matches!(
            context.context_type.as_str(),
            "code" | "terminal" | "documentation"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_creation() {
        let context = Context::new("email".to_string())
            .with_application("Mail".to_string())
            .with_user("user123".to_string());

        assert_eq!(context.context_type, "email");
        assert_eq!(context.application, Some("Mail".to_string()));
    }

    #[test]
    fn test_context_detection() {
        assert_eq!(
            ContextAnalyzer::detect_context_type("VSCode"),
            "code"
        );
        assert_eq!(
            ContextAnalyzer::detect_context_type("Apple Mail"),
            "email"
        );
        assert_eq!(
            ContextAnalyzer::detect_context_type("Slack"),
            "chat"
        );
    }
}
