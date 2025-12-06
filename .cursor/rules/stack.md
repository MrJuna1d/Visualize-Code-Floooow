# Tech Stack Rules

Static Analysis:
- Tree-sitter ONLY for parsing
- AST extraction done in Rust

Runtime Tracing (MVP):
- Node.js V8 Inspector Protocol
- No eBPF, no instrumentation frameworks, no Babel transforms

Backend:
- Rust (tokio + axum recommended)
- Responsible for graph merging and trace processing
- Communicates via WebSocket or RPC to frontend

Frontend / Editor Integration:
- Runs inside VS Code or Cursor panel
- Uses web tech: Typescript, React, and a graph library (D3.js or Cytoscape)
- Not a standalone website

Planned future language support must follow the same model:
AST → trace → merge → visualize.
