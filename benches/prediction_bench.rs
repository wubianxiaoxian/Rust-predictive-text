use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use predictive_system::*;

fn prediction_benchmark(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();

    let mut group = c.benchmark_group("prediction");

    // Setup
    let system = init().unwrap();
    let context = Context::default();

    rt.block_on(async {
        // Train the system
        let training_data = vec![
            "hello world",
            "hello there",
            "hello friend",
            "the quick brown fox",
            "machine learning",
            "artificial intelligence",
            "rust programming",
        ];

        for text in training_data {
            system.learn(text, None, &context).await.unwrap();
        }
    });

    // Benchmark predictions
    for input in &["hel", "the", "mach"] {
        group.bench_with_input(BenchmarkId::from_parameter(input), input, |b, input| {
            b.to_async(&rt).iter(|| async {
                let predictions = system.predict(black_box(input), &context).await.unwrap();
                black_box(predictions);
            });
        });
    }

    group.finish();
}

fn learning_benchmark(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();

    c.bench_function("learn", |b| {
        b.to_async(&rt).iter(|| async {
            let system = init().unwrap();
            let context = Context::default();
            system.learn(black_box("hello world"), None, &context).await.unwrap();
        });
    });
}

fn rag_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("rag");

    // Setup
    let mut rag = RAGSystem::new().unwrap();
    for i in 0..100 {
        let doc = Document::new(
            i.to_string(),
            format!("This is document {} about machine learning and AI", i),
        );
        rag.index_document(doc).unwrap();
    }

    group.bench_function("semantic_search", |b| {
        b.iter(|| {
            let results = rag.search_semantic(black_box("machine learning"), 10).unwrap();
            black_box(results);
        });
    });

    group.bench_function("bm25_search", |b| {
        b.iter(|| {
            let results = rag.search_keyword(black_box("machine learning"), 10).unwrap();
            black_box(results);
        });
    });

    group.bench_function("hybrid_search", |b| {
        b.iter(|| {
            let results = rag.search_hybrid(black_box("machine learning"), 10).unwrap();
            black_box(results);
        });
    });

    group.finish();
}

criterion_group!(benches, prediction_benchmark, learning_benchmark, rag_benchmark);
criterion_main!(benches);
