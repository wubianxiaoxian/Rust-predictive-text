use anyhow::Result;
use std::collections::HashMap;

use super::{BM25Engine, Document, EmbeddingEngine, SearchResult};

/// Hybrid search engine combining embeddings and BM25
pub struct HybridSearchEngine {
    embedding_engine: EmbeddingEngine,
    bm25_engine: BM25Engine,
    /// Weight for embedding scores (0.0 - 1.0)
    embedding_weight: f64,
    /// Weight for BM25 scores (0.0 - 1.0)
    bm25_weight: f64,
}

impl HybridSearchEngine {
    pub fn new() -> Self {
        Self {
            embedding_engine: EmbeddingEngine::new(),
            bm25_engine: BM25Engine::new(),
            embedding_weight: 0.5,
            bm25_weight: 0.5,
        }
    }

    pub fn with_weights(embedding_weight: f64, bm25_weight: f64) -> Self {
        Self {
            embedding_engine: EmbeddingEngine::new(),
            bm25_engine: BM25Engine::new(),
            embedding_weight,
            bm25_weight,
        }
    }

    /// Index a document in both engines
    pub fn index_document(&mut self, doc: &Document) -> Result<()> {
        self.embedding_engine.index_document(doc)?;
        self.bm25_engine.index_document(doc)?;
        Ok(())
    }

    /// Hybrid search combining both approaches
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        // Get results from both engines
        let embedding_results = self.embedding_engine.search(query, limit * 2)?;
        let bm25_results = self.bm25_engine.search(query, limit * 2)?;

        // Normalize and combine scores
        let embedding_scores = self.normalize_scores(&embedding_results);
        let bm25_scores = self.normalize_scores(&bm25_results);

        // Merge scores
        let mut combined_scores: HashMap<String, f64> = HashMap::new();

        for (doc_id, score) in embedding_scores {
            *combined_scores.entry(doc_id).or_insert(0.0) += score * self.embedding_weight;
        }

        for (doc_id, score) in bm25_scores {
            *combined_scores.entry(doc_id).or_insert(0.0) += score * self.bm25_weight;
        }

        // Convert to search results
        let mut results: Vec<SearchResult> = Vec::new();

        for result in embedding_results.iter().chain(bm25_results.iter()) {
            let doc_id = &result.document.id;
            if let Some(&score) = combined_scores.get(doc_id) {
                // Check if we already have this document
                if !results.iter().any(|r| r.document.id == *doc_id) {
                    results.push(SearchResult {
                        document: result.document.clone(),
                        score,
                        source: "hybrid".to_string(),
                    });
                }
            }
        }

        // Sort by combined score
        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        results.truncate(limit);

        Ok(results)
    }

    /// Normalize scores to 0-1 range
    fn normalize_scores(&self, results: &[SearchResult]) -> HashMap<String, f64> {
        if results.is_empty() {
            return HashMap::new();
        }

        let max_score = results
            .iter()
            .map(|r| r.score)
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap_or(1.0);

        let min_score = results
            .iter()
            .map(|r| r.score)
            .min_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap_or(0.0);

        let range = max_score - min_score;

        results
            .iter()
            .map(|r| {
                let normalized = if range > 0.0 {
                    (r.score - min_score) / range
                } else {
                    1.0
                };
                (r.document.id.clone(), normalized)
            })
            .collect()
    }

    pub fn document_count(&self) -> usize {
        self.bm25_engine.document_count()
    }
}

impl Default for HybridSearchEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hybrid_search() {
        let mut engine = HybridSearchEngine::new();

        let doc1 = Document::new(
            "1".to_string(),
            "machine learning and artificial intelligence".to_string(),
        );
        let doc2 = Document::new("2".to_string(), "deep learning neural networks".to_string());
        let doc3 = Document::new("3".to_string(), "natural language processing".to_string());

        engine.index_document(&doc1).unwrap();
        engine.index_document(&doc2).unwrap();
        engine.index_document(&doc3).unwrap();

        let results = engine.search("machine learning", 5).unwrap();
        assert!(!results.is_empty());
    }
}
