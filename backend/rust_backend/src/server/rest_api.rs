use crate::file_reader::FileReader;
use crate::models::{ExecutionTimeline, StaticAnalysisResult};
use crate::static_analysis::StaticAnalyzer;
use anyhow::{Context, Result};
use axum::{
    extract::Path,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::{error, info};

/// Request body for file analysis
#[derive(Debug, Deserialize)]
pub struct AnalyzeRequest {
    pub file_path: String,
    pub source_code: Option<String>,
}

/// Response containing enriched AST and timeline
#[derive(Debug, Serialize)]
pub struct AnalyzeResponse {
    pub enriched_ast: StaticAnalysisResult,
    pub timeline: ExecutionTimeline,
}

/// Create REST API routes
pub fn create_rest_routes() -> Router {
    Router::new()
        .route("/api/analyze", post(analyze_file_endpoint))
        .route("/api/timeline/:file", get(get_timeline_endpoint))
        .route("/api/health", get(health_check))
}

/// Health check endpoint
async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "service": "code-dataflow-visualizer"
    }))
}

/// Analyze a file and return enriched AST with execution timeline
async fn analyze_file_endpoint(
    Json(payload): Json<AnalyzeRequest>,
) -> Result<Json<AnalyzeResponse>, String> {
    info!("📥 Received analysis request for file: {}", payload.file_path);

    // Create analyzer
    let mut analyzer = StaticAnalyzer::new()
        .map_err(|e| format!("Failed to create analyzer: {}", e))?;

    // Read source code
    let source_code = if let Some(code) = payload.source_code {
        info!("Using provided source code ({} bytes)", code.len());
        code
    } else {
        info!("Reading file from disk: {}", payload.file_path);
        FileReader::read_file(&payload.file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?
    };

    // Perform static analysis
    info!("🔍 Starting static analysis...");
    let result = analyzer
        .analyze_file(&payload.file_path, &source_code)
        .map_err(|e| format!("Analysis failed: {}", e))?;

    info!("✅ Static analysis complete. Found {} functions, {} variables", 
          result.function_definitions.len(), 
          result.variable_declarations.len());

    // Enrich with runtime data
    info!("🚀 Enriching AST with runtime data...");
    let (enriched_result, timeline) = analyzer
        .enrich_ast_with_runtime_data(&result, &source_code)
        .map_err(|e| format!("Runtime enrichment failed: {}", e))?;

    info!("✅ Analysis complete. Timeline has {} events, duration: {}ms",
          timeline.events.len(),
          timeline.total_duration_ms);

    Ok(Json(AnalyzeResponse {
        enriched_ast: enriched_result,
        timeline,
    }))
}

/// Get timeline for a specific file (cached or regenerated)
async fn get_timeline_endpoint(
    Path(file_path): Path<String>,
) -> Result<Json<ExecutionTimeline>, String> {
    info!("📥 Timeline request for file: {}", file_path);

    // For now, we'll regenerate it. In the future, you could cache this
    let mut analyzer = StaticAnalyzer::new()
        .map_err(|e| format!("Failed to create analyzer: {}", e))?;

    let source_code = FileReader::read_file(&file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let result = analyzer
        .analyze_file(&file_path, &source_code)
        .map_err(|e| format!("Analysis failed: {}", e))?;

    let (_, timeline) = analyzer
        .enrich_ast_with_runtime_data(&result, &source_code)
        .map_err(|e| format!("Runtime enrichment failed: {}", e))?;

    Ok(Json(timeline))
}

