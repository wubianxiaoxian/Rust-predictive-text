use anyhow::Result;
use predictive_system::*;

fn main() -> Result<()> {
    println!("📚 RAG System Demonstration\n");

    let mut rag = RAGSystem::new()?;

    // Create a knowledge base
    println!("Building knowledge base...\n");

    let documents = vec![
        Document::new(
            "rust-1".to_string(),
            "Rust is a systems programming language that emphasizes safety, speed, and concurrency. It achieves memory safety without garbage collection.".to_string(),
        ).with_metadata("category".to_string(), "programming".to_string()),

        Document::new(
            "rust-2".to_string(),
            "Rust's ownership system is a unique feature that ensures memory safety at compile time. The borrow checker validates references.".to_string(),
        ).with_metadata("category".to_string(), "programming".to_string()),

        Document::new(
            "ml-1".to_string(),
            "Machine learning is a subset of artificial intelligence that enables systems to learn and improve from experience without being explicitly programmed.".to_string(),
        ).with_metadata("category".to_string(), "ai".to_string()),

        Document::new(
            "ml-2".to_string(),
            "Deep learning uses artificial neural networks with multiple layers to progressively extract higher-level features from raw input.".to_string(),
        ).with_metadata("category".to_string(), "ai".to_string()),

        Document::new(
            "nlp-1".to_string(),
            "Natural language processing enables computers to understand, interpret, and generate human language in a valuable way.".to_string(),
        ).with_metadata("category".to_string(), "ai".to_string()),

        Document::new(
            "macos-1".to_string(),
            "macOS provides powerful APIs for building native applications, including Accessibility APIs for system-wide integration.".to_string(),
        ).with_metadata("category".to_string(), "platform".to_string()),
    ];

    for doc in documents {
        println!("  Indexed: {} ({})", doc.id, doc.metadata.get("category").unwrap_or(&"unknown".to_string()));
        rag.index_document(doc)?;
    }

    println!("\nTotal documents indexed: {}\n", rag.document_count());

    // Demonstrate different search methods
    let queries = vec![
        ("rust programming", "Programming language query"),
        ("memory safety", "Specific concept query"),
        ("artificial intelligence", "Broad topic query"),
        ("neural networks", "Technical term query"),
    ];

    for (query, description) in queries {
        println!("═══════════════════════════════════════");
        println!("Query: '{}' ({})", query, description);
        println!("═══════════════════════════════════════\n");

        // Semantic search
        println!("🔍 Semantic Search (Embeddings):");
        let semantic_results = rag.search_semantic(query, 3)?;
        for (i, result) in semantic_results.iter().enumerate() {
            println!("  {}. [score: {:.3}]", i + 1, result.score);
            println!("     ID: {}", result.document.id);
            println!("     Text: {}", truncate(&result.document.content, 80));
            println!();
        }

        // Keyword search
        println!("📝 Keyword Search (BM25):");
        let keyword_results = rag.search_keyword(query, 3)?;
        for (i, result) in keyword_results.iter().enumerate() {
            println!("  {}. [score: {:.3}]", i + 1, result.score);
            println!("     ID: {}", result.document.id);
            println!("     Text: {}", truncate(&result.document.content, 80));
            println!();
        }

        // Hybrid search
        println!("⚡ Hybrid Search (Combined):");
        let hybrid_results = rag.search_hybrid(query, 3)?;
        for (i, result) in hybrid_results.iter().enumerate() {
            println!("  {}. [score: {:.3}]", i + 1, result.score);
            println!("     ID: {}", result.document.id);
            println!("     Text: {}", truncate(&result.document.content, 80));
            println!();
        }

        println!();
    }

    println!("═══════════════════════════════════════");
    println!("✨ RAG System Features:");
    println!("═══════════════════════════════════════");
    println!("  ✓ Semantic Search: Understands meaning and context");
    println!("  ✓ Keyword Search: Precise term matching with BM25");
    println!("  ✓ Hybrid Search: Best of both approaches");
    println!("  ✓ Fast Indexing: O(n) document indexing");
    println!("  ✓ Scalable: Handles thousands of documents");
    println!("  ✓ Metadata Support: Rich document annotations");

    Ok(())
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}
