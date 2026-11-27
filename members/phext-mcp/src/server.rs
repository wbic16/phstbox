//! Phext MCP Server
//!
//! This module implements the MCP server that handles JSON-RPC communication
//! over stdio, exposing phext operations as MCP tools.

use std::io::{self, BufRead, Write};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tracing::{debug, error, info, warn};

use crate::store::PhextStore;
use crate::tools::PhextTools;

/// JSON-RPC request structure
#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    _jsonrpc: String,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

/// JSON-RPC response structure
#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize)]
struct JsonRpcError {
    code: i32,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<Value>,
}

/// MCP Server implementation
pub struct McpServer {
    #[allow(dead_code)]
    store: Arc<PhextStore>,
    tools: PhextTools,
    server_info: ServerInfo,
}

#[derive(Debug, Clone, Serialize)]
struct ServerInfo {
    name: String,
    version: String,
}

impl McpServer {
    pub fn new() -> Self {
        let store = Arc::new(PhextStore::new());
        let tools = PhextTools::new(store.clone());
        
        Self {
            store,
            tools,
            server_info: ServerInfo {
                name: "phext-mcp".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
        }
    }
    
    /// Run the server using stdio transport
    pub async fn run_stdio(&self) -> io::Result<()> {
        info!("Phext MCP Server starting on stdio...");
        
        let stdin = io::stdin();
        let mut stdout = io::stdout();
        
        for line in stdin.lock().lines() {
            let line = line?;
            if line.is_empty() {
                continue;
            }
            
            debug!("Received: {}", line);
            
            match serde_json::from_str::<JsonRpcRequest>(&line) {
                Ok(request) => {
                    let response = self.handle_request(request).await;
                    let response_json = serde_json::to_string(&response)?;
                    
                    debug!("Sending: {}", response_json);
                    writeln!(stdout, "{}", response_json)?;
                    stdout.flush()?;
                }
                Err(e) => {
                    error!("Failed to parse request: {}", e);
                    let error_response = JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id: Value::Null,
                        result: None,
                        error: Some(JsonRpcError {
                            code: -32700,
                            message: format!("Parse error: {}", e),
                            data: None,
                        }),
                    };
                    let response_json = serde_json::to_string(&error_response)?;
                    writeln!(stdout, "{}", response_json)?;
                    stdout.flush()?;
                }
            }
        }
        
        Ok(())
    }
    
    async fn handle_request(&self, request: JsonRpcRequest) -> JsonRpcResponse {
        let id = request.id.clone().unwrap_or(Value::Null);
        
        match request.method.as_str() {
            // MCP Protocol Methods
            "initialize" => self.handle_initialize(id, request.params),
            "initialized" => self.handle_initialized(id),
            "tools/list" => self.handle_tools_list(id),
            "tools/call" => self.handle_tools_call(id, request.params).await,
            "resources/list" => self.handle_resources_list(id),
            "prompts/list" => self.handle_prompts_list(id),
            "ping" => self.handle_ping(id),
            
            // Notification methods (no response needed for some)
            "notifications/cancelled" => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(json!({})),
                error: None,
            },
            
            _ => {
                warn!("Unknown method: {}", request.method);
                JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32601,
                        message: format!("Method not found: {}", request.method),
                        data: None,
                    }),
                }
            }
        }
    }
    
    fn handle_initialize(&self, id: Value, params: Value) -> JsonRpcResponse {
        info!("MCP Initialize request received");
        debug!("Initialize params: {:?}", params);
        
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {
                        "listChanged": false
                    },
                    "resources": {
                        "subscribe": false,
                        "listChanged": false
                    },
                    "prompts": {
                        "listChanged": false
                    }
                },
                "serverInfo": {
                    "name": self.server_info.name,
                    "version": self.server_info.version
                }
            })),
            error: None,
        }
    }
    
    fn handle_initialized(&self, id: Value) -> JsonRpcResponse {
        info!("MCP Initialized notification received");
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({})),
            error: None,
        }
    }
    
    fn handle_tools_list(&self, id: Value) -> JsonRpcResponse {
        let tools = self.tools.tools();
        
        let tool_list: Vec<Value> = tools.into_iter().map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": t.input_schema
            })
        }).collect();
        
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "tools": tool_list
            })),
            error: None,
        }
    }
    
    async fn handle_tools_call(&self, id: Value, params: Value) -> JsonRpcResponse {
        let name = params.get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let arguments = params.get("arguments")
            .cloned()
            .unwrap_or(json!({}));
        
        info!("Tool call: {} with args: {:?}", name, arguments);
        
        // Create a pseudo ToolCall for our handler
        let call = rmcp::model::ToolCall {
            name: name.to_string(),
            arguments,
        };
        
        let result = self.tools.call(&call).await;
        
        let content: Vec<Value> = result.content.into_iter().map(|c| {
            match c {
                rmcp::model::Content::Text { text } => json!({
                    "type": "text",
                    "text": text
                }),
                _ => json!({
                    "type": "text",
                    "text": "Unsupported content type"
                }),
            }
        }).collect();
        
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "content": content,
                "isError": result.is_error.unwrap_or(false)
            })),
            error: None,
        }
    }
    
    fn handle_resources_list(&self, id: Value) -> JsonRpcResponse {
        // Phext MCP could expose loaded phexts as resources in the future
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "resources": []
            })),
            error: None,
        }
    }
    
    fn handle_prompts_list(&self, id: Value) -> JsonRpcResponse {
        // Prompts for common phext operations
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "prompts": [
                    {
                        "name": "explore_phext",
                        "description": "Explore the structure of a loaded phext document",
                        "arguments": [
                            {
                                "name": "name",
                                "description": "Name of the phext to explore",
                                "required": false
                            }
                        ]
                    },
                    {
                        "name": "search_and_summarize",
                        "description": "Search a phext and summarize matching content",
                        "arguments": [
                            {
                                "name": "query",
                                "description": "Search query",
                                "required": true
                            }
                        ]
                    }
                ]
            })),
            error: None,
        }
    }
    
    fn handle_ping(&self, id: Value) -> JsonRpcResponse {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({})),
            error: None,
        }
    }
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}

// Simple model definitions to avoid full rmcp dependency issues
pub mod rmcp {
    pub mod model {
        use serde_json::Value;
        
        pub struct Tool {
            pub name: String,
            pub description: Option<String>,
            pub input_schema: Value,
        }
        
        pub struct ToolCall {
            pub name: String,
            pub arguments: Value,
        }
        
        pub struct CallToolResult {
            pub content: Vec<Content>,
            pub is_error: Option<bool>,
        }
        
        pub enum Content {
            Text { text: String },
            Image { data: String, mime_type: String },
        }
        
        impl Content {
            pub fn text(s: impl Into<String>) -> Self {
                Content::Text { text: s.into() }
            }
        }
    }
}
