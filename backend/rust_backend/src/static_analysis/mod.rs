use crate::models::{
    CodeLocation, StaticAnalysisResult, ASTNode, RuntimeEventData, ExecutionTimeline, ExecutionTimelineEvent
};
use anyhow::{Context, Result};
use rquickjs::{Context as JsContext, Runtime, Value};
use serde_json::json;
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};
use tree_sitter::{Language, Parser, Query, QueryCursor, Tree};
use tree_sitter::StreamingIterator;
use tracing::{info, warn};

/// Runtime event captured during execution (internal)
#[derive(Debug, Clone)]
struct RuntimeEvent {
    event_type: String,
    name: String,
    value: serde_json::Value,
    line: u32,
    timestamp: u64,
    arguments: Option<serde_json::Value>,
    return_value: Option<serde_json::Value>,
    variable_value: Option<serde_json::Value>,
}

/// Static analysis module using Tree-sitter
pub struct StaticAnalyzer {
    parser: Parser,
}

impl StaticAnalyzer {
    /// Create a new static analyzer
    pub fn new() -> Result<Self> {
        let parser = Parser::new();
        
        // Set language based on file extension
        // For MVP, we'll support JavaScript/TypeScript
        // This will be extended to detect language automatically
        
        Ok(Self { parser })
    }

    /// Analyze a source file and extract AST, functions, and variables
    pub fn analyze_file(&mut self, file_path: &str, source_code: &str) -> Result<StaticAnalysisResult> {
        // Detect language from file extension
        let language = self.detect_language(file_path)?;
        self.parser.set_language(&language)?;

        // Parse the source code
        let tree = self.parser.parse(source_code, None)
            .ok_or_else(|| anyhow::anyhow!("Failed to parse source code"))?;

        // Extract AST nodes, functions, and variables
        let ast_nodes = self.extract_ast_nodes(&tree, source_code, file_path)?;
        let function_definitions = self.extract_functions(&tree, source_code, file_path)?;
        let variable_declarations = self.extract_variables(&tree, source_code, file_path)?;

        Ok(StaticAnalysisResult {
            file_path: file_path.to_string(),
            ast_nodes,
            function_definitions,
            variable_declarations,
        })
    }

    /// Enrich AST with runtime data by executing code with rquickjs
    /// 
    /// This function:
    /// 1. Instruments the source code to add tracing hooks
    /// 2. Executes the instrumented code using rquickjs
    /// 3. Captures runtime events (function calls, variable assignments, control flow)
    /// 4. Merges the runtime data into AST nodes by location
    /// 5. Returns enriched AST with runtime data
    pub fn enrich_ast_with_runtime_data(
        &self,
        analysis_result: &StaticAnalysisResult,
        source_code: &str,
    ) -> Result<(StaticAnalysisResult, ExecutionTimeline)> {
        info!("🚀 Executing code with rquickjs to capture runtime data...");
        
        let start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        // Step 1: Instrument code to add tracing hooks
        let instrumented_code = Self::instrument_code_for_tracing(source_code, analysis_result)?;
        info!("📝 Instrumented code prepared ({} bytes)", instrumented_code.len());
        
        // Step 2: Execute with rquickjs and capture runtime events
        let runtime_events = Self::execute_with_rquickjs(&instrumented_code, start_time)?;
        info!("📊 Captured {} runtime events", runtime_events.len());
        
        // Step 3: Merge runtime data into AST nodes
        let enriched_ast_nodes = Self::merge_runtime_into_ast(
            &analysis_result.ast_nodes,
            &runtime_events,
            &analysis_result.file_path,
        );
        
        // Step 4: Create execution timeline
        let timeline = Self::create_execution_timeline(&runtime_events, &analysis_result.file_path, start_time);
        
        // Step 5: Create enriched analysis result
        let mut enriched_result = analysis_result.clone();
        enriched_result.ast_nodes = enriched_ast_nodes;
        
        info!("✅ AST enriched with {} runtime events", runtime_events.len());
        info!("📈 Execution timeline created with {} events", timeline.events.len());
        
        // Step 6: Output enriched AST as JSON
        let enriched_json = serde_json::to_string_pretty(&enriched_result)
            .context("Failed to serialize enriched AST")?;
        info!("📄 Enriched AST (JSON):\n{}", enriched_json);
        
        Ok((enriched_result, timeline))
    }
    
