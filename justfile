# source CLI - Justfile
# Run with: just <command>

default: build

# Build debug binary
build:
    echo "🔨 Building debug binary..."
    cargo build
    ls -lh target/debug/source

# Build release binary (optimized)
release:
    echo "🔨 Building release binary..."
    cargo build --release
    echo "✅ Built:"
    ls -lh target/release/source

# Clean all build artifacts
clean:
    echo "🧹 Cleaning..."
    cargo clean
    rm -rf test-output .source-cache

# Run tests
test:
    echo "🧪 Testing..."
    cargo test
    ./target/release/source --version

# Install to ~/.local/bin
install: release
    echo "📦 Installing to ~/.local/bin..."
    cp target/release/source ~/.local/bin/
    echo "✅ Installed: ~/.local/bin/source"

# Analyze binary size breakdown
bloat:
    echo "📊 Analyzing binary size..."
    cargo bloat --release --crates -n 20

# Quick test with sample sources
try: release
    echo "🧪 Quick test..."
    rm -rf test-output
    cat > test.sources << 'EOF'
[[resources]]
url = "https://httpbin.org/get"
output = "./test-output/test.json"
EOF
    ./target/release/source get test.sources
    rm -f test.sources

# Check for outdated dependencies
outdated:
    cargo outdated

# Run clippy linter
lint:
    cargo clippy -- -D warnings

# Format code
fmt:
    cargo fmt

# Check formatting
fmt-check:
    cargo fmt -- --check

# Watch for changes and rebuild
watch:
    cargo watch -x build

# Create source zip for sharing
zip:
    rm -f ../source-src.zip
    zip -r ../source-src.zip src/ Cargo.toml Sources README.md PLAN.md TASKS.md .gitignore build.sh Makefile justfile docs/
    echo "Created: ../source-src.zip"
    ls -lh ../source-src.zip

# Update docs
docs:
    echo "📚 Docs are in docs/"
    ls -la docs/

# Full release checklist
release-check: clean fmt lint test release
    echo "✅ Release checklist complete!"

# Show help
help:
    echo "source CLI commands:"
    echo "  just build         - Build debug binary"
    echo "  just release       - Build release binary"
    echo "  just clean         - Remove build artifacts"
    echo "  just test          - Run tests"
    echo "  just install       - Install to ~/.local/bin"
    echo "  just bloat         - Analyze binary size"
    echo "  just try           - Quick test run"
    echo "  just lint          - Run clippy"
    echo "  just fmt           - Format code"
    echo "  just watch         - Watch and rebuild"
    echo "  just zip           - Create source zip"
    echo "  just release-check - Full release checklist"
