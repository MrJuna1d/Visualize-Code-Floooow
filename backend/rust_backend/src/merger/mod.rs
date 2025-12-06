use crate::models::{
    EdgeType, EventType, ExecutionEdge, ExecutionGraph, ExecutionNode, NodeType, RuntimeEventType,
    TimelineEvent,
};
use anyhow::Result;
use std::collections::HashMap;

/// Merger module that combines static analysis and runtime traces
pub struct GraphMerger {
    node_map: HashMap<String, ExecutionNode>,
    edge_map: HashMap<(String, String), ExecutionEdge>,
    timeline: Vec<TimelineEvent>,
}

impl GraphMerger {
    /// Create a new graph merger
    pub fn new() -> Self {
        Self {
            node_map: HashMap::new(),
            edge_map: HashMap::new(),
            timeline: Vec::new(),
        }
    }

    /// Merge static analysis results with runtime trace events
    pub fn merge(
        &mut self,
        static_analysis: &crate::models::StaticAnalysisResult,
        runtime_events: &[crate::models::RuntimeTraceEvent],
    ) -> Result<ExecutionGraph> {
        // Clear previous state
        self.node_map.clear();
        self.edge_map.clear();
        self.timeline.clear();

        // First, add nodes from static analysis
        self.add_static_nodes(static_analysis)?;

        // Then, enrich with runtime trace data
        self.add_runtime_data(runtime_events)?;

        // Build the final graph
        let nodes: Vec<ExecutionNode> = self.node_map.values().cloned().collect();
        let edges: Vec<ExecutionEdge> = self.edge_map.values().cloned().collect();

        Ok(ExecutionGraph {
            nodes,
            edges,
            timeline: self.timeline.clone(),
        })
    }

    /// Add nodes from static analysis
    fn add_static_nodes(
        &mut self,
        static_analysis: &crate::models::StaticAnalysisResult,
    ) -> Result<()> {
        // Add function definition nodes
        for func in &static_analysis.function_definitions {
            let node = ExecutionNode {
                id: func.id.clone(),
                node_type: NodeType::FunctionCall,
                location: func.location.clone(),
                metadata: HashMap::from([
                    ("name".to_string(), serde_json::Value::String(func.name.clone())),
                    ("parameters".to_string(), serde_json::to_value(&func.parameters)?),
                ]),
            };
            self.node_map.insert(func.id.clone(), node);
        }

        // Add variable declaration nodes
        for var in &static_analysis.variable_declarations {
            let node = ExecutionNode {
                id: var.id.clone(),
                node_type: NodeType::VariableAssignment,
                location: var.location.clone(),
                metadata: HashMap::from([
                    ("name".to_string(), serde_json::Value::String(var.name.clone())),
                    ("scope".to_string(), serde_json::Value::String(var.scope.clone())),
                ]),
            };
            self.node_map.insert(var.id.clone(), node);
        }

        // Add AST nodes as expression nodes
        for ast_node in &static_analysis.ast_nodes {
            let node = ExecutionNode {
                id: ast_node.id.clone(),
                node_type: NodeType::Expression,
                location: ast_node.location.clone(),
                metadata: HashMap::from([(
                    "ast_type".to_string(),
                    serde_json::Value::String(ast_node.node_type.clone()),
                )]),
            };
            self.node_map.insert(ast_node.id.clone(), node);
        }

        Ok(())
    }

    /// Add runtime trace data to enrich the graph
    fn add_runtime_data(
        &mut self,
        runtime_events: &[crate::models::RuntimeTraceEvent],
    ) -> Result<()> {
        for event in runtime_events {
            // Match runtime events to static analysis nodes by location
            let matching_node_id = self.find_matching_node(&event.location)?;

            if let Some(node_id) = matching_node_id {
                // Update node with runtime data
                if let Some(node) = self.node_map.get_mut(&node_id) {
                    // Add runtime metadata
                    node.metadata
                        .insert("runtime_data".to_string(), event.data.clone());
                }

                // Create timeline event
                let timeline_event = TimelineEvent {
                    timestamp: event.timestamp,
                    node_id: node_id.clone(),
                    event_type: match &event.event_type {
                        RuntimeEventType::FunctionCall { .. } => EventType::Enter,
                        RuntimeEventType::FunctionReturn { .. } => EventType::Exit,
                        RuntimeEventType::VariableWrite { .. } => EventType::DataChange,
                        RuntimeEventType::BranchTaken { .. } => EventType::BranchTaken,
                        _ => EventType::DataChange,
                    },
                    data: Some(event.data.clone()),
                };
                self.timeline.push(timeline_event);

                // Create edges based on event type
                match &event.event_type {
                    RuntimeEventType::FunctionCall { arguments, .. } => {
                        // Create edges from arguments to function
                        // This is simplified - actual implementation will track data flow
                        for (i, arg) in arguments.iter().enumerate() {
                            let arg_node_id = format!("arg_{}_{}", node_id, i);
                            let edge = ExecutionEdge {
                                from: arg_node_id,
                                to: node_id.clone(),
                                edge_type: EdgeType::DataFlow,
                                data: Some(arg.clone()),
                            };
                            self.edge_map
                                .insert((edge.from.clone(), edge.to.clone()), edge);
                        }
                    }
                    RuntimeEventType::FunctionReturn { return_value } => {
                        // Create return edge
                        if let Some(return_val) = return_value {
                            let return_node_id = format!("return_{}", node_id);
                            let edge = ExecutionEdge {
                                from: node_id.clone(),
                                to: return_node_id,
                                edge_type: EdgeType::ReturnValue,
                                data: Some(serde_json::Value::clone(return_val)),
                            };
                            // Note: This is simplified - actual implementation needs proper tracking
                            self.edge_map.insert((edge.from.clone(), edge.to.clone()), edge);
                        }
                    }
                    _ => {}
                }
            }
        }

        Ok(())
    }

    /// Find a node that matches the given location
    fn find_matching_node(&self, location: &crate::models::CodeLocation) -> Result<Option<String>> {
        // Find the node with the closest matching location
        // This is a simplified matching - actual implementation should handle
        // cases where multiple nodes might match or no exact match exists
        for (id, node) in &self.node_map {
            if node.location.file_path == location.file_path
                && node.location.line == location.line
                && node.location.column == location.column
            {
                return Ok(Some(id.clone()));
            }
        }

        // If no exact match, find the closest node in the same file
        for (id, node) in &self.node_map {
            if node.location.file_path == location.file_path
                && node.location.line <= location.line
                && (node.location.end_line.is_none()
                    || node.location.end_line.unwrap() >= location.line)
            {
                return Ok(Some(id.clone()));
            }
        }

        Ok(None)
    }
}

impl Default for GraphMerger {
    fn default() -> Self {
        Self::new()
    }
}