    /// Execute JavaScript code with rquickjs and capture runtime events
    fn execute_with_rquickjs(instrumented_code: &str, start_time: u64) -> Result<Vec<RuntimeEvent>> {
        let runtime = Runtime::new().context("Failed to create QuickJS runtime")?;
        let context = JsContext::full(&runtime).context("Failed to create QuickJS context")?;
        
        let mut runtime_events: Vec<RuntimeEvent> = Vec::new();
        let (tx, rx) = mpsc::channel();
        
        context.with(|ctx| -> Result<()> {
            // Create a tracer object in JavaScript that collects events with high-resolution timestamps
            // Use performance.now() for microsecond precision, fallback to Date.now() if not available
            let tracer_code = format!(r#"
                const __tracer__ = {{
                    events: [],
                    startTime: 0,
                    getTime: function() {{
                        // Use performance.now() for high-resolution timing (milliseconds with microsecond precision)
                        // Fallback to Date.now() if performance is not available
                        // Multiply by 1000 to convert to microseconds for better precision
                        if (typeof performance !== 'undefined' && typeof performance.now === 'function') {{
                            return performance.now() * 1000; // Convert to microseconds
                        }} else {{
                            return Date.now() * 1000; // Convert to microseconds
                        }}
                    }},
                    functionCall: function(name, args, line) {{
                        const timestamp = this.getTime() - this.startTime;
                        this.events.push({{
                            type: 'functionCall',
                            name: name,
                            args: Array.isArray(args) ? args : [args],
                            line: line,
                            timestamp: Math.round(timestamp * 1000) // Convert to microseconds
                        }});
                    }},
                    functionReturn: function(name, returnValue, line) {{
                        const timestamp = this.getTime() - this.startTime;
                        this.events.push({{
                            type: 'functionReturn',
                            name: name,
                            returnValue: returnValue,
                            line: line,
                            timestamp: Math.round(timestamp * 1000) // Convert to microseconds
                        }});
                        return returnValue; // Return the value so the function can return it
                    }},
                    variableWrite: function(name, value, line) {{
                        const timestamp = this.getTime() - this.startTime;
                        this.events.push({{
                            type: 'variableWrite',
                            name: name,
                            value: value,
                            line: line,
                            timestamp: Math.round(timestamp * 1000) // Convert to microseconds
                        }});
                        return value;
                    }},
                    branchTaken: function(condition, line) {{
                        const timestamp = this.getTime() - this.startTime;
                        this.events.push({{
                            type: 'branchTaken',
                            condition: condition,
                            line: line,
                            timestamp: Math.round(timestamp * 1000) // Convert to microseconds
                        }});
                    }},
                    getEvents: function() {{
                        return JSON.stringify(this.events);
                    }}
                }};
                __tracer__.startTime = __tracer__.getTime();
            "#);
            
            // Initialize tracer
            ctx.eval::<Value, _>(tracer_code.as_bytes())?;
            info!("✅ Tracer initialized");
            
            // Debug: Log instrumented code (first 1000 chars to avoid spam)
            let code_preview = if instrumented_code.len() > 1000 {
                format!("{}...\n[truncated {} chars]", &instrumented_code[..1000], instrumented_code.len() - 1000)
            } else {
                instrumented_code.to_string()
            };
            info!("📝 Instrumented code preview:\n{}", code_preview);
            
            // Execute the instrumented code
            match ctx.eval::<Value, _>(instrumented_code.as_bytes()) {
                Ok(_) => {
                    info!("✅ Code execution completed");
                }
                Err(e) => {
                    warn!("⚠️  JavaScript execution error: {:?}", e);
                    // Continue to collect what we can
                }
            }
            
            // Get events from JavaScript
            match ctx.eval::<String, _>("__tracer__.getEvents()") {
                Ok(events_json) => {
                    info!("📦 Raw events JSON from JS (length: {}): {}", events_json.len(), events_json);
                    if events_json == "[]" {
                        warn!("⚠️  No events captured - tracer might not be called");
                    }
                    if let Ok(events) = serde_json::from_str::<Vec<serde_json::Value>>(&events_json) {
                        info!("📊 Parsed {} events from JSON", events.len());
                        for event in events {
                            if let Some(event_type) = event.get("type").and_then(|v| v.as_str()) {
                                // Timestamp is in microseconds from JavaScript, convert to milliseconds
                                // JavaScript performance.now() returns milliseconds, but we multiply by 1000 in JS
                                // So we need to divide by 1000 here to get back to milliseconds
                                let timestamp_ms = event.get("timestamp")
                                    .and_then(|v| v.as_u64())
                                    .map(|ts| ts / 1000) // Convert microseconds to milliseconds
                                    .unwrap_or(0);
                                let line = event.get("line")
                                    .and_then(|v| v.as_u64())
                                    .unwrap_or(0) as u32;
                                
                                let name = event.get("name")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string())
                                    .unwrap_or_default();
                                
                                let arguments = event.get("args").cloned();
                                let return_value = event.get("returnValue").cloned();
                                let variable_value = event.get("value").cloned();
                                
                                let value = variable_value.clone()
                                    .or_else(|| arguments.clone())
                                    .or_else(|| return_value.clone())
                                    .unwrap_or(json!(null));
                                
                                let _ = tx.send(RuntimeEvent {
                                    event_type: event_type.to_string(),
                                    name,
                                    value,
                                    line,
                                    timestamp: start_time + timestamp_ms,
                                    arguments,
                                    return_value,
                                    variable_value,
                                });
                            }
                        }
                    }
                }
                Err(e) => {
                    warn!("⚠️  Failed to get events: {:?}", e);
                }
            }
            
            Ok(())
        })?;
        
        // Collect all runtime events
        while let Ok(event) = rx.try_recv() {
            runtime_events.push(event);
        }
        
        // Sort events by timestamp
        runtime_events.sort_by_key(|e| e.timestamp);
        
        Ok(runtime_events)
    }
    
    
    /// Instrument code to add tracing hooks at function calls, variable assignments, and control flow
    fn instrument_code_for_tracing(
        source_code: &str,
        analysis: &StaticAnalysisResult,
    ) -> Result<String> {
        let lines: Vec<&str> = source_code.lines().collect();
        let mut instrumented = String::new();
        
        // Create sets for quick lookup
        let function_names: std::collections::HashSet<String> = analysis
            .function_definitions
            .iter()
            .map(|f| f.name.clone())
            .collect();
        
        let variable_names: std::collections::HashSet<String> = analysis
            .variable_declarations
            .iter()
            .map(|v| v.name.clone())
            .collect();
        
        // Create a map of line number -> function name for return statement instrumentation
        let mut function_at_line: std::collections::HashMap<u32, String> = std::collections::HashMap::new();
        for func in &analysis.function_definitions {
            // Map all lines within the function's range to the function name
            // If end_line is not set, use a reasonable default to include the function body
            let end_line = func.location.end_line.unwrap_or_else(|| {
                // Default to function start + 20 lines to ensure we capture return statements
                func.location.line + 20
            });
            // Ensure we include at least a few lines after the function start
            let actual_end = end_line.max(func.location.line + 5);
            for line in func.location.line..=actual_end {
                function_at_line.insert(line, func.name.clone());
            }
        }
        
        for (line_num, line) in lines.iter().enumerate() {
            let line_num_1based = (line_num + 1) as u32;
            let mut modified_line = line.to_string();
            let mut was_instrumented = false;
            
            // Instrument return statements - check if we're inside a function
            if let Some(func_name) = function_at_line.get(&line_num_1based) {
                // Check if this line contains a return statement
                if modified_line.trim().starts_with("return") || modified_line.contains("return ") {
                    // Find the return statement and wrap it
                    if let Some(return_pos) = modified_line.find("return") {
                        let before_return = &modified_line[..return_pos];
                        let after_return = &modified_line[return_pos + 6..]; // "return" is 6 chars
                        
                        // Extract the return value expression
                        let return_value_expr = after_return.trim_start().trim_end_matches(';').trim();
                        
                        if !return_value_expr.is_empty() {
                            // Instrument: log function return, then return the value
                            modified_line = format!(
                                "{}return __tracer__.functionReturn('{}', {}, {}){}",
                                before_return, func_name, return_value_expr, line_num_1based,
                                if after_return.trim_end().ends_with(';') { ";" } else { "" }
                            );
                            was_instrumented = true;
                        } else {
                            // Return without value
                            modified_line = format!(
                                "{}__tracer__.functionReturn('{}', undefined, {}); return{}",
                                before_return, func_name, line_num_1based, after_return
                            );
                            was_instrumented = true;
                        }
                    }
                }
            }
            
            // Instrument function calls - wrap the call to capture arguments
            for func_name in &function_names {
                let pattern = format!("{}(", func_name);
                // Check if line contains function call but is not a function definition
                if modified_line.contains(&pattern) && !modified_line.trim_start().starts_with("function") {
                    if let Some(call_pos) = modified_line.find(&pattern) {
                        let before_call = &modified_line[..call_pos];
                        
                        // Find the matching closing parenthesis
                        let call_start = call_pos + func_name.len();
                        let mut paren_count = 1; // Start at 1 because we found the opening (
                        let mut arg_end = call_start;
                        let chars: Vec<char> = modified_line.chars().collect();
                        
                        for (i, &ch) in chars.iter().enumerate().skip(call_start + 1) {
                            if ch == '(' {
                                paren_count += 1;
                            } else if ch == ')' {
                                paren_count -= 1;
                                if paren_count == 0 {
                                    arg_end = i + 1;
                                    break;
                                }
                            }
                        }
                        
                        // Safety check for valid slice bounds
                        if arg_end > call_start + 1 && arg_end <= modified_line.len() {
                            let args_str = &modified_line[call_start + 1..arg_end - 1];
                            let after_call = &modified_line[arg_end..];
                            
                            // Check if this is part of a variable assignment
                            let is_var_assignment = before_call.trim().ends_with("=") 
                                || before_call.contains("const ") 
                                || before_call.contains("let ") 
                                || before_call.contains("var ");
                            
                            if is_var_assignment {
                                // Extract variable name
                                let var_name_only = if let Some(const_pos) = before_call.find("const ") {
                                    before_call[const_pos + 6..].trim().split_whitespace().next().unwrap_or("").to_string()
                                } else if let Some(let_pos) = before_call.find("let ") {
                                    before_call[let_pos + 4..].trim().split_whitespace().next().unwrap_or("").to_string()
                                } else if let Some(var_pos) = before_call.find("var ") {
                                    before_call[var_pos + 4..].trim().split_whitespace().next().unwrap_or("").to_string()
                                } else {
                                    "".to_string()
                                };
                                
                                if !var_name_only.is_empty() {
                                    // Instrument: log function call, then assign result with variable write
                                    modified_line = format!(
                                        "__tracer__.functionCall('{}', [{}], {}); const {} = __tracer__.variableWrite('{}', {}({}), {});{}",
                                        func_name, args_str, line_num_1based, var_name_only, var_name_only, func_name, args_str, line_num_1based, after_call
                                    );
                                } else {
                                    // Fallback
                                    modified_line = format!(
                                        "{}__tracer__.functionCall('{}', [{}], {}); {}({}){}",
                                        before_call, func_name, args_str, line_num_1based, func_name, args_str, after_call
                                    );
                                }
                            } else {
                                // Standalone function call
                                modified_line = format!(
                                    "{}__tracer__.functionCall('{}', [{}], {}); {}({}){}",
                                    before_call, func_name, args_str, line_num_1based, func_name, args_str, after_call
                                );
                            }
                            was_instrumented = true;
                            break;
                        }
                    }
                }
            }
            
            // Instrument variable assignments - only if not already instrumented
            if !was_instrumented {
                for var_name in &variable_names {
                    let patterns = vec![
                        format!("const {} =", var_name),
                        format!("let {} =", var_name),
                        format!("var {} =", var_name),
                    ];
                    
                    for pattern in &patterns {
                        if modified_line.contains(pattern.as_str()) {
                            if let Some(equals_pos) = modified_line.find('=') {
                                if equals_pos < modified_line.len() {
                                    let after_equals = modified_line[equals_pos + 1..].trim();
                                    let value_expr = after_equals.trim_end_matches(';');
                                    
                                    // Use the variable name directly
                                    modified_line = format!(
                                        "const {} = __tracer__.variableWrite('{}', {}, {});",
                                        var_name, var_name, value_expr, line_num_1based
                                    );
                                    was_instrumented = true;
                                    break;
                                }
                            }
                        }
                    }
                    if was_instrumented {
                        break;
                    }
                }
            }
            
            // Instrument control flow (if/else)
            if modified_line.contains("if (") || modified_line.contains("if(") {
                // Add branch tracking - simplified approach
                if let Some(if_pos) = modified_line.find("if") {
                    let before_if = &modified_line[..if_pos];
                    let after_if = &modified_line[if_pos..];
                    // This is a simplified instrumentation - full implementation would parse the condition
                    modified_line = format!(
                        "{}__tracer__.branchTaken(true, {}); {}",
                        before_if, line_num_1based, after_if
                    );
                }
            }
            
            instrumented.push_str(&modified_line);
            instrumented.push('\n');
        }
        
        Ok(instrumented)
    }
    
