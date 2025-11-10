# System Architecture

## Overview

This predictive system is designed with modularity, performance, and extensibility in mind. The architecture follows Rust best practices and is optimized for real-time text prediction.

## Core Components

### 1. Prediction System (`core.rs`)

The central orchestrator that coordinates multiple prediction engines.

```
┌─────────────────────────────────────┐
│    PredictiveSystem                 │
│                                     │
│  ┌─────────────┐  ┌─────────────┐  │
│  │ Config      │  │ Engines     │  │
│  └─────────────┘  └─────────────┘  │
│                                     │
│  ┌───────────────────────────────┐ │
│  │  Prediction Pipeline:         │ │
│  │  1. Query all engines         │ │
│  │  2. Merge results             │ │
│  │  3. Rank by confidence        │ │
│  │  4. Filter & limit            │ │
│  └───────────────────────────────┘ │
└─────────────────────────────────────┘
```

**Key Features:**
- Async/await for concurrent engine queries
- Intelligent prediction merging
- Configurable thresholds
- Learning integration

### 2. Prediction Engines (`engines/`)

#### Frequency Engine
- **Purpose**: Learn word frequencies and predict based on occurrence
- **Data Structure**: `DashMap<String, usize>` for concurrent access
- **Algorithm**: Logarithmic confidence scoring
- **Time Complexity**: O(n) for prediction where n = vocabulary size
- **Space Complexity**: O(v) where v = unique words

#### N-gram Engine
- **Purpose**: Sequence-based prediction using word patterns
- **Data Structure**: `DashMap<String, DashMap<String, usize>>`
- **Algorithm**: Statistical n-gram modeling
- **Configurable**: 2-gram (bigram) to 5-gram
- **Time Complexity**: O(1) for lookup, O(n) for learning
- **Space Complexity**: O(v^n) worst case

#### Context Engine
- **Purpose**: Application and user-aware predictions
- **Features**:
  - Application-specific patterns
  - User behavior tracking
  - Recency boosting
- **Data Structure**: Nested DashMaps for multi-level indexing
- **Time Complexity**: O(1) for context lookup

### 3. Learning System (`learning.rs`)

Tracks user selections and builds preferences over time.

```
User Selection → SelectionEvent → Frequency Analysis → Preference Update
```

**Components:**
- Selection history storage
- Frequency analysis
- Preference extraction
- Confidence calculation

### 4. RAG System (`rag/`)

#### Architecture

```
┌────────────────────────────────────────┐
│         RAG System                     │
├────────────────────────────────────────┤
│                                        │
│  Document Indexing                     │
│  ─────────────────                     │
│  Document → Tokenize → Index           │
│                                        │
│  ┌──────────────┐  ┌──────────────┐   │
│  │  Embedding   │  │    BM25      │   │
│  │   Engine     │  │   Engine     │   │
│  │              │  │              │   │
│  │ • TF-IDF     │  │ • Inverted   │   │
│  │ • Cosine     │  │   Index      │   │
│  │   Similarity │  │ • IDF        │   │
│  └──────────────┘  └──────────────┘   │
│         │                  │           │
│         └────────┬─────────┘           │
│                  ▼                     │
│         ┌──────────────┐               │
│         │   Hybrid     │               │
│         │   Search     │               │
│         │              │               │
│         │ • Normalize  │               │
│         │ • Merge      │               │
│         │ • Rank       │               │
│         └──────────────┘               │
└────────────────────────────────────────┘
```

#### Embedding Engine
- **Algorithm**: TF-IDF based vectors
- **Similarity**: Cosine similarity
- **Vector Size**: Adaptive (up to 1000 dimensions)
- **Normalization**: L2 norm

#### BM25 Engine
- **Parameters**:
  - k1 = 1.5 (term frequency saturation)
  - b = 0.75 (length normalization)
- **Data Structure**: Inverted index
- **Ranking**: Probabilistic relevance framework

#### Hybrid Search
- **Strategy**: Weighted combination
- **Normalization**: Min-max scaling
- **Default Weights**: 0.5 embedding, 0.5 BM25
- **Configurable**: Weights adjustable per use case

### 5. LLM Integration (`llm/`)

```
┌─────────────────────────────────────┐
│     LLM Integration Layer           │
├─────────────────────────────────────┤
│                                     │
│  ┌───────────────────────────────┐ │
│  │  LLMService Trait             │ │
│  │  • complete()                 │ │
│  │  • predict_next()             │ │
│  └───────────────────────────────┘ │
│              │                      │
│     ┌────────┴────────┐             │
│     ▼                 ▼             │
│  ┌─────────┐    ┌──────────┐       │
│  │ OpenAI  │    │OpenRouter│       │
│  │Provider │    │ Provider │       │
│  └─────────┘    └──────────┘       │
│                                     │
│  Features:                          │
│  • Async HTTP client (reqwest)     │
│  • Timeout handling                │
│  • Error recovery                  │
│  • Rate limiting (future)          │
└─────────────────────────────────────┘
```

## Data Flow

### Prediction Flow

