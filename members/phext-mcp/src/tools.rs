//! MCP Tools - SQ-style interface for phext operations
//!
//! This module defines all the MCP tools that expose phext operations
//! following the SQ database-style API.

use std::sync::Arc;

use crate::server::rmcp::model::{CallToolResult, Content, Tool, ToolCall};
use serde_json::{json, Value};

use crate::store::PhextStore;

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
            description: Some("Create a new phext in memory.".to_string()),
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
                    "phext": {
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
            description: Some("Get status of a loaded phext including scroll count, byte size, and checksum.".to_string()),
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
    
    // ========== SQ-Style CRUD Tools ==========
    
    fn tool_select(&self) -> Tool {
        Tool {
            name: "phext_select".to_string(),
            description: Some("SELECT: Fetch content at a coordinate.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "coordinate": {
                        "type": "string",
                        "description": "Phext coordinate (e.g., '1.1.1/1.1.1/1.1.1')"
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
            description: Some("TOC: Get table of contents showing all coordinates with content previews.".to_string()),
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
            description: Some("GET: Retrieve complete raw phext content.".to_string()),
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
            description: Some("Search for content across all coordinates.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query"
                    },
                    "case_sensitive": {
                        "type": "boolean",
                        "description": "Case-sensitive search (default: false)"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["query"]
            }),
        }
    }
    
    fn tool_navigate(&self) -> Tool {
        Tool {
            name: "phext_navigate".to_string(),
            description: Some("Navigate from a coordinate in a given direction.".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "from": {
                        "type": "string",
                        "description": "Starting coordinate"
                    },
                    "direction": {
                        "type": "string",
                        "enum": [
                            "right", "left", "up", "down", "forward", "back",
                            "next_scroll", "prev_scroll",
                            "next_section", "prev_section",
                            "next_chapter", "prev_chapter",
                            "next_book", "prev_book",
                            "next_volume", "prev_volume",
                            "next_collection", "prev_collection",
                            "next_series", "prev_series",
                            "next_shelf", "prev_shelf",
                            "next_library", "prev_library"
                        ],
                        "description": "Navigation direction"
                    },
                    "steps": {
                        "type": "integer",
                        "description": "Number of steps (default: 1)"
                    },
                    "phext": {
                        "type": "string",
                        "description": "Name of the phext (uses default if not specified)"
                    }
                },
                "required": ["from", "direction"]
            }),
        }
    }
    
    fn tool_coord_info(&self) -> Tool {
        Tool {
            name: "phext_coord_info".to_string(),
            description: Some("Get detailed breakdown of a coordinate's components.".to_string()),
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
    
    // ========== Tool Call Handler ==========
    
    pub async fn call(&self, call: &ToolCall) -> CallToolResult {
        let result = match call.name.as_str() {
            // Document management
            "phext_load" => self.handle_load(&call.arguments),
            "phext_create" => self.handle_create(&call.arguments),
            "phext_unload" => self.handle_unload(&call.arguments),
            "phext_save" => self.handle_save(&call.arguments),
            "phext_list" => self.handle_list(&call.arguments),
            "phext_status" => self.handle_status(&call.arguments),
            "phext_set_default" => self.handle_set_default(&call.arguments),
            
            // CRUD
            "phext_select" => self.handle_select(&call.arguments),
            "phext_insert" => self.handle_insert(&call.arguments),
            "phext_update" => self.handle_update(&call.arguments),
            "phext_delete" => self.handle_delete(&call.arguments),
            
            // Bulk
            "phext_bulk_select" => self.handle_bulk_select(&call.arguments),
            "phext_bulk_insert" => self.handle_bulk_insert(&call.arguments),
            "phext_bulk_update" => self.handle_bulk_update(&call.arguments),
            "phext_bulk_delete" => self.handle_bulk_delete(&call.arguments),
            
            // Query
            "phext_toc" => self.handle_toc(&call.arguments),
            "phext_delta" => self.handle_delta(&call.arguments),
            "phext_get" => self.handle_get(&call.arguments),
            "phext_search" => self.handle_search(&call.arguments),
            
            // Navigation
            "phext_navigate" => self.handle_navigate(&call.arguments),
            "phext_coord_info" => self.handle_coord_info(&call.arguments),
            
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
    
    fn handle_load(&self, args: &Value) -> Result<String, String> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'path' argument")?;
        
        let name = args.get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        let result = self.store.load(path, name)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result,
            "path": path
        }).to_string())
    }
    
    fn handle_create(&self, args: &Value) -> Result<String, String> {
        let name = args.get("name")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'name' argument")?;
        
        let content = args.get("content")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        
        let result = self.store.create(name, content)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result,
            "name": name
        }).to_string())
    }
    
    fn handle_unload(&self, args: &Value) -> Result<String, String> {
        let name = args.get("name")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'name' argument")?;
        
        let result = self.store.unload(name)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result
        }).to_string())
    }
    
    fn handle_save(&self, args: &Value) -> Result<String, String> {
        let phext = args.get("phext").and_then(|v| v.as_str());
        let path = args.get("path").and_then(|v| v.as_str());
        
        let result = self.store.save(phext, path)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result
        }).to_string())
    }
    
    fn handle_list(&self, _args: &Value) -> Result<String, String> {
        let list = self.store.list().map_err(|e| e.to_string())?;
        let default = self.store.get_default().map_err(|e| e.to_string())?;
        
        Ok(json!({
            "phexts": list,
            "default": default
        }).to_string())
    }
    
    fn handle_status(&self, args: &Value) -> Result<String, String> {
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let (name, scrolls, bytes, dirty, checksum) = self.store.status(phext)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "name": name,
            "scrolls": scrolls,
            "bytes": bytes,
            "dirty": dirty,
            "checksum": checksum
        }).to_string())
    }
    
    fn handle_set_default(&self, args: &Value) -> Result<String, String> {
        let name = args.get("name")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'name' argument")?;
        
        let result = self.store.set_default(name)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result
        }).to_string())
    }
    
    fn handle_select(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let content = self.store.select(phext, coord)
            .map_err(|e| e.to_string())?;
        
        match content {
            Some(text) => Ok(json!({
                "coordinate": coord,
                "content": text,
                "found": true
            }).to_string()),
            None => Ok(json!({
                "coordinate": coord,
                "content": null,
                "found": false
            }).to_string()),
        }
    }
    
    fn handle_insert(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        let content = args.get("content")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'content' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let result = self.store.insert(phext, coord, content)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result,
            "coordinate": coord
        }).to_string())
    }
    
    fn handle_update(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        let content = args.get("content")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'content' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let result = self.store.update(phext, coord, content)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result,
            "coordinate": coord
        }).to_string())
    }
    
    fn handle_delete(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let result = self.store.delete(phext, coord)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result,
            "coordinate": coord
        }).to_string())
    }
    
    fn handle_bulk_select(&self, args: &Value) -> Result<String, String> {
        let coords: Vec<String> = args.get("coordinates")
            .and_then(|v| v.as_array())
            .ok_or("Missing 'coordinates' argument")?
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let results = self.store.bulk_select(phext, &coords)
            .map_err(|e| e.to_string())?;
        
        let entries: Vec<Value> = results.into_iter()
            .map(|(coord, content)| {
                json!({
                    "coordinate": coord,
                    "content": content,
                    "found": content.is_some()
                })
            })
            .collect();
        
        Ok(json!({ "results": entries }).to_string())
    }
    
    fn handle_bulk_insert(&self, args: &Value) -> Result<String, String> {
        let entries: Vec<(String, String)> = args.get("entries")
            .and_then(|v| v.as_array())
            .ok_or("Missing 'entries' argument")?
            .iter()
            .filter_map(|e| {
                let coord = e.get("coordinate")?.as_str()?;
                let content = e.get("content")?.as_str()?;
                Some((coord.to_string(), content.to_string()))
            })
            .collect();
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let result = self.store.bulk_insert(phext, &entries)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result
        }).to_string())
    }
    
    fn handle_bulk_update(&self, args: &Value) -> Result<String, String> {
        let entries: Vec<(String, String)> = args.get("entries")
            .and_then(|v| v.as_array())
            .ok_or("Missing 'entries' argument")?
            .iter()
            .filter_map(|e| {
                let coord = e.get("coordinate")?.as_str()?;
                let content = e.get("content")?.as_str()?;
                Some((coord.to_string(), content.to_string()))
            })
            .collect();
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let result = self.store.bulk_update(phext, &entries)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result
        }).to_string())
    }
    
    fn handle_bulk_delete(&self, args: &Value) -> Result<String, String> {
        let coords: Vec<String> = args.get("coordinates")
            .and_then(|v| v.as_array())
            .ok_or("Missing 'coordinates' argument")?
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let result = self.store.bulk_delete(phext, &coords)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "success": true,
            "message": result
        }).to_string())
    }
    
    fn handle_toc(&self, args: &Value) -> Result<String, String> {
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let toc = self.store.toc(phext)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "toc": toc
        }).to_string())
    }
    
    fn handle_delta(&self, args: &Value) -> Result<String, String> {
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let checksums = self.store.delta(phext)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "checksums": checksums
        }).to_string())
    }
    
    fn handle_get(&self, args: &Value) -> Result<String, String> {
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let content = self.store.get(phext)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "content": content
        }).to_string())
    }
    
    fn handle_search(&self, args: &Value) -> Result<String, String> {
        let query = args.get("query")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'query' argument")?;
        let case_sensitive = args.get("case_sensitive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let results = self.store.search(phext, query, case_sensitive)
            .map_err(|e| e.to_string())?;
        
        let matches: Vec<Value> = results.into_iter()
            .map(|(coord, positions)| {
                json!({
                    "coordinate": coord,
                    "positions": positions,
                    "match_count": positions.len()
                })
            })
            .collect();
        
        Ok(json!({
            "query": query,
            "matches": matches,
            "total_matches": matches.len()
        }).to_string())
    }
    
    fn handle_navigate(&self, args: &Value) -> Result<String, String> {
        let from = args.get("from")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'from' argument")?;
        let direction = args.get("direction")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'direction' argument")?;
        let steps = args.get("steps")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as usize;
        let phext = args.get("phext").and_then(|v| v.as_str());
        
        let (new_coord, content) = self.store.navigate(phext, from, direction, steps)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "from": from,
            "to": new_coord,
            "direction": direction,
            "steps": steps,
            "content": content
        }).to_string())
    }
    
    fn handle_coord_info(&self, args: &Value) -> Result<String, String> {
        let coord = args.get("coordinate")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'coordinate' argument")?;
        
        let info = self.store.coord_info(coord)
            .map_err(|e| e.to_string())?;
        
        Ok(json!({
            "input": info.input,
            "normalized": info.normalized,
            "is_valid": info.is_valid,
            "components": {
                "outer": {
                    "library": info.library,
                    "shelf": info.shelf,
                    "series": info.series
                },
                "middle": {
                    "collection": info.collection,
                    "volume": info.volume,
                    "book": info.book
                },
                "inner": {
                    "chapter": info.chapter,
                    "section": info.section,
                    "scroll": info.scroll
                }
            }
        }).to_string())
    }
}