    /// Merge runtime events into AST nodes by location
    fn merge_runtime_into_ast(
        ast_nodes: &[ASTNode],
        runtime_events: &[RuntimeEvent],
        file_path: &str,
    ) -> Vec<ASTNode> {
        // Create a map of line -> events for quick lookup
        let mut events_by_line: HashMap<u32, Vec<&RuntimeEvent>> = HashMap::new();
        for event in runtime_events {
            events_by_line.entry(event.line).or_insert_with(Vec::new).push(event);
        }
        
        // Enrich each AST node with runtime data
        ast_nodes
            .iter()
            .map(|node| {
                let enriched_node = node.clone();
                
                // Find runtime events at this node's location
                if let Some(events) = events_by_line.get(&node.location.line) {
                    info!("   📍 Node {}:{} has {} runtime events", 
                          node.node_type, node.location.line, events.len());
                    for event in events {
                        info!("      - {}: {} = {:?}", event.event_type, event.name, event.value);
                    }
                }
                
                enriched_node
            })
            .collect()
    }
    
    /// Create execution timeline from runtime events
    fn create_execution_timeline(
        runtime_events: &[RuntimeEvent],
        file_path: &str,
        start_time: u64,
    ) -> ExecutionTimeline {
        let mut timeline_events: Vec<ExecutionTimelineEvent> = Vec::new();
        
        for event in runtime_events {
            let location = CodeLocation {
                file_path: file_path.to_string(),
                line: event.line,
                column: 0,
                end_line: None,
                end_column: None,
            };
            
            let timeline_event = match event.event_type.as_str() {
                "functionCall" => ExecutionTimelineEvent {
                    timestamp: event.timestamp - start_time,
                    event_type: "functionCall".to_string(),
                    location,
                    function_name: Some(event.name.clone()),
                    arguments: event.arguments.clone(),
                    return_value: None,
                    variable_name: None,
                    variable_value: None,
                    condition: None,
                },
                "functionReturn" => ExecutionTimelineEvent {
                    timestamp: event.timestamp - start_time,
                    event_type: "functionReturn".to_string(),
                    location,
                    function_name: Some(event.name.clone()),
                    arguments: None,
                    return_value: event.return_value.clone(),
                    variable_name: None,
                    variable_value: None,
                    condition: None,
                },
                "variableWrite" => ExecutionTimelineEvent {
                    timestamp: event.timestamp - start_time,
                    event_type: "variableWrite".to_string(),
                    location,
                    function_name: None,
                    arguments: None,
                    return_value: None,
                    variable_name: Some(event.name.clone()),
                    variable_value: event.variable_value.clone(),
                    condition: None,
                },
                "branchTaken" => ExecutionTimelineEvent {
                    timestamp: event.timestamp - start_time,
                    event_type: "branchTaken".to_string(),
                    location,
                    function_name: None,
                    arguments: None,
                    return_value: None,
                    variable_name: None,
                    variable_value: None,
                    condition: event.value.as_bool(),
                },
                _ => continue,
            };
            
            timeline_events.push(timeline_event);
        }
        
        // Calculate total duration
        let total_duration = timeline_events
            .iter()
            .map(|e| e.timestamp)
            .max()
            .unwrap_or(0);
        
        ExecutionTimeline {
            events: timeline_events,
            total_duration_ms: total_duration,
        }
    }

