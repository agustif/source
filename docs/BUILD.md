# Build & Development

## Requirements

- Rust 1.70+ (uses edition 2021)
- git (for cloning repos)
- just (optional, for DX commands)

## Quick Start

```bash
# Build release binary
just release

# Or with make
make release

# Or directly
cargo build --release
```

## Binary Size

| Build | Size | Notes |
|-------|------|-------|
| Release | 4.4MB | Optimized, stripped, fat LTO |

**Note:** UPX compression doesn't work on macOS arm64 - compressed binaries fail to execute.

## Build Commands

### Just (recommended)

```bash
just build         # Debug build
just release       # Release build
just clean         # Clean artifacts
just test          # Run tests
just install       # Install to ~/.local/bin
just bloat         # Analyze binary size
just lint          # Run clippy
just fmt           # Format code
just try           # Quick test run
just zip           # Create source zip
just release-check # Full release checklist
```

### Make

```bash
make build     # Debug build
make release   # Release build
make clean     # Clean artifacts
make test      # Run tests
make install   # Install to ~/.local/bin
make bloat     # Analyze binary size
```

## Build Optimizations

Cargo.toml release profile:

```toml
[profile.release]
opt-level = 3        # Max speed
lto = "fat"          # Aggressive link-time optimization
codegen-units = 1    # Better optimization
panic = "abort"      # Smaller panic handling
strip = true         # Strip symbols
```

## Binary Analysis

```bash
# Size breakdown by crate
cargo bloat --release --crates -n 20

# Size breakdown by function
cargo bloat --release -n 20
```

## Why No UPX?

UPX 5.1.0 on macOS arm64 produces binaries that fail to execute:

```
$ upx --best --lzma --force-macos target/release/source
# Compresses fine but...
$ ./target/release/source
[1]    12345 segmentation fault
```

This is a known issue with UPX on Apple Silicon. The 4.4MB binary is already well-optimized with fat LTO and stripping.

## Dependencies

| Crate | Purpose |
|-------|---------|
| clap | CLI framework |
| reqwest | HTTP client (blocking) |
| rayon | Parallel execution |
| scraper | HTML parsing |
| serde | Serialization |
| toml | Config parsing |
| anyhow | Error handling |
| regex | Pattern matching |
| indicatif | Progress bars |
| chrono | Timestamps |
| serde_json | JSON cache |

**No async runtime** - uses blocking I/O with rayon for parallelism, keeping the binary small and simple.
