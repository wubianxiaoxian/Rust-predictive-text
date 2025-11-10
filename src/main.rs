use anyhow::Result;
use clap::{Parser, Subcommand};
use predictive_system::*;
use std::io::{self, Write};

#[derive(Parser)]
#[command(name = "Predictive System Demo")]
#[command(about = "A high-performance predictive text system", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Interactive prediction mode
    Interactive,
    /// Run benchmarks
    Benchmark,
    /// Demo RAG system
    Rag,
    /// Demo all features
    Demo,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Interactive => run_interactive().await?,
        Commands::Benchmark => run_benchmark().await?,
        Commands::Rag => demo_rag().await?,
        Commands::Demo => run_full_demo().await?,
    }

    Ok(())
}

async fn run_interactive() -> Result<()> {
    println!("🚀 Predictive System - Interactive Mode");
    println!("Type text to get predictions. Type 'quit' to exit.\n");

    let system = init()?;
    let mut context = Context::new("interactive".to_string()).with_user("demo_user".to_string());

    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input == "quit" {
            break;
        }

        if input.is_empty() {
            continue;
        }

        // Get predictions
        let predictions = system.predict(input, &context).await?;

        if predictions.is_empty() {
            println!("  No predictions yet. Learning...\n");
        } else {
            println!("  Predictions:");
            for (i, pred) in predictions.iter().enumerate() {
                println!(
                    "    {}. {} (confidence: {:.2}, source: {})",
                    i + 1,
                    pred.text,
                    pred.confidence,
                    pred.source
                );
            }
            println!();
        }

        // Learn from input
        system.learn(input, None, &context).await?;
        context.add_previous_text(input.to_string());
    }

    // Show stats
    let stats = system.get_stats().await?;
    println!("\n📊 Statistics:");
    println!("  Total words learned: {}", stats.total_words);
    println!("  N-grams: {}", stats.ngram_count);
    println!("  Learning events: {}", stats.learning_events);

    Ok(())
}

async fn run_benchmark() -> Result<()> {
    println!("🔬 Running Benchmarks...\n");

    let system = init()?;
    let context = Context::default();

    // Sample data
    let training_data = vec![
        "hello world",
        "hello there",
        "hello friend",
        "the quick brown fox",
        "the lazy dog",
        "machine learning is amazing",
        "artificial intelligence",
        "rust programming language",
        "predictive text system",
    ];

    // Training benchmark
    println!("📝 Training Benchmark:");
    let start = std::time::Instant::now();
    for text in &training_data {
        system.learn(text, None, &context).await?;
    }
    let training_time = start.elapsed();
    println!("  Trained on {} samples in {:?}", training_data.len(), training_time);
    println!("  Average: {:?} per sample\n", training_time / training_data.len() as u32);

    // Prediction benchmark
    println!("🎯 Prediction Benchmark:");
    let test_queries = vec!["hel", "the", "mach", "rus"];
    let mut prediction_times = Vec::new();

    for query in &test_queries {
        let start = std::time::Instant::now();
        let predictions = system.predict(query, &context).await?;
        let elapsed = start.elapsed();
        prediction_times.push(elapsed.as_micros() as f64);

        println!("  Query '{}': {} predictions in {:?}", query, predictions.len(), elapsed);
    }

    let avg_time = prediction_times.iter().sum::<f64>() / prediction_times.len() as f64;
    println!("\n  Average prediction time: {:.2}μs", avg_time);

    // Stats
    let stats = system.get_stats().await?;
    println!("\n📊 Final Statistics:");
    println!("  Words: {}", stats.total_words);
    println!("  N-grams: {}", stats.ngram_count);
    println!("  Learning events: {}", stats.learning_events);

    Ok(())
}

