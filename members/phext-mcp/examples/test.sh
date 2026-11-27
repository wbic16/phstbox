#!/bin/bash
# Test script for phext-mcp server
# Sends JSON-RPC requests and displays responses

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SERVER="cargo run --manifest-path $SCRIPT_DIR/../Cargo.toml --release --"

echo "=== Phext MCP Server Test ==="
echo ""

# Create a temporary file for communication
TMPFILE=$(mktemp)
trap "rm -f $TMPFILE" EXIT

# Function to send a request and get response
send_request() {
    local request="$1"
    local desc="$2"
    
    echo ">>> $desc"
    echo "$request" | $SERVER 2>/dev/null | head -1
    echo ""
}

# Build first
echo "Building phext-mcp..."
cargo build --manifest-path "$SCRIPT_DIR/../Cargo.toml" --release 2>/dev/null
echo "Build complete."
echo ""

# Test initialize
send_request '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}' \
    "Initialize"

# Test tools/list
send_request '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
    "List Tools"

# Test phext_create
send_request '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"phext_create","arguments":{"name":"test"}}}' \
    "Create Phext"

# Test phext_insert
send_request '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"phext_insert","arguments":{"coordinate":"1.1.1/1.1.1/1.1.1","content":"Hello from phext-mcp!","phext":"test"}}}' \
    "Insert Content"

# Test phext_select
send_request '{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"phext_select","arguments":{"coordinate":"1.1.1/1.1.1/1.1.1","phext":"test"}}}' \
    "Select Content"

# Test phext_toc
send_request '{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"phext_toc","arguments":{"phext":"test"}}}' \
    "Table of Contents"

# Test phext_status
send_request '{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"phext_status","arguments":{}}}' \
    "Memory Status"

# Test phext_coord_info
send_request '{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"phext_coord_info","arguments":{"coordinate":"2.3.4/5.6.7/8.9.10"}}}' \
    "Coordinate Info"

# Test phext_navigate
send_request '{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"phext_navigate","arguments":{"from":"1.1.1/1.1.1/1.1.1","direction":"next_book","steps":2}}}' \
    "Navigate"

echo "=== All tests completed ==="
