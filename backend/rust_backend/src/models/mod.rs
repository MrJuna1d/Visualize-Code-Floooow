use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents a node in the execution graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionNode {
    pub id: String,
    pub node_type: NodeType,
    pub location: CodeLocation,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Types of nodes in the execution graph
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum NodeType {
    FunctionCall,
    FunctionReturn,
    VariableAssignment,
    ConditionalBranch,
    LoopIteration,
    Expression,
}

/// Represents a location in source code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeLocation {
    pub file_path: String,
    pub line: u32,
    pub column: u32,
    pub end_line: Option<u32>,
    pub end_column: Option<u32>,
}

/// Represents an edge in the execution graph (data flow)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionEdge {
    pub from: String,
    pub to: String,
    pub edge_type: EdgeType,
    pub data: Option<serde_json::Value>,
}

/// Types of edges in the execution graph
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EdgeType {
    FunctionCall,
    DataFlow,
    ControlFlow,
    ReturnValue,
}

/// Unified execution graph combining static analysis and runtime traces
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionGraph {
    pub nodes: Vec<ExecutionNode>,
    pub edges: Vec<ExecutionEdge>,
    pub timeline: Vec<TimelineEvent>,
}

/// Represents an event in the execution timeline (legacy - use ExecutionTimelineEvent)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub timestamp: u64,
    pub node_id: String,
    pub event_type: EventType,
    pub data: Option<serde_json::Value>,
}

/// Execution timeline event for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionTimelineEvent {
    /// Timestamp in milliseconds since execution start
    pub timestamp: u64,
    /// Event type: "functionCall", "functionReturn", "variableWrite", "branchTaken"
    pub event_type: String,
    /// Code location where event occurred
    pub location: CodeLocation,
    /// Function name (for function-related events)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function_name: Option<String>,
    /// Arguments passed to function (for function calls)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<serde_json::Value>,
    /// Return value (for function returns)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_value: Option<serde_json::Value>,
    /// Variable name (for variable writes)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variable_name: Option<String>,
    /// Variable value (for variable writes)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variable_value: Option<serde_json::Value>,
    /// Condition value (for branch events)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<bool>,
}

/// Types of timeline events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EventType {
    Enter,
    Exit,
    DataChange,
    BranchTaken,
}

/// Static analysis result from Tree-sitter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticAnalysisResult {
    pub file_path: String,
    pub ast_nodes: Vec<ASTNode>,
    pub function_definitions: Vec<FunctionDefinition>,
    pub variable_declarations: Vec<VariableDeclaration>,
}

/// AST node from static analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ASTNode {
    pub id: String,
    pub node_type: String,
    pub location: CodeLocation,
    pub children: Vec<String>,
    /// Runtime events captured at this AST node
    #[serde(default)]
    pub runtime_events: Vec<RuntimeEventData>,
}

/// Runtime event data captured during execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeEventData {
    /// Event type: "functionCall", "variableWrite", "branchTaken", "functionReturn"
    pub event_type: String,
    /// Timestamp in milliseconds since execution start
    pub timestamp: u64,
    /// Event-specific data (arguments, values, etc.)
    pub data: serde_json::Value,
    /// Function name (for function calls/returns)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function_name: Option<String>,
    /// Variable name (for variable writes)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variable_name: Option<String>,
    /// Arguments passed to function (for function calls)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<serde_json::Value>,
    /// Return value (for function returns)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_value: Option<serde_json::Value>,
    /// Variable value (for variable writes)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variable_value: Option<serde_json::Value>,
}

/// Execution timeline for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionTimeline {
    /// Ordered list of execution events
    pub events: Vec<ExecutionTimelineEvent>,
    /// Total execution time in milliseconds
    pub total_duration_ms: u64,
}

/// Function definition from static analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDefinition {
    pub id: String,
    pub name: String,
    pub location: CodeLocation,
    pub parameters: Vec<String>,
}

/// Variable declaration from static analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableDeclaration {
    pub id: String,
    pub name: String,
    pub location: CodeLocation,
    pub scope: String,
}

/// Runtime trace event from V8 Inspector
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeTraceEvent {
    pub timestamp: u64,
    pub event_type: RuntimeEventType,
    pub location: CodeLocation,
    pub data: serde_json::Value,
}

/// Types of runtime trace events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RuntimeEventType {
    FunctionCall { function_name: String, arguments: Vec<serde_json::Value> },
    FunctionReturn { return_value: Option<serde_json::Value> },
    VariableRead { variable_name: String, value: serde_json::Value },
    VariableWrite { variable_name: String, value: serde_json::Value },
    BranchTaken { condition: bool },
}

/// Request/Response types for WebSocket communication
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    AnalyzeCode { file_path: String },
    StartTracing { file_path: String },
    StopTracing,
    GetExecutionGraph,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
    AnalysisComplete { result: StaticAnalysisResult },
    TraceEvent { event: RuntimeTraceEvent },
    ExecutionGraph { graph: ExecutionGraph },
    Error { message: String },
}

