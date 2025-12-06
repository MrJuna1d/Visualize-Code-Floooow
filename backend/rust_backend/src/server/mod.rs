use crate::file_reader::FileReader;
use crate::merger::GraphMerger;
use crate::models::{ClientMessage, ServerMessage};
use crate::runtime_tracing::RuntimeTracer;
use crate::static_analysis::StaticAnalyzer;
use anyhow::{Context, Result};
use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Response,
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};
use tracing::{error, info, warn};
use tower_http::cors::CorsLayer;

mod rest_api;

/// Start the server with both WebSocket and REST API
pub async fn start() -> Result<()> {
    // Create REST API routes
    let rest_routes = rest_api::create_rest_routes();
    
    // Combine WebSocket and REST routes
    let app = Router::new()
        .route("/ws", get(handle_websocket))
        .merge(rest_routes)
        .layer(CorsLayer::permissive()); // Allow CORS for frontend

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    info!("🚀 Server listening on http://127.0.0.1:8080");
    info!("📡 WebSocket: ws://127.0.0.1:8080/ws");
    info!("🌐 REST API endpoints:");
    info!("   POST /api/analyze - Analyze a file and get timeline");
    info!("   GET  /api/timeline/:file - Get timeline for a file");
    info!("   GET  /api/health - Health check");

    // Start V8 Inspector listener in background
    tokio::spawn(async move {
        info!("🚀 Starting V8 Inspector listener task...");
        if let Err(e) = start_v8_inspector_listener().await {
            error!("❌ V8 Inspector listener error: {}", e);
            error!("   Stack trace: {:?}", e);
        }
    });

    axum::serve(listener, app).await?;

    Ok(())
}

/// Handle WebSocket connection
async fn handle_websocket(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)
}

/// Handle individual WebSocket connection
async fn handle_socket(mut socket: WebSocket) {
    info!("New WebSocket connection established");

    let analyzer = Arc::new(Mutex::new(
        StaticAnalyzer::new().expect("Failed to create analyzer"),
    ));
    let tracer = Arc::new(Mutex::new(RuntimeTracer::new()));
    let merger = Arc::new(Mutex::new(GraphMerger::new()));

    while let Some(msg) = socket.recv().await {
        match msg {
            Ok(Message::Text(text)) => {
                if let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) {
                    let response = handle_client_message(
                        client_msg,
                        &analyzer,
                        &tracer,
                        &merger,
                    )
                    .await;

                    if let Ok(response_json) = serde_json::to_string(&response) {
                        if socket.send(Message::Text(response_json)).await.is_err() {
                            break;
                        }
                    }
                } else {
                    error!("Failed to parse client message: {}", text);
                    let error_msg = ServerMessage::Error {
                        message: "Invalid message format".to_string(),
                    };
                    if let Ok(error_json) = serde_json::to_string(&error_msg) {
                        let _ = socket.send(Message::Text(error_json)).await;
                    }
                }
            }
            Ok(Message::Close(_)) => {
                info!("WebSocket connection closed");
                break;
            }
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
            _ => {}
        }
    }
}

/// Handle client messages and generate responses
async fn handle_client_message(
    msg: ClientMessage,
    analyzer: &Arc<Mutex<StaticAnalyzer>>,
    tracer: &Arc<Mutex<RuntimeTracer>>,
    _merger: &Arc<Mutex<GraphMerger>>,
) -> ServerMessage {
    match msg {
        ClientMessage::AnalyzeCode { file_path } => {
            match analyze_code_handler(file_path, analyzer).await {
                Ok(result) => ServerMessage::AnalysisComplete { result },
                Err(e) => ServerMessage::Error {
                    message: format!("Analysis failed: {}", e),
                },
            }
        }
        ClientMessage::StartTracing { file_path } => {
            match start_tracing_handler(file_path.clone(), tracer).await {
                Ok(_) => ServerMessage::TraceEvent {
                    event: crate::models::RuntimeTraceEvent {
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as u64,
                        event_type: crate::models::RuntimeEventType::FunctionCall {
                            function_name: "tracing_started".to_string(),
                            arguments: vec![],
                        },
                        location: crate::models::CodeLocation {
                            file_path,
                            line: 0,
                            column: 0,
                            end_line: None,
                            end_column: None,
                        },
                        data: serde_json::json!({}),
                    },
                },
                Err(e) => ServerMessage::Error {
                    message: format!("Failed to start tracing: {}", e),
                },
            }
        }
        ClientMessage::StopTracing => {
            let mut tracer_guard = tracer.lock().await;
            match tracer_guard.stop_tracing() {
                Ok(_) => ServerMessage::TraceEvent {
                    event: crate::models::RuntimeTraceEvent {
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as u64,
                        event_type: crate::models::RuntimeEventType::FunctionReturn {
                            return_value: Some(serde_json::json!({"status": "stopped"})),
                        },
                        location: crate::models::CodeLocation {
                            file_path: String::new(),
                            line: 0,
                            column: 0,
                            end_line: None,
                            end_column: None,
                        },
                        data: serde_json::json!({}),
                    },
                },
                Err(e) => ServerMessage::Error {
                    message: format!("Failed to stop tracing: {}", e),
                },
            }
        }
        ClientMessage::GetExecutionGraph => {
            // This would merge static analysis and runtime traces
            // For now, return an empty graph
            ServerMessage::ExecutionGraph {
                graph: crate::models::ExecutionGraph {
                    nodes: vec![],
                    edges: vec![],
                    timeline: vec![],
                },
            }
        }
    }
}

