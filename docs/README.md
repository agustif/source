# source - AI-Ready Documentation Fetcher

A minimal CLI tool to fetch and convert documentation for AI consumption.

## Overview

`source` fetches resources from a manifest file and converts HTML to Markdown for optimal AI agent consumption. No bloat, no unnecessary features - just fetch and convert.

## Binary Size

- **Optimized**: 4.1MB (stripped, LTO, size optimization)
- **Platform**: macOS ARM64 (Apple Silicon)
- **Zero runtime dependencies**

## Features

- Fetch HTTP resources with automatic retries
- Clone Git repositories (shallow clone support)
- Convert HTML to Markdown automatically
- Parallel fetching with configurable concurrency
- JSON-based cache (no SQLite)
- Progress bar with indicatif

## Installation

### Build from Source

```bash
git clone https://github.com/agustif/source
cd source
cargo build --release
```

The binary will be at `target/release/source`.

### Install to PATH

```bash
cp target/release/source ~/.local/bin/
```

## Quick Start

1. Create a `Sources` manifest:

```toml
[[resources]]
url = "https://example.com/docs"
output = "./docs/example"
description = "Example docs"
```

2. Fetch resources:

```bash
source get
```

3. Resources are fetched and HTML files are converted to Markdown.

## Commands

| Command | Description |
|---------|-------------|
| `source get [file]` | Fetch all resources from manifest |
| `source list` | List cached resources |
| `source clear` | Clear the cache |

## Get Command Options

```
source get [SOURCES_FILE] [OPTIONS]

Arguments:
  [SOURCES_FILE]  Path to manifest file [default: Sources]

Options:
  -p, --parallel <N>    Parallel fetches [default: 4]
  -f, --force           Overwrite existing files
      --dry-run         Show what would be fetched
      --cache-dir <DIR> Cache directory [default: .source-cache]
```

## Why No Serve Command?

The `serve` command was intentionally removed. AI agents can read files directly from disk - an HTTP server adds unnecessary complexity and dependencies. Keep it simple.

## Why Rust?

- **Small binary**: 4.1MB optimized
- **Zero runtime deps**: Single static binary
- **Fast**: Native performance
- **Reliable**: Memory safety guarantees

## License

MIT
