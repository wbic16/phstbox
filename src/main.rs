//! Phext MCP Server Binary
//!
//! A Model Context Protocol server providing SQ-style access to phext documents.
//!
//! ## Usage
//!
//! Run as an MCP server (stdio transport):
//! ```bash
//! phext-mcp
//! ```
//!
//! With debug logging:
//! ```bash
//! RUST_LOG=debug phext-mcp
//! ```
//!
//! ## MCP Configuration
//!
//! Add to your MCP host configuration (e.g., `.mcphost.yml`):
//!
//! ```yaml
//! mcpServers:
//!   phext:
//!     type: "local"
//!     command: ["phext-mcp"]
//! ```

use phext_mcp::McpServer;
use tracing_subscriber::{fmt, EnvFilter};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging (stderr so stdout is reserved for MCP protocol)
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    
    // Create and run the MCP server
    let server = McpServer::new();
    server.run_stdio().await?;
    
    Ok(())
}
