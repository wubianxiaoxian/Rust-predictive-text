# Quick Start Guide

Get the predictive system running in 5 minutes!

## Prerequisites

### Install Rust

If you don't have Rust installed:

```bash
# macOS/Linux
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Follow the prompts, then:
source $HOME/.cargo/env
```

Verify installation:
```bash
rustc --version
cargo --version
```

## Build & Run

### 1. Clone and Build

```bash
cd rust-predictive-system
cargo build --release
```

This will:
- Download dependencies
- Compile the project
- Create optimized binary in `target/release/`

**Build time:** ~2-5 minutes (first time)

### 2. Run the Demo

```bash
# Full feature demonstration
cargo run --release -- demo
```

**Output:** Shows all system capabilities

### 3. Interactive Mode

```bash
cargo run --release -- interactive
```

Try typing:
- "hello world"
- "hello there"
- "hel" → See predictions!

Type `quit` to exit.

### 4. RAG System Demo

```bash
cargo run --release -- rag
```

See semantic search, BM25, and hybrid search in action.

### 5. Benchmarks

```bash
cargo run --release -- benchmark
```

See performance metrics.

## Run Examples

```bash
# Basic usage
cargo run --release --example basic_usage

# Context-aware predictions
cargo run --release --example context_aware

# RAG system
cargo run --release --example rag_demo
```

## Run Tests

```bash
# All tests
cargo test

# With output
cargo test -- --nocapture

# Specific test
cargo test test_frequency_prediction
```

## Run Benchmarks

```bash
cargo bench
```

Results saved to `target/criterion/`

## Project Structure

```
src/
├── lib.rs              # Library entry point
├── main.rs             # CLI demo app
├── core.rs             # Core prediction system
├── engines/            # Prediction engines
│   ├── frequency.rs
│   ├── ngram.rs
│   └── context.rs
├── context.rs          # Context management
├── learning.rs         # Learning system
├── llm/                # LLM integration
│   ├── config.rs
│   └── providers.rs
├── rag/                # RAG system
│   ├── embeddings.rs
│   ├── bm25.rs
│   └── hybrid.rs
└── utils.rs            # Utilities
```

## Common Commands

```bash
# Check code without building
cargo check

# Format code
cargo fmt

# Lint
cargo clippy

# Generate documentation
cargo doc --open

# Clean build artifacts
cargo clean
```

## Troubleshooting

### "cargo: command not found"
- Restart terminal after installing Rust
- Run: `source $HOME/.cargo/env`

### Build errors
- Update Rust: `rustup update`
- Clean and rebuild: `cargo clean && cargo build`

### Slow build
- First build is slow (downloads dependencies)
- Subsequent builds are much faster
- Use `cargo check` for faster feedback during development

## What's Next?

1. Read [README.md](README.md) for full documentation
2. Check [ARCHITECTURE.md](ARCHITECTURE.md) for system design
3. See [docs/SWIFT_INTEGRATION.md](docs/SWIFT_INTEGRATION.md) for macOS integration
4. Review [docs/DEMO_GUIDE.md](docs/DEMO_GUIDE.md) for demo tips

## Quick API Example

```rust
use predictive_system::*;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let system = init()?;
    let context = Context::default();

    // Learn
    system.learn("hello world", None, &context).await?;

    // Predict
    let predictions = system.predict("hel", &context).await?;

    for pred in predictions {
        println!("{} ({:.2})", pred.text, pred.confidence);
    }

    Ok(())
}
```

## Performance Tips

1. **Always use `--release`** for accurate performance
2. **Profile with**: `cargo bench`
3. **Check flamegraphs**: Install cargo-flamegraph
4. **Memory profiling**: Use Instruments on macOS

## Help & Support

- 📚 [Full Documentation](README.md)
- 🏗️ [Architecture Guide](ARCHITECTURE.md)
- 🍎 [macOS Integration](docs/SWIFT_INTEGRATION.md)
- 🎬 [Demo Guide](docs/DEMO_GUIDE.md)

## Ready to Present?

```bash
# Run the full demo
cargo run --release -- demo

# Show performance
cargo run --release -- benchmark

# Interactive demonstration
cargo run --release -- interactive
```

That's it! You're ready to go. 🚀
