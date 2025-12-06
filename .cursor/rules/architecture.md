# Architecture Rule: Code Dataflow Visualizer

This project analyzes how user code flows during execution by combining:
1. Static Code Analysis (AST)
2. Runtime Tracing
3. Backend merging logic
4. Frontend visualization

The pipeline is:

Local Code Folder → Tree-sitter (AST Parsing) → Static Graph
                     ↓
      Runtime Tracing (Node/V8 Inspector)
                     ↓
      Rust Backend merges static + dynamic data
                     ↓
      Editor-integrated UI visualizes execution flow

Static = possible paths
Runtime = actual executed paths
Visualization = animated replay

All code MUST follow this pipeline. Do not mix responsibilities across layers.
