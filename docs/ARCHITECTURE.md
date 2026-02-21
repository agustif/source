# Architecture

## Overview

```
source/
├── src/
│   ├── main.rs       # CLI entry point (clap)
│   ├── config.rs     # Sources manifest parsing (toml)
│   ├── fetch.rs      # HTTP/Git fetching (reqwest, git CLI)
│   ├── convert.rs    # HTML → Markdown (scraper, regex)
│   └── cache.rs      # JSON cache (serde_json)
├── Cargo.toml        # Dependencies
└── Sources           # Default manifest
```

## Module Responsibilities

### main.rs

- CLI argument parsing with `clap`
- Command routing to modules
- Minimal, no logic

### config.rs

- Parse TOML manifest files
- Define `SourceConfig` and `Resource` structs
- Auto-discovery of Sources files

### fetch.rs

- Parallel resource fetching with `tokio`
- HTTP: `reqwest` with retries
- Git: `git` CLI with depth/branch options
- Progress reporting with `indicatif`
- Cache updates after fetch

### convert.rs

- HTML to Markdown conversion
- Uses `scraper` for HTML parsing
- Uses `regex` for element replacement
- **Only converts HTML files**

### cache.rs

- JSON-based cache storage
- Track fetched resources
- No SQLite (intentional design choice)

## Data Flow

```
Sources (TOML)
     │
     ▼
  config::parse_file()
     │
     ▼
┌─────────────────────────────────────────┐
│  fetch::run()                           │
│    │                                    │
│    ├─► For each resource (parallel):    │
│    │     │                              │
│    │     ├─► Check cache                │
│    │     ├─► HTTP fetch OR git clone    │
│    │     ├─► convert::to_markdown()     │
│    │     └─► Update cache               │
│    │                                    │
│    └─► Report results                   │
└─────────────────────────────────────────┘
     │
     ▼
  .source-cache/cache.json
  ./docs/...
  ./repos/...
```

## Dependencies

| Crate | Version | Purpose | Size Impact |
|-------|---------|---------|-------------|
| clap | 4.5 | CLI framework | Medium |
| tokio | 1 | Async runtime | Medium |
| reqwest | 0.13 | HTTP client | Medium |
| scraper | 0.25 | HTML parsing | Small |
| serde | 1 | Serialization | Small |
| toml | 1 | Config parsing | Tiny |
| anyhow | 1 | Error handling | Tiny |
| regex | 1 | Pattern matching | Small |
| indicatif | 0.18 | Progress bars | Tiny |
| chrono | 0.4 | Timestamps | Tiny |
| serde_json | 1 | JSON cache | Tiny |

**Total binary size: 4.1MB**

## Design Decisions

### Why No SQLite?

- **Simplicity**: JSON is human-readable and debuggable
- **No deps**: No additional native libraries
- **Portability**: JSON works everywhere
- **Adequate**: Cache is small, JSON is fast enough

### Why Remove `serve`?

- **Bloat**: Added unnecessary dependencies
- **Redundant**: AI agents can read files directly
- **Complexity**: HTTP server adds failure modes
- **Scope**: Keep tool focused on fetching

### Why Call `git` CLI Instead of `git2` Crate?

- **Simplicity**: No native library deps
- **Reliability**: Uses user's git config/credentials
- **Features**: Full git feature set available
- **Size**: Smaller binary

### Why Only HTML → Markdown?

- **Focused**: AI agents need markdown, not wrapped JSON
- **Explicit**: Other formats stay as-is
- **Simple**: Clear conversion rules

## Error Handling

- `anyhow` for error propagation
- Retries for HTTP failures (3 attempts)
- Graceful degradation on errors
- Continue on partial failures

## Performance

- Parallel fetching with semaphore (default: 4)
- Connection pooling via `reqwest`
- Shallow git clones by default
- Minimal memory footprint