```
User Input
   │
   ▼
┌─────────────────┐
│ Input Processing│
└────────┬────────┘
         │
    ┌────┴────┬─────────┬──────────┐
    ▼         ▼         ▼          ▼
┌──────┐ ┌────────┐ ┌─────────┐ ┌────────┐
│Freq  │ │N-gram  │ │Context  │ │LLM     │
│Engine│ │Engine  │ │Engine   │ │Provider│
└──┬───┘ └───┬────┘ └────┬────┘ └───┬────┘
   │         │           │          │
   └─────────┴───────────┴──────────┘
                 │
                 ▼
        ┌────────────────┐
        │ Merge & Rank   │
        └────────┬───────┘
                 │
                 ▼
        ┌────────────────┐
        │Filter & Limit  │
        └────────┬───────┘
                 │
                 ▼
           Predictions
```

### Learning Flow

```
User Input + Selection
         │
         ▼
    ┌─────────────┐
    │Learning     │
    │System       │
    └──────┬──────┘
           │
    ┌──────┴───────────────┐
    │                      │
    ▼                      ▼
┌──────────┐      ┌────────────────┐
│Update    │      │Track Selection │
│Engines   │      │History         │
└──────────┘      └────────────────┘
```

## Concurrency Model

### Thread Safety

All shared state uses concurrent data structures:
- `Arc<RwLock<T>>` for engines (rare writes, frequent reads)
- `DashMap<K, V>` for hot paths (lock-free)
- `Atomic` types for counters

### Async Runtime

- **Runtime**: Tokio
- **Pattern**: Async/await throughout
- **Benefits**:
  - Non-blocking I/O for LLM calls
  - Concurrent engine queries
  - Efficient resource usage

## Performance Optimizations

### 1. Lock-Free Data Structures
```rust
Arc<DashMap<String, T>>  // No explicit locking needed
```

### 2. LRU Caching
```rust
LruCache<String, Predictions>  // Hot path optimization
```

### 3. Batch Operations
- Bulk learning
- Parallel engine queries
- Batch document indexing

### 4. Memory Efficiency
- String interning candidates
- Compact data structures
- Lazy evaluation where possible

### 5. Zero-Copy Operations
- Reference passing
- Slice usage
- Avoiding unnecessary clones

## Scalability

### Horizontal Scaling
- Stateless design allows multiple instances
- Shared storage for persistence (future)
- Load balancing ready

### Vertical Scaling
- Multi-core utilization via async runtime
- Memory-efficient data structures
- Configurable cache sizes

## Error Handling

```
┌─────────────────────────────────┐
│  Error Handling Strategy        │
├─────────────────────────────────┤
│                                 │
│  Application Errors             │
│  └─→ anyhow::Error             │
│      • Context propagation      │
│      • Rich error messages      │
│                                 │
│  Library Errors                 │
│  └─→ thiserror::Error          │
│      • Type-safe errors         │
│      • Custom error types       │
│                                 │
│  Recovery                       │
│  • Graceful degradation         │
│  • Fallback predictions         │
│  • Logging & monitoring         │
└─────────────────────────────────┘
```

## Future Architecture Considerations

### 1. Persistence Layer
```
┌──────────────┐
│  Storage     │
│  Abstraction │
├──────────────┤
│ • SQLite     │
│ • RocksDB    │
│ • PostgreSQL │
└──────────────┘
```

### 2. Neural Network Integration
```
┌────────────────────┐
│  Neural Predictor  │
├────────────────────┤
│ • ONNX Runtime     │
│ • Transformer      │
│ • Fine-tuning      │
└────────────────────┘
```

### 3. Distributed Architecture
```
┌─────────┐     ┌─────────┐     ┌─────────┐
│ Client  │────▶│  API    │────▶│ Backend │
│         │     │ Gateway │     │ Cluster │
└─────────┘     └─────────┘     └─────────┘
```

## Testing Strategy

### Unit Tests
- Each engine independently
- Edge cases
- Error conditions

### Integration Tests
- Full prediction pipeline
- Multi-engine coordination
- Learning system integration

### Benchmarks
- Performance regression detection
- Optimization validation
- Scalability testing

## macOS Integration Architecture

```
┌─────────────────────────────────────┐
│         macOS Application           │
│         (Swift)                     │
└──────────────┬──────────────────────┘
               │ Swift FFI
               ▼
┌─────────────────────────────────────┐
│      C-Compatible Interface         │
│      (Rust #[no_mangle])           │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│     Rust Predictive System          │
│     (This Library)                  │
└─────────────────────────────────────┘
```

### FFI Considerations
- C-compatible types only at boundaries
- Opaque pointers for complex types
- Error code returns
- Thread-safe by design
- No panics across FFI boundary

## Summary

This architecture provides:
- **Performance**: Sub-millisecond predictions
- **Scalability**: Handles growing data and users
- **Maintainability**: Modular, testable design
- **Extensibility**: Easy to add new engines/features
- **Reliability**: Robust error handling and testing
- **Integration**: Ready for macOS via Swift FFI
