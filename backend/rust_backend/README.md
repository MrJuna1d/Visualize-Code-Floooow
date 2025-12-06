# Code Dataflow Visualizer - Backend

Rust backend for the Code Dataflow Visualizer that merges static analysis (AST) and runtime tracing into a unified execution graph.

## Architecture

The backend is organized into the following modules:

- **`static_analysis`**: Uses Tree-sitter to parse source code and extract AST nodes, function definitions, and variable declarations
- **`runtime_tracing`**: Uses Node.js V8 Inspector to trace program execution at runtime
- **`merger`**: Combines static analysis results with runtime trace events into a unified execution graph
- **`models`**: Data structures for execution graphs, nodes, edges, and communication messages
- **`file_reader`**: Utilities for reading source files
- **`server`**: WebSocket server for communication with the frontend editor

## Setup

1. Install Rust (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Build the project:
   ```bash
   cargo build
   ```

3. Run the server:
   ```bash
   cargo run
   ```

The WebSocket server will start on `ws://127.0.0.1:8080/ws`

## Dependencies

- **tokio**: Async runtime
- **axum**: Web framework with WebSocket support
- **tree-sitter**: Static analysis parser
- **serde**: Serialization for JSON communication
- **anyhow/thiserror**: Error handling

## Tree-sitter Language Bindings

The static analysis module requires tree-sitter language bindings for JavaScript/TypeScript. These need to be added to `Cargo.toml` based on available bindings. Common options:

- For JavaScript: `tree-sitter-js` or similar
- For TypeScript: `tree-sitter-typescript` or similar

Update the `detect_language()` function in `static_analysis/mod.rs` once bindings are configured.

## Project Rules

- Static analysis uses Tree-sitter (no code modification)
- Runtime tracing uses Node.js V8 Inspector (for JS/TS MVP)
- Backend handles merging and processing only; frontend handles visualization
- Runtime tracing does NOT modify user code
- Each subsystem is isolated

## Development Status

This is a scaffolded structure. Key areas that need implementation:

1. **Static Analysis**: Complete Tree-sitter integration with language bindings
2. **Runtime Tracing**: Full V8 Inspector protocol client implementation
3. **Merger**: Enhanced node matching and data flow tracking
4. **Server**: Complete WebSocket message handling and event streaming

