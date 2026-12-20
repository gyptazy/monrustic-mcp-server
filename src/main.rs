mod client;
mod server;

use anyhow::Result;
use clap::Parser;
use rmcp::{ServiceExt, transport::stdio};

#[derive(Parser)]
#[command(
    name = "monrustic-mcp-server",
    version,
    about = "MCP server for the Monrustic monitoring platform",
    long_about = "Exposes the Monrustic REST API as MCP tools so that AI assistants can \
        query and manage monitored hosts, services, downtimes, and alerts.\n\n\
        Authentication uses a Monrustic API key. Create one in the web UI under \
        Profile → API Keys. Viewer keys are sufficient for all read tools; write \
        tools (acknowledge, downtime, trigger_check) require Editor; \
        get_alerting_log requires Admin."
)]
struct Args {
    /// Base URL of the Monrustic server (e.g. https://monitoring.example.com or http://localhost:8080)
    #[arg(long, env = "MONRUSTIC_URL", default_value = "http://localhost:8080")]
    url: String,

    /// Monrustic API key (Bearer token, starts with mrk_)
    #[arg(long, env = "MONRUSTIC_API_KEY")]
    api_key: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Write logs to stderr so stdout stays clean for the MCP stdio transport.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let args = Args::parse();

    tracing::info!("connecting to Monrustic at {}", args.url);

    let client = client::MonrusticClient::new(args.url, args.api_key)?;
    let mcp = server::MonrusticMcp::new(client);

    let service = mcp.serve(stdio()).await?;
    service.waiting().await?;

    Ok(())
}
