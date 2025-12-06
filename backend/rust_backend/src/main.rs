use code_dataflow_visualizer::server;
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing with default level if RUST_LOG is not set
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    println!("═══════════════════════════════════════════════════════════");
    println!("🚀 Code Dataflow Visualizer Backend Starting");
    println!("═══════════════════════════════════════════════════════════");
    tracing::info!("Starting Code Dataflow Visualizer backend");

    // Start the WebSocket server
    server::start().await?;

    Ok(())
}

