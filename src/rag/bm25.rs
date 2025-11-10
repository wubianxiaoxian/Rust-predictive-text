use anyhow::Result;
use dashmap::DashMap;
use std::collections::HashMap;
use std::sync::Arc;

use super::{Document, SearchResult};

/// BM25 search engine for keyword-based retrieval
pub struct BM25Engine {
    /// Document ID -> document
    documents: Arc<DashMap<String, Document>>,
    /// Inverted index: term -> list of (doc_id, term_frequency)
    inverted_index: Arc<DashMap<String, Vec<(String, usize)>>>,
    /// Document lengths
    doc_lengths: Arc<DashMap<String, usize>>,
    /// Average document length
    avg_doc_length: f64,
    /// BM25 parameters
    k1: f64,
    b: f64,
}

impl BM25Engine {
    pub fn new() -> Self {
        Self {
            documents: Arc::new(DashMap::new()),
            inverted_index: Arc::new(DashMap::new()),
            doc_lengths: Arc::new(DashMap::new()),
            avg_doc_length: 0.0,
            k1: 1.5,  // BM25 parameter
            b: 0.75,  // BM25 parameter
        }
    }

    /// Index a document
    pub fn index_document(&mut self, doc: &Document) -> Result<()> {
        let tokens = self.tokenize(&doc.content);
        let doc_length = tokens.len();

        // Calculate term frequencies
        let mut term_freq: HashMap<String, usize> = HashMap::new();
        for token in tokens {
            *term_freq.entry(token).or_insert(0) += 1;
        }

        // Update inverted index
        for (term, freq) in term_freq {
            self.inverted_index
                .entry(term)
                .or_insert_with(Vec::new)
                .push((doc.id.clone(), freq));
        }

        // Store document and length
        self.documents.insert(doc.id.clone(), doc.clone());
        self.doc_lengths.insert(doc.id.clone(), doc_length);

        // Update average document length
        self.update_avg_length();

        Ok(())
    }

    /// Search using BM25 algorithm
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchResult>> {
        let query_terms = self.tokenize(query);
        let total_docs = self.documents.len() as f64;

        let mut scores: HashMap<String, f64> = HashMap::new();

        for term in query_terms {
            if let Some(postings) = self.inverted_index.get(&term) {
                let doc_freq = postings.len() as f64;
                let idf = ((total_docs - doc_freq + 0.5) / (doc_freq + 0.5) + 1.0).ln();

                for (doc_id, term_freq) in postings.iter() {
                    let doc_length = self.doc_lengths.get(doc_id).map(|v| *v as f64).unwrap_or(0.0);

                    // BM25 score calculation
                    let tf = *term_freq as f64;
                    let norm = 1.0 - self.b + self.b * (doc_length / self.avg_doc_length);
                    let score = idf * (tf * (self.k1 + 1.0)) / (tf + self.k1 * norm);

                    *scores.entry(doc_id.clone()).or_insert(0.0) += score;
                }
            }
        }

        // Convert scores to search results
        let mut results: Vec<SearchResult> = scores
            .into_iter()
            .filter_map(|(doc_id, score)| {
                self.documents.get(&doc_id).map(|doc| SearchResult {
                    document: doc.clone(),
                    score,
                    source: "bm25".to_string(),
                })
            })
            .collect();

        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        results.truncate(limit);

        Ok(results)
    }

    /// Update average document length
    fn update_avg_length(&mut self) {
        if self.doc_lengths.is_empty() {
            self.avg_doc_length = 0.0;
            return;
        }

        let total: usize = self.doc_lengths.iter().map(|entry| *entry.value()).sum();
        self.avg_doc_length = total as f64 / self.doc_lengths.len() as f64;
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

impl Default for BM25Engine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bm25_engine() {
        let mut engine = BM25Engine::new();

        let doc1 = Document::new(
            "1".to_string(),
            "the quick brown fox jumps over the lazy dog".to_string(),
        );
        let doc2 = Document::new(
            "2".to_string(),
            "the lazy dog sleeps in the sun".to_string(),
        );

        engine.index_document(&doc1).unwrap();
        engine.index_document(&doc2).unwrap();

        let results = engine.search("lazy dog", 5).unwrap();
        assert!(!results.is_empty());
    }

    #[test]
    fn test_bm25_ranking() {
        let mut engine = BM25Engine::new();

        let doc1 = Document::new("1".to_string(), "apple apple apple".to_string());
        let doc2 = Document::new("2".to_string(), "apple banana".to_string());
        let doc3 = Document::new("3".to_string(), "banana orange".to_string());

        engine.index_document(&doc1).unwrap();
        engine.index_document(&doc2).unwrap();
        engine.index_document(&doc3).unwrap();

        let results = engine.search("apple", 3).unwrap();
        assert_eq!(results.len(), 2);
        // doc1 should rank higher due to higher term frequency
        assert_eq!(results[0].document.id, "1");
    }
}