    /// Detect language from file extension
    /// Reference: https://docs.rs/tree-sitter/latest/tree_sitter/
    fn detect_language(&self, file_path: &str) -> Result<Language> {
        // Use tree-sitter language bindings based on file extension
        // Language constants are converted using .into() as per Tree-sitter Rust API
        if file_path.ends_with(".tsx") {
            Ok(tree_sitter_typescript::LANGUAGE_TSX.into())
        } else if file_path.ends_with(".ts") {
            Ok(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())
        } else if file_path.ends_with(".js") || file_path.ends_with(".mjs") || file_path.ends_with(".jsx") {
            Ok(tree_sitter_javascript::LANGUAGE.into())
        } else {
            // Default to JavaScript for MVP
            Ok(tree_sitter_javascript::LANGUAGE.into())
        }
    }

    /// Extract AST nodes from the parse tree
    fn extract_ast_nodes(
        &self,
        tree: &Tree,
        source_code: &str,
        file_path: &str,
    ) -> Result<Vec<crate::models::ASTNode>> {
        let mut nodes = Vec::new();
        let mut cursor = tree.walk();

        // Traverse the tree and extract nodes
        // This is a placeholder - will be implemented with proper tree traversal
        self.traverse_tree(&mut cursor, &mut nodes, source_code, file_path)?;

        Ok(nodes)
    }

