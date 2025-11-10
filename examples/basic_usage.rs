use anyhow::Result;
use predictive_system::*;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🔤 Basic Usage Example\n");

    // 1. Initialize the system
    println!("Initializing predictive system...");
    let system = init()?;
    let context = Context::new("general".to_string());

    // 2. Learn from training data
    println!("\nTraining with sample data...");
    let training_samples = vec![
        "hello world",
        "hello there",
        "hello friend",
        "how are you",
        "how are you doing",
        "the quick brown fox",
        "the lazy dog",
    ];

    for sample in &training_samples {
        system.learn(sample, None, &context).await?;
        println!("  Learned: {}", sample);
    }

    // 3. Get predictions
    println!("\n--- Predictions ---\n");

    let test_inputs = vec!["hel", "how", "the"];

    for input in test_inputs {
        println!("Input: '{}'", input);
        let predictions = system.predict(input, &context).await?;

        if predictions.is_empty() {
            println!("  No predictions available yet\n");
        } else {
            for (i, pred) in predictions.iter().enumerate() {
                println!(
                    "  {}. {} (confidence: {:.2}, source: {})",
                    i + 1,
                    pred.text,
                    pred.confidence,
                    pred.source
                );
            }
            println!();
        }
    }

    // 4. Show statistics
    let stats = system.get_stats().await?;
    println!("--- Statistics ---");
    println!("Total words learned: {}", stats.total_words);
    println!("N-grams: {}", stats.ngram_count);
    println!("Learning events: {}", stats.learning_events);

    Ok(())
}
