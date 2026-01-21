# Phext MCP Server 🌌

A Model Context Protocol (MCP) server providing SQ-style database access to [libphext-rs](https://github.com/wbic16/libphext-rs) - enabling LLMs to navigate and manipulate 11-dimensional phext documents.

## Overview

Phext MCP bridges the gap between Large Language Models and phext's hierarchical text space. It exposes phext operations through the standardized MCP interface, allowing any MCP-compatible host (like [mcphost](https://github.com/mark3labs/mcphost), Claude Desktop, etc.) to:

- **Load** phext documents into memory
- **Navigate** the 11-dimensional coordinate space
- **Query** content using SQ-style operations (SELECT, INSERT, UPDATE, DELETE)
- **Search** across all coordinates
- **Verify** integrity with hierarchical checksums

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        MCP Host (mcphost, Claude, etc.)         │
└─────────────────────────────────────────────────────────────────┘
                                    │
                              stdio (JSON-RPC)
                                    │
┌─────────────────────────────────────────────────────────────────┐
│                         Phext MCP Server                        │
├─────────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────────┐  ┌──────────────────────┐ │
│  │ MCP Server  │  │   PhextTools    │  │    PhextStore        │ │
│  │ (JSON-RPC)  │─▶│ (SQ Interface)  │─▶│ (HashMap<Coord,Txt>) │ │
│  └─────────────┘  └─────────────────┘  └──────────────────────┘ │
└─────────────────────────────────────────────────────────────────┘
                                    │
                              libphext-rs
                                    │
                         ┌──────────────────┐
                         │  Phext Files     │
                         │  (11D Text)      │
                         └──────────────────┘
```

## Installation

### From Source

```bash
git clone https://github.com/wbic16/phext-mcp
cd phext-mcp
cargo build --release
```

### From Crates.io (when published)

```bash
cargo install phext-mcp
```

## Configuration

### mcphost Configuration

Add to your `~/.mcphost.yml`:

```yaml
mcpServers:
  phext:
    type: "local"
    command: ["phext-mcp"]
```

Or with a custom path:

```yaml
mcpServers:
  phext:
    type: "local"
    command: ["/path/to/phext-mcp"]
    environment:
      RUST_LOG: "info"
```

### Claude Desktop Configuration

Add to your Claude Desktop config:

```json
{
  "mcpServers": {
    "phext": {
      "command": "phext-mcp",
      "args": []
    }
  }
}
```

## Available Tools

### Document Management

| Tool | Description |
|------|-------------|
| `phext_load` | Load a phext file from disk into memory |
| `phext_create` | Create a new empty phext in memory |
| `phext_unload` | Unload a phext from memory |
| `phext_save` | Save a phext to disk |
| `phext_list` | List all loaded phexts |
| `phext_status` | Get memory status (scroll count, size, dirty flag) |
| `phext_set_default` | Set the default phext for operations |

### SQ-Style CRUD Operations

| Tool | Description |
|------|-------------|
| `phext_select` | Fetch content at a coordinate |
| `phext_insert` | Append content to a coordinate |
| `phext_update` | Replace content at a coordinate |
| `phext_delete` | Remove content at a coordinate |

### Bulk Operations

| Tool | Description |
|------|-------------|
| `phext_bulk_select` | Fetch multiple coordinates at once |
| `phext_bulk_insert` | Insert at multiple coordinates atomically |
| `phext_bulk_update` | Update multiple coordinates atomically |
| `phext_bulk_delete` | Delete multiple coordinates |

### Query & Navigation

| Tool | Description |
|------|-------------|
| `phext_toc` | Get table of contents (all coordinates with metadata) |
| `phext_delta` | Get hierarchical checksum map |
| `phext_get` | Retrieve complete raw phext content |
| `phext_search` | Search for content across all coordinates |
| `phext_navigate` | Navigate from a coordinate in a direction |
| `phext_coord_info` | Get detailed coordinate breakdown |

## Phext Coordinate System

Phext uses an 11-dimensional coordinate system encoded as:

```
LB.SF.SR / CO.VO.BK / CH.SE.SC
```

Where:
- **LB** = Library (outermost dimension)
- **SF** = Shelf
- **SR** = Series
- **CO** = Collection
- **VO** = Volume
- **BK** = Book
- **CH** = Chapter
- **SE** = Section
- **SC** = Scroll (innermost dimension)

### Example Coordinates

| Coordinate | Description |
|------------|-------------|
| `1.1.1/1.1.1/1.1.1` | Origin point |
| `2.1.1/1.1.1/1.1.1` | Second library |
| `1.1.1/1.1.2/1.1.1` | Second book in first collection |
| `1.1.1/1.1.1/1.2.3` | First library, first book, section 2, scroll 3 |

## Usage Examples

### With mcphost CLI

```bash
# Start interactive session
mcphost

# Load a phext
> Load my choose-your-own-adventure.phext file

# Navigate content
> Show me the table of contents for the loaded phext

# Search
> Search for "consciousness" across all coordinates

# Insert new content
> Insert "This is a new thought" at coordinate 2.1.1/1.1.1/1.1.1
```

### Programmatic Example (Python MCP Client)

```python
import json
import subprocess

# Start the MCP server
proc = subprocess.Popen(
    ["phext-mcp"],
    stdin=subprocess.PIPE,
    stdout=subprocess.PIPE,
    text=True
)

# Initialize
proc.stdin.write(json.dumps({
    "jsonrpc": "2.0",
    "id": 1,
    "method": "initialize",
    "params": {"capabilities": {}}
}) + "\n")
proc.stdin.flush()

# Load a phext
proc.stdin.write(json.dumps({
    "jsonrpc": "2.0",
    "id": 2,
    "method": "tools/call",
    "params": {
        "name": "phext_load",
        "arguments": {
            "path": "/path/to/document.phext",
            "name": "mydoc"
        }
    }
}) + "\n")
proc.stdin.flush()

# Select content
proc.stdin.write(json.dumps({
    "jsonrpc": "2.0",
    "id": 3,
    "method": "tools/call",
    "params": {
        "name": "phext_select",
        "arguments": {
            "coordinate": "1.1.1/1.1.1/1.1.1",
            "phext": "mydoc"
        }
    }
}) + "\n")
proc.stdin.flush()
```

## Development

### Running Tests

```bash
cargo test
```

### Debug Logging

```bash
RUST_LOG=debug phext-mcp
```

### Building for Release

```bash
cargo build --release
```

## Comparison with SQ

This MCP server provides similar functionality to the [SQ database](https://lib.rs/crates/sq), but through the MCP protocol:

| SQ API | Phext MCP Tool |
|--------|----------------|
| `/api/v2/load` | `phext_load` |
| `/api/v2/select` | `phext_select` |
| `/api/v2/insert` | `phext_insert` |
| `/api/v2/update` | `phext_update` |
| `/api/v2/delete` | `phext_delete` |
| `/api/v2/toc` | `phext_toc` |
| `/api/v2/delta` | `phext_delta` |
| `/api/v2/get` | `phext_get` |

## License

MIT License - see [LICENSE](LICENSE)

## Related Projects

- [libphext-rs](https://github.com/wbic16/libphext-rs) - The Rust implementation of libphext
- [phext-shell](https://github.com/wbic16/phext-shell) - CLI shell for phext navigation
- [SQ](https://lib.rs/crates/sq) - REST API and daemon for phext
- [mcphost](https://github.com/mark3labs/mcphost) - MCP host CLI for LLM interaction
- [phext.io](https://phext.io/) - Phext headquarters

## Contributing

Contributions welcome! Please read the contribution guidelines and submit PRs.

---

*Building the Exocortex of 2130, one coordinate at a time.* 🦙