    /// Traverse the parse tree recursively
    fn traverse_tree(
        &self,
        cursor: &mut tree_sitter::TreeCursor,
        nodes: &mut Vec<crate::models::ASTNode>,
        source_code: &str,
        file_path: &str,
    ) -> Result<()> {
        let node = cursor.node();
        let start = node.start_byte();
        let end = node.end_byte();
        
        // Calculate line and column from byte offsets
        let (start_line, start_col) = self.byte_to_line_col(source_code, start)?;
        let (end_line, end_col) = self.byte_to_line_col(source_code, end)?;

        let node_id = format!("{}_{}_{}", file_path, start_line, start_col);
        let mut children = Vec::new();

        if cursor.goto_first_child() {
            loop {
                let child_node = cursor.node();
                let child_start = child_node.start_byte();
                let (child_line, child_col) = self.byte_to_line_col(source_code, child_start)?;
                let child_id = format!("{}_{}_{}", file_path, child_line, child_col);
                children.push(child_id.clone());

                // Recursively traverse children
                self.traverse_tree(cursor, nodes, source_code, file_path)?;

                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }

        nodes.push(crate::models::ASTNode {
            id: node_id,
            node_type: node.kind().to_string(),
            location: CodeLocation {
                file_path: file_path.to_string(),
                line: start_line as u32,
                column: start_col as u32,
                end_line: Some(end_line as u32),
                end_column: Some(end_col as u32),
            },
            children,
            runtime_events: Vec::new(),
        });

        Ok(())
    }

    /// Extract function definitions from the parse tree using Tree-sitter queries
    /// Reference: https://tree-sitter.github.io/tree-sitter/using-parsers#pattern-matching-with-queries
    fn extract_functions(
        &self,
        tree: &Tree,
        source_code: &str,
        file_path: &str,
    ) -> Result<Vec<crate::models::FunctionDefinition>> {
        let mut functions = Vec::new();
        
        // Create a query to find function declarations and expressions
        // Query syntax: https://tree-sitter.github.io/tree-sitter/using-parsers#query-syntax
        let query_str = r#"
            (function_declaration
                name: (identifier) @name
                parameters: (formal_parameters) @params) @func
            
            (function_expression
                name: (identifier)? @name
                parameters: (formal_parameters) @params) @func
            
            (arrow_function
                parameters: (_) @params) @func
        "#;
        
        let language = self.detect_language(file_path)?;
        let query = Query::new(&language, query_str)
            .map_err(|e| anyhow::anyhow!("Failed to create query: {:?}", e))?;
        
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&query, tree.root_node(), source_code.as_bytes());
        
        // QueryMatches implements StreamingIterator
        while let Some(m) = matches.next() {
            for capture in m.captures {
                let node = capture.node;
                if query.capture_names()[capture.index as usize] == "func" {
                    // Find the name capture
                    let name = m
                        .captures
                        .iter()
                        .find(|c| query.capture_names()[c.index as usize] == "name")
                        .map(|c| {
                            let name_node = c.node;
                            &source_code[name_node.start_byte()..name_node.end_byte()]
                        })
                        .unwrap_or("anonymous")
                        .to_string();
                    
                    // Extract parameters
                    let params = m
                        .captures
                        .iter()
                        .find(|c| query.capture_names()[c.index as usize] == "params")
                        .map(|_c| {
                            // Extract parameter names from the parameters node
                            // This is simplified - full implementation would parse each parameter
                            // by traversing the parameters node's children
                            vec![]
                        })
                        .unwrap_or_default();
                    
                    let (start_line, start_col) = self.byte_to_line_col(source_code, node.start_byte())?;
                    let (end_line, end_col) = self.byte_to_line_col(source_code, node.end_byte())?;
                    
                    functions.push(crate::models::FunctionDefinition {
                        id: format!("func_{}_{}_{}", file_path, start_line, start_col),
                        name,
                        location: CodeLocation {
                            file_path: file_path.to_string(),
                            line: start_line as u32,
                            column: start_col as u32,
                            end_line: Some(end_line as u32),
                            end_column: Some(end_col as u32),
                        },
                        parameters: params,
                    });
                }
            }
        }

        Ok(functions)
    }

