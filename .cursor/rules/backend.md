# Backend Rule (Rust)

Backend responsibilities:
1. Parse static graph (from Tree-sitter output)
2. Parse runtime trace log
3. Merge static and dynamic graphs into a single execution graph
4. Provide graph + timeline data to frontend
5. Handle file reading and project-level orchestration

Backend must not:
- Perform visualization
- Parse UI logic
- Run the user code itself

Data contract:
{
  "staticGraph": {...},
  "runtimeTrace": [...],
  "executionGraph": [...],
  "timeline": [...]
}