async fn demo_rag() -> Result<()> {
    println!("📚 RAG System Demo\n");

    let mut rag = RAGSystem::new()?;

    // Index some documents
    println!("Indexing documents...");
    let docs = vec![
        Document::new(
            "1".to_string(),
            "Machine learning is a subset of artificial intelligence that focuses on learning from data.".to_string(),
        ),
        Document::new(
            "2".to_string(),
            "Rust is a systems programming language focused on safety and performance.".to_string(),
        ),
        Document::new(
            "3".to_string(),
            "Natural language processing enables computers to understand human language.".to_string(),
        ),
        Document::new(
            "4".to_string(),
            "Deep learning uses neural networks with multiple layers to learn complex patterns.".to_string(),
        ),
    ];

    for doc in docs {
        rag.index_document(doc)?;
    }

    println!("Indexed {} documents\n", rag.document_count());

    // Test searches
    let queries = vec![
        "machine learning",
        "programming language",
        "neural networks",
    ];

    for query in queries {
        println!("🔍 Query: '{}'", query);

        println!("\n  Semantic Search:");
        let semantic_results = rag.search_semantic(query, 2)?;
        for (i, result) in semantic_results.iter().enumerate() {
            println!("    {}. [score: {:.3}] {}", i + 1, result.score, result.document.content);
        }

        println!("\n  Keyword Search (BM25):");
        let keyword_results = rag.search_keyword(query, 2)?;
        for (i, result) in keyword_results.iter().enumerate() {
            println!("    {}. [score: {:.3}] {}", i + 1, result.score, result.document.content);
        }

        println!("\n  Hybrid Search:");
        let hybrid_results = rag.search_hybrid(query, 2)?;
        for (i, result) in hybrid_results.iter().enumerate() {
            println!("    {}. [score: {:.3}] {}", i + 1, result.score, result.document.content);
        }

        println!("\n---\n");
    }

    Ok(())
}

async fn run_full_demo() -> Result<()> {
    println!("🎪 Full System Demo\n");
    println!("This demonstrates all key features of the predictive system:\n");

    // 1. Core prediction
    println!("1️⃣  Core Prediction Engine");
    println!("   ✓ Frequency-based prediction");
    println!("   ✓ N-gram prediction (trigrams)");
    println!("   ✓ Context-aware prediction");

    let config = PredictionConfig {
        max_predictions: 5,
        min_confidence: 0.1,
        enable_learning: true,
        cache_size: 1000,
        ngram_size: 3,
        context_window: 10,
    };

    let system = init_with_config(config)?;
    let mut context = Context::new("demo".to_string())
        .with_application("Demo App".to_string())
        .with_user("demo_user".to_string());

    println!("\n   Training with sample data...");
    let samples = vec![
        "hello world from rust",
        "hello there friend",
        "rust is amazing for systems programming",
        "machine learning with rust",
        "predictive text completion",
    ];

    for sample in &samples {
        system.learn(sample, None, &context).await?;
    }

    println!("   Making predictions for 'hel':");
    let predictions = system.predict("hel", &context).await?;
    for pred in predictions.iter().take(3) {
        println!("     • {} (confidence: {:.2}, from: {})", pred.text, pred.confidence, pred.source);
    }

    // 2. Learning system
    println!("\n2️⃣  Learning System");
    println!("   ✓ Tracks user selections");
    println!("   ✓ Builds user preferences");
    println!("   ✓ Improves over time");

    let stats = system.get_stats().await?;
    println!("   Learned {} words, {} n-grams", stats.total_words, stats.ngram_count);

    // 3. RAG system
    println!("\n3️⃣  RAG System");
    println!("   ✓ Embedding-based semantic search");
    println!("   ✓ BM25 keyword search");
    println!("   ✓ Hybrid search combining both");

    let mut rag = RAGSystem::new()?;
    rag.index_document(Document::new("1".to_string(), "Rust programming".to_string()))?;
    println!("   Indexed {} documents", rag.document_count());

    // 4. LLM integration
    println!("\n4️⃣  LLM Integration");
    println!("   ✓ OpenAI API support");
    println!("   ✓ OpenRouter API support");
    println!("   ✓ Configurable models and parameters");
    println!("   ✓ Async/await for non-blocking operations");

    // 5. Performance
    println!("\n5️⃣  Performance Features");
    println!("   ✓ Concurrent prediction engines");
    println!("   ✓ LRU caching");
    println!("   ✓ Lock-free data structures (DashMap)");
    println!("   ✓ Optimized for low latency");

    // Summary
    println!("\n✨ Summary");
    println!("   This system demonstrates:");
    println!("   • Production-ready Rust code");
    println!("   • Multiple prediction algorithms");
    println!("   • Machine learning capabilities");
    println!("   • RAG system with hybrid search");
    println!("   • LLM API integration");
    println!("   • High performance architecture");
    println!("\n   Ready for macOS integration via Swift FFI!");

    Ok(())
}