/// Handler for AnalyzeCode message
async fn analyze_code_handler(
    file_path: String,
    analyzer: &Arc<Mutex<StaticAnalyzer>>,
) -> Result<crate::models::StaticAnalysisResult> {
    // Read the file
    let source_code = FileReader::read_file(&file_path)?;

    // Analyze it
    let mut analyzer_guard = analyzer.lock().await;
    analyzer_guard.analyze_file(&file_path, &source_code)
}

/// Handler for StartTracing message
async fn start_tracing_handler(
    file_path: String,
    tracer: &Arc<Mutex<RuntimeTracer>>,
) -> Result<()> {
    let mut tracer_guard = tracer.lock().await;
    tracer_guard.start_tracing(&file_path)
}

/// Inspector info from discovery endpoint
#[derive(Debug, Deserialize)]
struct InspectorInfo {
    id: String,
    #[serde(rename = "webSocketDebuggerUrl")]
    web_socket_debugger_url: String,
}

/// V8 Inspector request/response structures
#[derive(Debug, Serialize)]
struct InspectorRequest {
    id: u64,
    method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct InspectorResponse {
    id: Option<u64>,
    method: Option<String>,
    params: Option<serde_json::Value>,
    result: Option<serde_json::Value>,
    error: Option<InspectorError>,
}

#[derive(Debug, Deserialize)]
struct InspectorError {
    code: i32,
    message: String,
}

/// Discover V8 Inspector WebSocket URL
async fn discover_inspector_url(port: u16) -> Result<String> {
    let url = format!("http://localhost:{}/json", port);

    let response = match reqwest::get(&url).await {
        Ok(resp) => resp,
        Err(e) => {
            return Err(anyhow::anyhow!("Cannot reach inspector discovery endpoint: {}", e));
        }
    };

    let inspectors: Vec<InspectorInfo> = match response.json().await {
        Ok(inspectors) => inspectors,
        Err(e) => {
            return Err(anyhow::anyhow!("Failed to parse inspector info: {}", e));
        }
    };

    if inspectors.is_empty() {
        return Err(anyhow::anyhow!("No inspector instances found on port {}", port));
    }

    // Use the first inspector (usually the main script)
    let inspector = &inspectors[0];
    info!("   Found inspector ID: {}", inspector.id);
    info!("   WebSocket URL: {}", inspector.web_socket_debugger_url);

    Ok(inspector.web_socket_debugger_url.clone())
}

/// Start V8 Inspector listener
async fn start_v8_inspector_listener() -> Result<()> {
    const INSPECTOR_PORT: u16 = 9229;
    
    info!("═══════════════════════════════════════════════════════════");
    info!("📡 V8 Inspector Listener Starting");
    info!("═══════════════════════════════════════════════════════════");
    info!("   Port: {}", INSPECTOR_PORT);
    info!("   Waiting for Node.js to start with:");
    info!("   → node --inspect={} your_file.js", INSPECTOR_PORT);
    info!("═══════════════════════════════════════════════════════════");
    
    // Wait for inspector to become available
    let mut retries = 0;
    const MAX_RETRIES: u32 = 300; // Try for 5 minutes (300 seconds)
    
    let ws_url = loop {
        match discover_inspector_url(INSPECTOR_PORT).await {
            Ok(url) => {
                info!("✅ Inspector discovered!");
                break url;
            }
            Err(e) => {
                retries += 1;
                if retries >= MAX_RETRIES {
                    error!("═══════════════════════════════════════════════════════════");
                    error!("❌ Failed to discover inspector after {} attempts", MAX_RETRIES);
                    error!("   Last error: {}", e);
                    error!("   Make sure you run: node --inspect={} your_file.js", INSPECTOR_PORT);
                    error!("═══════════════════════════════════════════════════════════");
                    return Err(anyhow::anyhow!(
                        "Failed to discover inspector after {} attempts: {}",
                        MAX_RETRIES,
                        e
                    ));
                }
                // Log every attempt so user knows it's working
                info!("⏳ Waiting for inspector... (attempt {}/{}) - {}", retries, MAX_RETRIES, e);
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            }
        }
    };
    
    // Connect to inspector WebSocket
    info!("═══════════════════════════════════════════════════════════");
    info!("🔌 Connecting to V8 Inspector...");
    info!("   URL: {}", ws_url);
    info!("═══════════════════════════════════════════════════════════");
    
    let (ws_stream, _) = match connect_async(&ws_url).await {
        Ok(stream) => {
            info!("✅✅✅ CONNECTED TO V8 INSPECTOR! ✅✅✅");
            info!("═══════════════════════════════════════════════════════════");
            info!("📤 Connection confirmed - Rust backend is now listening");
            info!("═══════════════════════════════════════════════════════════");
            stream
        }
        Err(e) => {
            error!("❌ Failed to connect to inspector WebSocket: {}", e);
            return Err(anyhow::anyhow!("Failed to connect: {}", e));
        }
    };
    
    let (mut write, mut read) = ws_stream.split();
    
    // Enable Debugger and Runtime domains
    // Note: V8 Inspector uses JSON-RPC protocol, so we send proper requests
    let enable_debugger = InspectorRequest {
        id: 1,
        method: "Debugger.enable".to_string(),
        params: None,
    };
    
    write
        .send(WsMessage::Text(serde_json::to_string(&enable_debugger)?))
        .await
        .context("Failed to enable Debugger domain")?;
    info!("🔧 Sent Debugger.enable request");
    
    let enable_runtime = InspectorRequest {
        id: 2,
        method: "Runtime.enable".to_string(),
        params: None,
    };
    
    write
        .send(WsMessage::Text(serde_json::to_string(&enable_runtime)?))
        .await
        .context("Failed to enable Runtime domain")?;
    info!("🔧 Sent Runtime.enable request");
    
    // Listen for events
    info!("📊 Listening for V8 Inspector events...");
    info!("   (Press Ctrl+C to stop)");
    
    while let Some(msg) = read.next().await {
        match msg {
            Ok(WsMessage::Text(text)) => {
                // Log the event
                if let Ok(response) = serde_json::from_str::<InspectorResponse>(&text) {
                    if let Some(method) = response.method {
                        info!("📦 Received event: {}", method);
                        if let Some(params) = response.params {
                            info!("   Params: {}", serde_json::to_string_pretty(&params).unwrap_or_default());
                        }
                    } else if let Some(id) = response.id {
                        // Response to our command
                        match id {
                            1 => {
                                info!("✅ Debugger.enable confirmed (request ID: {})", id);
                                if let Some(result) = response.result {
                                    info!("   Result: {}", serde_json::to_string_pretty(&result).unwrap_or_default());
                                }
                                if let Some(err) = response.error {
                                    warn!("   Error: {} - {}", err.code, err.message);
                                }
                            }
                            2 => {
                                info!("✅ Runtime.enable confirmed (request ID: {})", id);
                                if let Some(result) = response.result {
                                    info!("   Result: {}", serde_json::to_string_pretty(&result).unwrap_or_default());
                                }
                                if let Some(err) = response.error {
                                    warn!("   Error: {} - {}", err.code, err.message);
                                }
                            }
                            _ => {
                                info!("✅ Received response for request ID: {}", id);
                                if let Some(result) = response.result {
                                    info!("   Result: {}", serde_json::to_string_pretty(&result).unwrap_or_default());
                                }
                                if let Some(err) = response.error {
                                    warn!("   Error: {} - {}", err.code, err.message);
                                }
                            }
                        }
                    }
                } else {
                    // Log raw message if it's not JSON
                    info!("📨 Received message: {}", text);
                }
            }
            Ok(WsMessage::Close(_)) => {
                info!("🔌 Inspector WebSocket closed");
                break;
            }
            Err(e) => {
                error!("❌ WebSocket error: {}", e);
                break;
            }
            _ => {}
        }
    }
    
    Ok(())
}