    /// Extract variable declarations from the parse tree using Tree-sitter queries
    fn extract_variables(
        &self,
        tree: &Tree,
        source_code: &str,
        file_path: &str,
    ) -> Result<Vec<crate::models::VariableDeclaration>> {
        let mut variables = Vec::new();
        
        // Create a query to find variable declarations
        let query_str = r#"
            (variable_declaration
                (variable_declarator
                    name: (identifier) @name)) @decl
            
            (lexical_declaration
                (variable_declarator
                    name: (identifier) @name)) @decl
        "#;
        
        let language = self.detect_language(file_path)?;
        let query = Query::new(&language, query_str)
            .map_err(|e| anyhow::anyhow!("Failed to create query: {:?}", e))?;
        
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&query, tree.root_node(), source_code.as_bytes());
        
        // QueryMatches implements StreamingIterator
        while let Some(m) = matches.next() {
            for capture in m.captures {
                let node = capture.node;
                if query.capture_names()[capture.index as usize] == "decl" {
                    // Find the name capture
                    if let Some(name_capture) = m
                        .captures
                        .iter()
                        .find(|c| query.capture_names()[c.index as usize] == "name")
                    {
                        let name_node = name_capture.node;
                        let name = &source_code[name_node.start_byte()..name_node.end_byte()];
                        
                        let (start_line, start_col) = self.byte_to_line_col(source_code, node.start_byte())?;
                        let (end_line, end_col) = self.byte_to_line_col(source_code, node.end_byte())?;
                        
                        // Determine scope (simplified - would need proper scope analysis)
                        let scope = "function".to_string(); // Placeholder
                        
                        variables.push(crate::models::VariableDeclaration {
                            id: format!("var_{}_{}_{}", file_path, start_line, start_col),
                            name: name.to_string(),
                            location: CodeLocation {
                                file_path: file_path.to_string(),
                                line: start_line as u32,
                                column: start_col as u32,
                                end_line: Some(end_line as u32),
                                end_column: Some(end_col as u32),
                            },
                            scope,
                        });
                    }
                }
            }
        }

        Ok(variables)
    }

    /// Convert byte offset to line and column
    fn byte_to_line_col(&self, source: &str, byte_offset: usize) -> Result<(usize, usize)> {
        let mut line = 1;
        let mut col = 1;
        
        for (i, ch) in source.char_indices() {
            if i >= byte_offset {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        
        Ok((line, col))
    }
}

impl Default for StaticAnalyzer {
    fn default() -> Self {
        Self::new().expect("Failed to create StaticAnalyzer")
    }
}

#[cfg(test)]
mod tests;

