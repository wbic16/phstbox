//! Phext MCP Server Library
//!
//! This crate provides an MCP (Model Context Protocol) interface to libphext-rs,
//! enabling LLMs to interact with 11-dimensional phext documents using an
//! SQ-style database interface (select, insert, update, delete).
//!
//! # Architecture
//!
//! The server consists of three main components:
//!
//! - **PhextStore**: Thread-safe in-memory storage for loaded phext documents
//!   with coordinate-indexed hashmap for O(1) access
//! - **PhextTools**: MCP tool definitions and handlers implementing the SQ interface
//! - **McpServer**: JSON-RPC server handling MCP protocol over stdio
//!
//! # Usage
//!
//! ```no_run
//! use phext_mcp::McpServer;
//!
//! #[tokio::main]
//! async fn main() {
//!     let server = McpServer::new();
//!     server.run_stdio().await.unwrap();
//! }
//! ```
//!
//! # MCP Configuration
//!
//! Add to your `.mcphost.yml` or `mcp.json`:
//!
//! ```yaml
//! mcpServers:
//!   phext:
//!     type: "local"
//!     command: ["phext-mcp"]
//! ```

pub mod server;
pub mod store;
pub mod tools;

pub use server::McpServer;
pub use store::{LoadedPhext, PhextStore, StoreError, CoordinateInfo, Coordinate};
pub use tools::PhextTools;
