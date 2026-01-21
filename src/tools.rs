//! MCP Tools - SQ-style interface for phext operations
//!
//! This module defines all the MCP tools that expose phext operations
//! following the SQ database-style API.

use std::path::PathBuf;
use std::sync::Arc;

use crate::server::rmcp::model::{CallToolResult, Content, Tool, ToolCall};
use serde_json::{json, Value};

use crate::store::{PhextStore, StoreError};

/// Tool definitions for the MCP server
pub struct PhextTools {
    store: Arc<PhextStore>,
}

impl PhextTools {
    pub fn new(store: Arc<PhextStore>) -> Self {
        Self { store }
    }
    
    /// Get all available tool definitions
    pub fn tools(&self) -> Vec<Tool> {
        vec![
            // Document management
            self.tool_load(),
            self.tool_create(),
            self.tool_unload(),
            self.tool_save(),
            self.tool_list(),
            self.tool_status(),
            self.tool_set_default(),
            
            // SQ-style CRUD operations
            self.tool_select(),
            self.tool_insert(),
            self.tool_update(),
            self.tool_delete(),
            
            // Bulk operations
            self.tool_bulk_select(),
            self.tool_bulk_insert(),
            self.tool_bulk_update(),
            self.tool_bulk_delete(),
            
            // Query/Navigation
            self.tool_toc(),
            self.tool_delta(),
            self.tool_get(),
            self.tool_search(),
            
            // Coordinate utilities
            self.tool_navigate(),
            self.tool_coord_info(),
        ]
    }
    
    // ========== Document Management Tools ==========
    
