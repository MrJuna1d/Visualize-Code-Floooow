# Testing Tree-sitter Implementation

## Quick Test

You can test the Tree-sitter implementation in two ways:

### 1. Using the Test Binary (Recommended)

Run the test analyzer binary with a JavaScript/TypeScript file:

```bash
# Test with the default example file
cargo run --bin test_analyzer

# Test with your own file
cargo run --bin test_analyzer path/to/your/file.js

# Test with a TypeScript file
cargo run --bin test_analyzer path/to/your/file.ts
```

**Example Output:**
- Shows the source code
- Lists all AST nodes (first 20, then count)
- Lists all functions found with their locations
- Lists all variables found with their locations
- Full JSON output of the analysis result

### 2. Running Unit Tests

Run the automated tests:

```bash
cargo test --lib static_analysis
```

This will test:
- Simple function parsing
- Arrow function parsing
- Variable declaration parsing
- AST node extraction
- TypeScript file parsing

## What Gets Extracted

The analyzer extracts-:

1. **AST Nodes**: Complete syntax tree with:
   - Node types (function, identifier, expression, etc.)
   - Locations (line, column, end positions)
   - Parent-child relationships

2. **Functions**: 
   - Function declarations (`function name() {}`)
   - Arrow functions (`const fn = () => {}`)
   - Function expressions (`const fn = function() {}`)
   - Function names and locations
   - Parameters (currently simplified)

3. **Variables**:
   - `let`, `const`, `var` declarations
   - Variable names and locations
   - Scope information (currently placeholder)

## Example Test File

A sample test file is provided: `test_example.js`

It contains:
- Function declarations
- Arrow functions
- Function expressions
- Variable declarations
- Control flow (if/else, for loops)

## Output Format

The output is a `StaticAnalysisResult` JSON structure containing:
- `file_path`: Path to the analyzed file
- `ast_nodes`: Array of all AST nodes
- `function_definitions`: Array of function definitions
- `variable_declarations`: Array of variable declarations

Each node includes:
- `id`: Unique identifier
- `node_type`: Type of AST node
- `location`: File path, line, column, end positions
- `children`: Array of child node IDs (for AST nodes)
- `name`: Function/variable name
- `parameters`: Function parameters (for functions)
- `scope`: Variable scope (for variables)

## Testing Your Own Code

1. Create a JavaScript or TypeScript file
2. Run: `cargo run --bin test_analyzer your_file.js`
3. Review the output to see:
   - How your code is parsed
   - What functions are detected
   - What variables are found
   - The complete AST structure

## Troubleshooting

If you get errors:
- Make sure the file exists and is readable
- Check that the file extension is `.js`, `.ts`, `.jsx`, or `.tsx`
- Ensure the file contains valid JavaScript/TypeScript syntax
- Check that tree-sitter language bindings are properly installed

