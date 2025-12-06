#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_analysis::StaticAnalyzer;

    #[test]
    fn test_parse_simple_function() {
        let source = r#"
function hello(name) {
    return `Hello, ${name}!`;
}
"#;

        let mut analyzer = StaticAnalyzer::new().unwrap();
        let result = analyzer.analyze_file("test.js", source).unwrap();

        // Should find at least one function
        assert!(!result.function_definitions.is_empty());
        
        // Check if we found the hello function
        let hello_func = result
            .function_definitions
            .iter()
            .find(|f| f.name == "hello");
        assert!(hello_func.is_some(), "Should find 'hello' function");
    }

    #[test]
    fn test_parse_arrow_function() {
        let source = r#"
const add = (a, b) => a + b;
"#;

        let mut analyzer = StaticAnalyzer::new().unwrap();
        let result = analyzer.analyze_file("test.js", source).unwrap();

        // Should find the arrow function
        assert!(!result.function_definitions.is_empty());
    }

    #[test]
    fn test_parse_variables() {
        let source = r#"
let x = 10;
const y = 20;
var z = 30;
"#;

        let mut analyzer = StaticAnalyzer::new().unwrap();
        let result = analyzer.analyze_file("test.js", source).unwrap();

        // Should find variables
        assert!(!result.variable_declarations.is_empty());
    }

    #[test]
    fn test_parse_ast_nodes() {
        let source = r#"
function test() {
    return 42;
}
"#;

        let mut analyzer = StaticAnalyzer::new().unwrap();
        let result = analyzer.analyze_file("test.js", source).unwrap();

        // Should have AST nodes
        assert!(!result.ast_nodes.is_empty());
        
        // Should have a root node
        let has_program = result
            .ast_nodes
            .iter()
            .any(|n| n.node_type == "program" || n.node_type == "source_file");
        assert!(has_program, "Should have a program/source_file node");
    }

    #[test]
    fn test_typescript_file() {
        let source = r#"
function greet(name: string): string {
    return `Hello, ${name}!`;
}
"#;

        let mut analyzer = StaticAnalyzer::new().unwrap();
        let result = analyzer.analyze_file("test.ts", source).unwrap();

        // Should parse TypeScript
        assert!(!result.function_definitions.is_empty());
    }
}