    fn tool_load(&self) -> Tool {
        Tool {
            name: "phext_load".to_string(),
            description: Some("Load a phext file from disk into memory for navigation. Use 'name' to identify it later.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "File path to the phext file"
                    },
                    "name": {
                        "type": "string",
                        "description": "Name to identify this phext in memory (defaults to filename)"
                    }
                },
                "required": ["path"]
            }),
        }
    }
    
    fn tool_create(&self) -> Tool {
        Tool {
            name: "phext_create".to_string(),
            description: Some("Create a new empty phext in memory.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Name for the new phext"
                    },
                    "content": {
                        "type": "string",
                        "description": "Optional initial content"
                    }
                },
                "required": ["name"]
            }),
        }
    }
    
    fn tool_unload(&self) -> Tool {
        Tool {
            name: "phext_unload".to_string(),
            description: Some("Unload a phext from memory (saves if dirty).".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Name of the phext to unload"
                    }
                },
                "required": ["name"]
            }),
        }
    }
    
    fn tool_save(&self) -> Tool {
        Tool {
            name: "phext_save".to_string(),
            description: Some("Save a phext to disk.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    },
                    "path": {
                        "type": "string",
                        "description": "Optional new file path (save as)"
                    }
                }
            }),
        }
    }
    
    fn tool_list(&self) -> Tool {
        Tool {
            name: "phext_list".to_string(),
            description: Some("List all loaded phexts.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {}
            }),
        }
    }
    
    fn tool_status(&self) -> Tool {
        Tool {
            name: "phext_status".to_string(),
            description: Some("Get memory status of loaded phexts (scroll count, size, dirty flag).".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {}
            }),
        }
    }
    
    fn tool_set_default(&self) -> Tool {
        Tool {
            name: "phext_set_default".to_string(),
            description: Some("Set the default phext for operations.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Name of the phext to set as default"
                    }
                },
                "required": ["name"]
            }),
        }
    }
    
    // ========== SQ-style CRUD Operations ==========
    
    fn tool_select(&self) -> Tool {
        Tool {
            name: "phext_select".to_string(),
            description: Some("SELECT: Fetch content at a specific coordinate. Returns the scroll text, checksum, and byte length.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "coordinate": {
                        "type": "string",
                        "description": "Phext coordinate (e.g., '1.1.1/1.1.1/1.1.1' or '2.3.4/1.2.3/4.5.6')"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["coordinate"]
            }),
        }
    }
    
    fn tool_insert(&self) -> Tool {
        Tool {
            name: "phext_insert".to_string(),
            description: Some("INSERT: Append content to a coordinate. Creates the coordinate if it doesn't exist.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "coordinate": {
                        "type": "string",
                        "description": "Phext coordinate"
                    },
                    "content": {
                        "type": "string",
                        "description": "Content to insert"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["coordinate", "content"]
            }),
        }
    }
    
    fn tool_update(&self) -> Tool {
        Tool {
            name: "phext_update".to_string(),
            description: Some("UPDATE: Replace content at a coordinate. Overwrites existing content entirely.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "coordinate": {
                        "type": "string",
                        "description": "Phext coordinate"
                    },
                    "content": {
                        "type": "string",
                        "description": "New content"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["coordinate", "content"]
            }),
        }
    }
    
    fn tool_delete(&self) -> Tool {
        Tool {
            name: "phext_delete".to_string(),
            description: Some("DELETE: Remove content at a coordinate.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "coordinate": {
                        "type": "string",
                        "description": "Phext coordinate"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["coordinate"]
            }),
        }
    }
    
    // ========== Bulk Operations ==========
    
    fn tool_bulk_select(&self) -> Tool {
        Tool {
            name: "phext_bulk_select".to_string(),
            description: Some("Fetch content from multiple coordinates at once.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "coordinates": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Array of phext coordinates"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["coordinates"]
            }),
        }
    }
    
    fn tool_bulk_insert(&self) -> Tool {
        Tool {
            name: "phext_bulk_insert".to_string(),
            description: Some("Insert content at multiple coordinates atomically.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "entries": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "coordinate": { "type": "string" },
                                "content": { "type": "string" }
                            }
                        },
                        "description": "Array of {coordinate, content} pairs"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["entries"]
            }),
        }
    }
    
    fn tool_bulk_update(&self) -> Tool {
        Tool {
            name: "phext_bulk_update".to_string(),
            description: Some("Update content at multiple coordinates atomically.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "entries": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "coordinate": { "type": "string" },
                                "content": { "type": "string" }
                            }
                        },
                        "description": "Array of {coordinate, content} pairs"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["entries"]
            }),
        }
    }
    
    fn tool_bulk_delete(&self) -> Tool {
        Tool {
            name: "phext_bulk_delete".to_string(),
            description: Some("Delete content at multiple coordinates.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "coordinates": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Array of phext coordinates"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["coordinates"]
            }),
        }
    }
    
    // ========== Query/Navigation Tools ==========
    
    fn tool_toc(&self) -> Tool {
        Tool {
            name: "phext_toc".to_string(),
            description: Some("TOC: Get table of contents showing all coordinates with size and checksum.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                }
            }),
        }
    }
    
    fn tool_delta(&self) -> Tool {
        Tool {
            name: "phext_delta".to_string(),
            description: Some("DELTA: Get hierarchical checksum map for integrity verification.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                }
            }),
        }
    }
    
    fn tool_get(&self) -> Tool {
        Tool {
            name: "phext_get".to_string(),
            description: Some("GET: Retrieve the complete raw phext content.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                }
            }),
        }
    }
    
    fn tool_search(&self) -> Tool {
        Tool {
            name: "phext_search".to_string(),
            description: Some("Search for content across all coordinates. Returns matching coordinates.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query (substring match)"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    },
                    "case_sensitive": {
                        "type": "boolean",
                        "description": "Whether search is case-sensitive (default: false)"
                    }
                },
                "required": ["query"]
            }),
        }
    }
    
    // ========== Coordinate Utilities ==========
    
    fn tool_navigate(&self) -> Tool {
        Tool {
            name: "phext_navigate".to_string(),
            description: Some("Navigate from a coordinate in a direction (up/down/left/right/forward/back through dimensions).".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "from": {
                        "type": "string",
                        "description": "Starting coordinate"
                    },
                    "direction": {
                        "type": "string",
                        "enum": ["up", "down", "left", "right", "forward", "back", 
                                 "next_scroll", "prev_scroll", "next_section", "prev_section",
                                 "next_chapter", "prev_chapter", "next_book", "prev_book"],
                        "description": "Navigation direction"
                    },
                    "steps": {
                        "type": "integer",
                        "description": "Number of steps (default: 1)"
                    }
                },
                "required": ["from", "direction"]
            }),
        }
    }
    
    fn tool_coord_info(&self) -> Tool {
        Tool {
            name: "phext_coord_info".to_string(),
            description: Some("Get detailed information about a coordinate (parsed components, validity, dimension breakdown).".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "coordinate": {
                        "type": "string",
                        "description": "Phext coordinate to analyze"
                    }
                },
                "required": ["coordinate"]
            }),
        }
    }
    
    // ========== Tool Dispatch ==========
    
    pub async fn call(&self, call: &ToolCall) -> CallToolResult {
        let result = match call.name.as_str() {
            // Document management
            "phext_load" => self.handle_load(&call.arguments).await,
            "phext_create" => self.handle_create(&call.arguments).await,
            "phext_unload" => self.handle_unload(&call.arguments).await,
            "phext_save" => self.handle_save(&call.arguments).await,
            "phext_list" => self.handle_list(&call.arguments).await,
            "phext_status" => self.handle_status(&call.arguments).await,
            "phext_set_default" => self.handle_set_default(&call.arguments).await,
            
            // CRUD
            "phext_select" => self.handle_select(&call.arguments).await,
            "phext_insert" => self.handle_insert(&call.arguments).await,
            "phext_update" => self.handle_update(&call.arguments).await,
            "phext_delete" => self.handle_delete(&call.arguments).await,
            
            // Bulk
            "phext_bulk_select" => self.handle_bulk_select(&call.arguments).await,
            "phext_bulk_insert" => self.handle_bulk_insert(&call.arguments).await,
            "phext_bulk_update" => self.handle_bulk_update(&call.arguments).await,
            "phext_bulk_delete" => self.handle_bulk_delete(&call.arguments).await,
            
            // Query
            "phext_toc" => self.handle_toc(&call.arguments).await,
            "phext_delta" => self.handle_delta(&call.arguments).await,
            "phext_get" => self.handle_get(&call.arguments).await,
            "phext_search" => self.handle_search(&call.arguments).await,
            
            // Navigation
            "phext_navigate" => self.handle_navigate(&call.arguments).await,
            "phext_coord_info" => self.handle_coord_info(&call.arguments).await,
            
            _ => Err(format!("Unknown tool: {}", call.name)),
        };
        
        match result {
            Ok(content) => CallToolResult {
                content: vec![Content::text(content)],
                is_error: Some(false),
            },
            Err(e) => CallToolResult {
                content: vec![Content::text(format!("Error: {}", e))],
                is_error: Some(true),
            },
        }
    }
    
    // ========== Handler Implementations ==========
    
    async fn handle_load(&self, args: &Value) -> Result<String, String> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'path' argument")?;
        
        let name = args.get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                PathBuf::from(path)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "default".to_string())
            });
        
        self.store.load(&name, &PathBuf::from(path))
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "name": name,
            "path": path
        }).to_string())
    }
    
    async fn handle_create(&self, args: &Value) -> Result<String, String> {
        let name = args.get("name")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'name' argument")?;
        
        let content = args.get("content")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        
        if content.is_empty() {
            self.store.create(name).map_err(|e| e.to_string())?;
        } else {
            self.store.load_content(name, content.to_string())
                .map_err(|e| e.to_string())?;
        }
        
        Ok(json!({
            "success": true,
            "name": name
        }).to_string())
    }
    
    async fn handle_unload(&self, args: &Value) -> Result<String, String> {
        let name = args.get("name")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'name' argument")?;
        
        let existed = self.store.unload(name).map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "unloaded": existed
        }).to_string())
    }
    
    async fn handle_save(&self, args: &Value) -> Result<String, String> {
        let name = args.get("phext").or(args.get("name"))
            .and_then(|v| v.as_str());
        let path = args.get("path").and_then(|v| v.as_str());
        
        if let Some(p) = path {
            self.store.save_as(name, &PathBuf::from(p))
                .map_err(|e| e.to_string())?;
        } else {
            self.store.save(name).map_err(|e| e.to_string())?;
        }
        
        Ok(json!({ "success": true }).to_string())
    }
    
    async fn handle_list(&self, _args: &Value) -> Result<String, String> {
        let list = self.store.list().map_err(|e| e.to_string())?;
        let default = self.store.get_default().map_err(|e| e.to_string())?;
        
        Ok(json!({
            "phexts": list,
            "default": default
        }).to_string())
    }
    
    async fn handle_status(&self, _args: &Value) -> Result<String, String> {
        let status = self.store.status().map_err(|e| e.to_string())?;
        
        let entries: Vec<_> = status.into_iter().map(|(name, (scrolls, bytes, dirty))| {
            json!({
                "name": name,
                "scrolls": scrolls,
                "bytes": bytes,
                "dirty": dirty
            })
        }).collect();
        
        Ok(json!({ "status": entries }).to_string())
    }
    
    async fn handle_set_default(&self, args: &Value) -> Result<String, String> {
        let name = args.get("name")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'name' argument")?;
        
        self.store.set_default(name).map_err(|e| e.to_string())?;
        
        Ok(json!({ "success": true, "default": name }).to_string())
    }
    
    async fn handle_select(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let entry = self.store.select(phext, coord).map_err(|e| e.to_string())?;
        
        match entry {
            Some(e) => Ok(json!({
                "coordinate": coord,
                "content": e.content,
                "checksum": format!("{:016x}", e.checksum),
                "bytes": e.byte_length
            }).to_string()),
            None => Ok(json!({
                "coordinate": coord,
                "content": null,
                "found": false
            }).to_string()),
        }
    }
    
    async fn handle_insert(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        let content = args.get("content")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'content' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        self.store.insert(phext, coord, content).map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "coordinate": coord,
            "operation": "insert"
        }).to_string())
    }
    
    async fn handle_update(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        let content = args.get("content")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'content' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        self.store.update(phext, coord, content).map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "coordinate": coord,
            "operation": "update"
        }).to_string())
    }
    
    async fn handle_delete(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let deleted = self.store.delete(phext, coord).map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "coordinate": coord,
            "deleted": deleted
        }).to_string())
    }
    
    async fn handle_bulk_select(&self, args: &Value) -> Result<String, String> {
        let coords = args.get("coordinates")
            .and_then(|v| v.as_array())
            .ok_or("Missing 'coordinates' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let mut results = vec![];
        for coord in coords {
            if let Some(c) = coord.as_str() {
                let entry = self.store.select(phext, c).map_err(|e| e.to_string())?;
                results.push(json!({
                    "coordinate": c,
                    "content": entry.map(|e| e.content),
                }));
            }
        }
        
        Ok(json!({ "results": results }).to_string())
    }
    
    async fn handle_bulk_insert(&self, args: &Value) -> Result<String, String> {
        let entries = args.get("entries")
            .and_then(|v| v.as_array())
            .ok_or("Missing 'entries' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let mut count = 0;
        for entry in entries {
            if let (Some(coord), Some(content)) = (
                entry.get("coordinate").and_then(|v| v.as_str()),
                entry.get("content").and_then(|v| v.as_str())
            ) {
                self.store.insert(phext, coord, content).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
        
        Ok(json!({ "success": true, "inserted": count }).to_string())
    }
    
    async fn handle_bulk_update(&self, args: &Value) -> Result<String, String> {
        let entries = args.get("entries")
            .and_then(|v| v.as_array())
            .ok_or("Missing 'entries' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let mut count = 0;
        for entry in entries {
            if let (Some(coord), Some(content)) = (
                entry.get("coordinate").and_then(|v| v.as_str()),
                entry.get("content").and_then(|v| v.as_str())
            ) {
                self.store.update(phext, coord, content).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
        
        Ok(json!({ "success": true, "updated": count }).to_string())
    }
    
    async fn handle_bulk_delete(&self, args: &Value) -> Result<String, String> {
        let coords = args.get("coordinates")
            .and_then(|v| v.as_array())
            .ok_or("Missing 'coordinates' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let mut count = 0;
        for coord in coords {
            if let Some(c) = coord.as_str() {
                if self.store.delete(phext, c).map_err(|e| e.to_string())? {
                    count += 1;
                }
            }
        }
        
        Ok(json!({ "success": true, "deleted": count }).to_string())
    }
    
    async fn handle_toc(&self, args: &Value) -> Result<String, String> {
        let phext = args.get("phext").and_then(|v| v.as_str());
        let toc = self.store.toc(phext).map_err(|e| e.to_string())?;
        
        let entries: Vec<_> = toc.into_iter().map(|(coord, size, checksum)| {
            json!({
                "coordinate": coord,
                "bytes": size,
                "checksum": format!("{:016x}", checksum)
            })
        }).collect();
        
        Ok(json!({
            "count": entries.len(),
            "entries": entries
        }).to_string())
    }
    
    async fn handle_delta(&self, args: &Value) -> Result<String, String> {
        let phext = args.get("phext").and_then(|v| v.as_str());
        let delta = self.store.delta(phext).map_err(|e| e.to_string())?;
        
        let checksums: std::collections::HashMap<String, String> = delta.into_iter()
            .map(|(k, v)| (k, format!("{:016x}", v)))
            .collect();
        
        Ok(json!({ "checksums": checksums }).to_string())
    }
    
    async fn handle_get(&self, args: &Value) -> Result<String, String> {
        let phext = args.get("phext").and_then(|v| v.as_str());
        let content = self.store.get(phext).map_err(|e| e.to_string())?;
        
        Ok(json!({
            "content": content,
            "bytes": content.len()
        }).to_string())
    }
    
    async fn handle_search(&self, args: &Value) -> Result<String, String> {
        let query = args.get("query")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'query' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        let case_sensitive = args.get("case_sensitive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        
        let toc = self.store.toc(phext).map_err(|e| e.to_string())?;
        let mut matches = vec![];
        
        let search_query = if case_sensitive { query.to_string() } else { query.to_lowercase() };
        
        for (coord, _, _) in toc {
            if let Some(entry) = self.store.select(phext, &coord).map_err(|e| e.to_string())? {
                let content = if case_sensitive { 
                    entry.content.clone() 
                } else { 
                    entry.content.to_lowercase() 
                };
                
                if content.contains(&search_query) {
                    // Find match positions
                    let positions: Vec<usize> = content.match_indices(&search_query)
                        .map(|(i, _)| i)
                        .collect();
                    
                    matches.push(json!({
                        "coordinate": coord,
                        "matches": positions.len(),
                        "positions": positions
                    }));
                }
            }
        }
        
        Ok(json!({
            "query": query,
            "total_matches": matches.len(),
            "results": matches
        }).to_string())
    }
    
    async fn handle_navigate(&self, args: &Value) -> Result<String, String> {
        use libphext::phext::{self, Coordinate};
        
        let from = args.get("from")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'from' argument")?;
        let direction = args.get("direction")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'direction' argument")?;
        let steps = args.get("steps")
            .and_then(|v| v.as_i64())
            .unwrap_or(1) as i32;
        
        let mut coord = phext::to_coordinate(from);
        
        // Apply navigation based on direction
        // Phext coordinate structure: LB.SF.SR/CO.VO.BK/CH.SE.SC
        // (Library.Shelf.Series / Collection.Volume.Book / Chapter.Section.Scroll)
        for _ in 0..steps.abs() {
            let delta = if steps > 0 { 1i8 } else { -1i8 };
            
            match direction {
                // Scroll-level (innermost)
                "right" | "next_scroll" => {
                    coord.scroll = (coord.scroll as i16 + delta as i16).max(1) as u8;
                },
                "left" | "prev_scroll" => {
                    coord.scroll = (coord.scroll as i16 - delta as i16).max(1) as u8;
                },
                
                // Section level
                "down" | "next_section" => {
                    coord.section = (coord.section as i16 + delta as i16).max(1) as u8;
                },
                "up" | "prev_section" => {
                    coord.section = (coord.section as i16 - delta as i16).max(1) as u8;
                },
                
                // Chapter level
                "next_chapter" => {
                    coord.chapter = (coord.chapter as i16 + delta as i16).max(1) as u8;
                },
                "prev_chapter" => {
                    coord.chapter = (coord.chapter as i16 - delta as i16).max(1) as u8;
                },
                
                // Book level
                "forward" | "next_book" => {
                    coord.book = (coord.book as i16 + delta as i16).max(1) as u8;
                },
                "back" | "prev_book" => {
                    coord.book = (coord.book as i16 - delta as i16).max(1) as u8;
                },
                
                _ => return Err(format!("Unknown direction: {}", direction)),
            }
        }
        
        let result = phext::to_coordinate_string(&coord);
        
        Ok(json!({
            "from": from,
            "direction": direction,
            "steps": steps,
            "result": result
        }).to_string())
    }
    
    async fn handle_coord_info(&self, args: &Value) -> Result<String, String> {
        use libphext::phext;
        
        let coord_str = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        
        let coord = phext::to_coordinate(coord_str);
        let normalized = phext::to_coordinate_string(&coord);
        
        Ok(json!({
            "input": coord_str,
            "normalized": normalized,
            "components": {
                "library": coord.library,
                "shelf": coord.shelf,
                "series": coord.series,
                "collection": coord.collection,
                "volume": coord.volume,
                "book": coord.book,
                "chapter": coord.chapter,
                "section": coord.section,
                "scroll": coord.scroll
            },
            "dimensions": {
                "outer": format!("{}.{}.{}", coord.library, coord.shelf, coord.series),
                "middle": format!("{}.{}.{}", coord.collection, coord.volume, coord.book),
                "inner": format!("{}.{}.{}", coord.chapter, coord.section, coord.scroll)
            }
        }).to_string())
    }
}
