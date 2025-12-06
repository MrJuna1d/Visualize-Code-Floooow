# Static Analysis Rule

Static analysis uses Tree-sitter to parse source files into ASTs.

Output must include:
- Function declarations
- Parameters
- Imports/exports
- Function call expressions
- Module relationships

Static graph shape:
{
  "functions": [...],
  "edges": [...]
}

Static analysis never executes code and never guesses runtime behavior.
