use anyhow::Result;
use dashmap::DashMap;
use std::sync::Arc;

use super::{Document, SearchResult};

/// Type alias for embedding vector
pub type Embedding = Vec<f32>;

/// Simple embedding engine using TF-IDF based vectors
/// In production, this would use a proper embedding model
pub struct EmbeddingEngine {
    /// Document ID -> embedding
    embeddings: Arc<DashMap<String, Embedding>>,
    /// Document ID -> document
    documents: Arc<DashMap<String, Document>>,
    /// Vocabulary for TF-IDF
    vocabulary: Arc<DashMap<String, usize>>,
}

impl EmbeddingEngine {
    pub fn new() -> Self {
        Self {
            embeddings: Arc::new(DashMap::new()),
            documents: Arc::new(DashMap::new()),
            vocabulary: Arc::new(DashMap::new()),
        }
    }

    /// Index a document by creating its embedding
    pub fn index_document(&mut self, doc: &Document) -> Result<()> {
        // Update vocabulary
        let tokens = self.tokenize(&doc.content);
        for token in &tokens {
            self.vocabulary
                .entry(token.clone())
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }

        // Create embedding (simplified TF-IDF)
        let embedding = self.create_embedding(&tokens);

        self.embeddings.insert(doc.id.clone(), embedding);
        self.documents.insert(doc.id.clone(), doc.clone());

        Ok(())
    }

    /// Search for similar documents
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        let query_tokens = self.tokenize(query);
        let query_embedding = self.create_embedding(&query_tokens);

        let mut results = Vec::new();

        for entry in self.embeddings.iter() {
            let doc_id = entry.key();
            let doc_embedding = entry.value();

            let similarity = self.cosine_similarity(&query_embedding, doc_embedding);

            if let Some(doc) = self.documents.get(doc_id) {
                results.push(SearchResult {
                    document: doc.clone(),
                    score: similarity as f64,
                    source: "embedding".to_string(),
                });
            }
        }

        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        results.truncate(limit);

        Ok(results)
    }

    /// Create a simple embedding vector using TF-IDF
    fn create_embedding(&self, tokens: &[String]) -> Embedding {
        let vocab_size = self.vocabulary.len().max(1);
        let mut embedding = vec![0.0f32; vocab_size.min(1000)]; // Limit size

        // Calculate term frequencies
        let mut tf: std::collections::HashMap<String, f32> = std::collections::HashMap::new();
        for token in tokens {
            *tf.entry(token.clone()).or_insert(0.0) += 1.0;
        }

        // Normalize
        let total = tokens.len() as f32;
        for (token, freq) in tf.iter_mut() {
            *freq /= total;

            // Map to embedding dimension
            if let Some(vocab_entry) = self.vocabulary.get(token) {
                let idx = *vocab_entry % embedding.len();
                embedding[idx] += *freq;
            }
        }

        // Normalize the embedding vector
        let magnitude: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if magnitude > 0.0 {
            for val in &mut embedding {
                *val /= magnitude;
            }
        }

        embedding
    }

    /// Calculate cosine similarity between two embeddings
    fn cosine_similarity(&self, a: &[f32], b: &[f32]) -> f32 {
        let min_len = a.len().min(b.len());
        let dot_product: f32 = a[..min_len]
            .iter()
            .zip(&b[..min_len])
            .map(|(x, y)| x * y)
            .sum();

        let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

        if magnitude_a > 0.0 && magnitude_b > 0.0 {
            dot_product / (magnitude_a * magnitude_b)
        } else {
            0.0
        }
    }

    /// Tokenize text
    fn tokenize(&self, text: &str) -> Vec<String> {
        text.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty() && s.len() > 2)
            .map(|s| s.to_string())
            .collect()
    }

    pub fn document_count(&self) -> usize {
        self.documents.len()
    }
}

impl Default for EmbeddingEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedding_engine() {
        let mut engine = EmbeddingEngine::new();

        let doc = Document::new(
            "1".to_string(),
            "machine learning artificial intelligence".to_string(),
        );

        engine.index_document(&doc).unwrap();

        let results = engine.search("machine learning", 5).unwrap();
        assert!(!results.is_empty());
    }

    #[test]
    fn test_cosine_similarity() {
        let engine = EmbeddingEngine::new();

        let vec1 = vec![1.0, 0.0, 0.0];
        let vec2 = vec![1.0, 0.0, 0.0];
        let vec3 = vec![0.0, 1.0, 0.0];

        let sim1 = engine.cosine_similarity(&vec1, &vec2);
        let sim2 = engine.cosine_similarity(&vec1, &vec3);

        assert!((sim1 - 1.0).abs() < 0.01);
        assert!((sim2 - 0.0).abs() < 0.01);
    }
}
