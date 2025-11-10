pub mod embeddings;
pub mod bm25;
pub mod hybrid;

pub use embeddings::{EmbeddingEngine, Embedding};
pub use bm25::BM25Engine;
pub use hybrid::HybridSearchEngine;

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// A document in the RAG system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub content: String,
    pub metadata: std::collections::HashMap<String, String>,
    pub timestamp: u64,
}

impl Document {
    pub fn new(id: String, content: String) -> Self {
        Self {
            id,
            content,
            metadata: std::collections::HashMap::new(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }
}

/// Search result from RAG system
#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub document: Document,
    pub score: f64,
    pub source: String, // "embedding", "bm25", or "hybrid"
}

/// Main RAG system combining embeddings and BM25
pub struct RAGSystem {
    embedding_engine: EmbeddingEngine,
    bm25_engine: BM25Engine,
    hybrid_engine: HybridSearchEngine,
}

impl RAGSystem {
    pub fn new() -> Result<Self> {
        Ok(Self {
            embedding_engine: EmbeddingEngine::new(),
            bm25_engine: BM25Engine::new(),
            hybrid_engine: HybridSearchEngine::new(),
        })
    }

    /// Index a document
    pub fn index_document(&mut self, doc: Document) -> Result<()> {
        self.embedding_engine.index_document(&doc)?;
        self.bm25_engine.index_document(&doc)?;
        self.hybrid_engine.index_document(&doc)?;
        Ok(())
    }

    /// Search using embeddings only
    pub fn search_semantic(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        self.embedding_engine.search(query, limit)
    }

    /// Search using BM25 only
    pub fn search_keyword(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        self.bm25_engine.search(query, limit)
    }

    /// Search using hybrid approach (embeddings + BM25)
    pub fn search_hybrid(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        self.hybrid_engine.search(query, limit)
    }

    /// Get total document count
    pub fn document_count(&self) -> usize {
        self.bm25_engine.document_count()
    }
}

impl Default for RAGSystem {
    fn default() -> Self {
        Self::new().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rag_system() {
        let mut system = RAGSystem::new().unwrap();

        let doc1 = Document::new("1".to_string(), "The quick brown fox jumps".to_string());
        let doc2 = Document::new("2".to_string(), "The lazy dog sleeps".to_string());

        system.index_document(doc1).unwrap();
        system.index_document(doc2).unwrap();

        assert_eq!(system.document_count(), 2);
    }
}
