#!/usr/bin/env -S mcphost script
---
# Phext Exploration Script
# Usage: mcphost script explore-phext.sh --args:path /path/to/file.phext

mcpServers:
  phext:
    type: "local"
    command: ["phext-mcp"]
    environment:
      RUST_LOG: "warn"

model: "anthropic:claude-sonnet-4-20250514"
max-tokens: 8192
---

I need you to explore a phext document for me. Here's what I want you to do:

1. First, load the phext file from: ${path:-./example.phext}
   Name it "${name:-exploration}"

2. Get the table of contents to understand the structure

3. Select content from the origin coordinate (1.1.1/1.1.1/1.1.1) and summarize what you find

4. Search for any mentions of "${search_term:-consciousness}" and report the coordinates where it appears

5. Navigate from the origin in different directions to explore the structure

6. Provide a comprehensive summary of:
   - The overall structure (how many scrolls, books, chapters, etc.)
   - The main themes or content you discovered
   - Interesting coordinates worth exploring further

Please be thorough but concise in your exploration.
