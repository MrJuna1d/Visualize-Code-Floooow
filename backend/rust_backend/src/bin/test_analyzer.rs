use code_dataflow_visualizer::file_reader::FileReader;
use code_dataflow_visualizer::static_analysis::StaticAnalyzer;
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Get file path from command line or use default
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "test_example.js".to_string());

    println!("Analyzing file: {}\n", file_path);

    // Read the file
    let source_code = FileReader::read_file(&file_path)?;
    println!("Source code:\n{}\n", "=".repeat(80));
    println!("{}", source_code);
    println!("{}\n", "=".repeat(80));

    // Create analyzer and analyze
    let mut analyzer = StaticAnalyzer::new()?;
    let result = analyzer.analyze_file(&file_path, &source_code)?;
    
    // Enrich AST with runtime data
    println!("🚀 Enriching AST with runtime data using rquickjs...\n");
    let (enriched_result, timeline) = analyzer.enrich_ast_with_runtime_data(&result, &source_code)?;

    // Print results
    println!("📊 Analysis Results\n");
    println!("File: {}\n", result.file_path);

    // Print AST nodes (first 20 for brevity)
    println!("🌳 AST Nodes (showing first 20):");
    println!("{}", "-".repeat(80));
    for (i, node) in result.ast_nodes.iter().take(20).enumerate() {
        println!(
            "{}. {} [{}:{}] - {}",
            i + 1,
            node.node_type,
            node.location.line,
            node.location.column,
            node.id
        );
    }
    if result.ast_nodes.len() > 20 {
        println!("... and {} more nodes", result.ast_nodes.len() - 20);
    }
    println!();

    // Print functions
    println!("🔧 Functions Found: {}", result.function_definitions.len());
    println!("{}", "-".repeat(80));
    for func in &result.function_definitions {
        println!(
            "  • {} at {}:{}",
            func.name, func.location.line, func.location.column
        );
        if !func.parameters.is_empty() {
            println!("    Parameters: {:?}", func.parameters);
        }
    }
    println!();

    // Print variables
    println!("📝 Variables Found: {}", result.variable_declarations.len());
    println!("{}", "-".repeat(80));
    for var in &result.variable_declarations {
        println!(
            "  • {} at {}:{} (scope: {})",
            var.name, var.location.line, var.location.column, var.scope
        );
    }
    println!();

    // Print execution timeline
    println!("📈 Execution Timeline:");
    println!("{}", "-".repeat(80));
    println!("Total Duration: {}ms", timeline.total_duration_ms);
    println!("Events: {}", timeline.events.len());
    for (i, event) in timeline.events.iter().enumerate() {
        print!("  {}. [{}ms] {} at {}:{}", 
               i + 1, event.timestamp, event.event_type, 
               event.location.line, event.location.column);
        if let Some(ref func_name) = event.function_name {
            print!(" - Function: {}", func_name);
            if let Some(ref args) = event.arguments {
                print!(" with args: {:?}", args);
            }
            if let Some(ref ret) = event.return_value {
                print!(" returned: {:?}", ret);
            }
        }
        if let Some(ref var_name) = event.variable_name {
            print!(" - Variable: {} = {:?}", var_name, event.variable_value);
        }
        if let Some(condition) = event.condition {
            print!(" - Condition: {}", condition);
        }
        println!();
    }
    println!();
    
    // Print JSON output (enriched AST)
    println!("📄 Enriched AST (JSON Output):");
    println!("{}", "-".repeat(80));
    println!("{}", serde_json::to_string_pretty(&enriched_result)?);
    println!();
    
    // Print Timeline JSON
    println!("📊 Execution Timeline (JSON Output):");
    println!("{}", "-".repeat(80));
    println!("{}", serde_json::to_string_pretty(&timeline)?);

    Ok(())
}

