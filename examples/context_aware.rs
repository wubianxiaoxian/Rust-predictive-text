use anyhow::Result;
use predictive_system::*;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🎯 Context-Aware Prediction Example\n");

    let system = init()?;

    // Scenario 1: Coding context
    println!("--- Scenario 1: Coding Context ---\n");

    let mut code_context = Context::new("code".to_string())
        .with_application("VSCode".to_string())
        .with_user("developer1".to_string());

    code_context.add_metadata("language".to_string(), "rust".to_string());

    let code_samples = vec![
        "function main implementation",
        "function test result",
        "struct data definition",
        "impl trait for struct",
    ];

    println!("Learning code patterns...");
    for sample in &code_samples {
        system.learn(sample, None, &code_context).await?;
    }

    println!("\nPredictions for 'func':");
    let predictions = system.predict("func", &code_context).await?;
    for pred in predictions.iter().take(3) {
        println!("  • {} (confidence: {:.2})", pred.text, pred.confidence);
    }

    // Scenario 2: Email context
    println!("\n--- Scenario 2: Email Context ---\n");

    let mut email_context = Context::new("email".to_string())
        .with_application("Mail".to_string())
        .with_user("user1".to_string());

    let email_samples = vec![
        "regards john",
        "regards mary",
        "sincerely yours",
        "best regards",
        "thank you very much",
        "thank you for your time",
    ];

    println!("Learning email patterns...");
    for sample in &email_samples {
        system.learn(sample, None, &email_context).await?;
    }

    println!("\nPredictions for 'thank':");
    let predictions = system.predict("thank", &email_context).await?;
    for pred in predictions.iter().take(3) {
        println!("  • {} (confidence: {:.2})", pred.text, pred.confidence);
    }

    // Scenario 3: Chat context
    println!("\n--- Scenario 3: Chat Context ---\n");

    let mut chat_context = Context::new("chat".to_string())
        .with_application("Slack".to_string())
        .with_user("user2".to_string());

    let chat_samples = vec![
        "lol that's funny",
        "lol amazing",
        "brb need coffee",
        "brb in a meeting",
    ];

    println!("Learning chat patterns...");
    for sample in &chat_samples {
        system.learn(sample, None, &chat_context).await?;
    }

    println!("\nPredictions for 'lol':");
    let predictions = system.predict("lol", &chat_context).await?;
    for pred in predictions.iter().take(3) {
        println!("  • {} (confidence: {:.2})", pred.text, pred.confidence);
    }

    println!("\n--- Summary ---");
    println!("Context-aware prediction adapts to:");
    println!("  ✓ Application type");
    println!("  ✓ User behavior");
    println!("  ✓ Usage patterns");
    println!("  ✓ Domain-specific vocabulary");

    Ok(())
}
