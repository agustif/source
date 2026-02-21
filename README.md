# Source - AI-Ready Documentation Fetcher

A fast, simple CLI to fetch and serve AI-ready documentation.

## Install

```bash
cd ~/source
cargo build --release
./target/release/source --help
```

## Quick Start

```bash
# Create a Sources manifest
cat > Sources << 'EOF'
[[resources]]
url = "https://bun.sh/docs"
output = "./docs/bun"
description = "Bun runtime docs"

[[resources]]
url = "https://github.com/oven-sh/bun"
output = "./repos/bun"
type = "git"
depth = 1
EOF

# Fetch all resources
./target/release/source get

# Serve via HTTP
./target/release/source serve ./docs
```

## Commands

```
source get [file]        Fetch resources from manifest
source serve [dir]       Serve resources via HTTP
source list              List cached resources
source clear             Clear cache
```

## Sources Manifest

```toml
# Sources - TOML manifest format

[[resources]]
# HTTP fetch with markdown conversion
url = "https://example.com/docs"
output = "./docs/example"
convert = "markdown"      # or "raw"
description = "Example docs"

[[resources]]
# Git clone
url = "https://github.com/user/repo"
output = "./repos/repo"
type = "git"
depth = 1                 # shallow clone
branch = "main"           # specific branch

[[resources]]
# Single file
url = "https://raw.githubusercontent.com/user/repo/main/README.md"
output = "./docs/readme.md"
```

## Options

```
source get
  -p, --parallel <n>     Parallel fetches (default: 4)
  -f, --force            Overwrite existing
      --dry-run          Show what would be fetched
```

## License

MIT
