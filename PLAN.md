# PLAN.md - source

## Overview

`source` is a CLI tool that fetches and serves AI-ready documentation. It converts web resources to markdown for optimal AI agent consumption.

## Architecture

```
source/
├── src/
│   ├── main.rs       # CLI entry point (clap)
│   ├── config.rs     # Sources manifest parsing (TOML)
│   ├── fetch.rs      # HTTP/Git fetching (reqwest, git CLI)
│   ├── convert.rs    # HTML → Markdown conversion
│   ├── serve.rs      # Local HTTP server
│   └── cache.rs      # JSON-based cache (no SQLite)
├── Cargo.toml        # Dependencies
├── Sources           # Default manifest example
├── PLAN.md           # This file
└── TASKS.md          # Implementation tasks
```

## Features

### Core Features
- [ ] Parse `Sources` manifest (TOML format)
- [ ] Fetch HTTP resources with retries
- [ ] Clone Git repositories (shallow)
- [ ] Convert HTML to Markdown
- [ ] Serve resources via HTTP
- [ ] Cache fetched resources (JSON)

### CLI Commands
- `source get [file]` - Fetch all resources
- `source serve [dir]` - Serve via HTTP
- `source list` - List cached resources
- `source clear` - Clear cache

## Data Flow

```
Sources (TOML)
     │
     ▼
  parse_file()
     │
     ▼
┌─────────────────────────────────────┐
│  For each resource (parallel):      │
│    1. Check cache                   │
│    2. Fetch (HTTP or Git)           │
│    3. Convert to Markdown           │
│    4. Update cache                  │
└─────────────────────────────────────┘
     │
     ▼
  .source-cache/cache.json
  ./docs/...
  ./repos/...
```

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| clap | 4.5 | CLI framework |
| tokio | 1 | Async runtime |
| reqwest | 0.13 | HTTP client |
| scraper | 0.25 | HTML parsing |
| serde | 1 | Serialization |
| toml | 1 | Config parsing |
| anyhow | 1 | Error handling |
| tracing | 0.1 | Logging |
| indicatif | 0.18 | Progress bars |

## Future Enhancements

- [ ] Better HTML → Markdown (use html2md crate or custom)
- [ ] Parallel git clones
- [ ] Checksum verification
- [ ] Watch mode (re-fetch on change)
- [ ] AI-specific optimizations (token counting, chunking)
