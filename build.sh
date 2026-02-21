#!/bin/bash
# Build script for source CLI
# Usage: ./build.sh [--release] [--clean]

set -e

CLEAN=false
RELEASE=false

for arg in "$@"; do
    case $arg in
        --clean)
            CLEAN=true
            ;;
        --release)
            RELEASE=true
            ;;
    esac
done

echo "🔨 Building source CLI..."

if [ "$CLEAN" = true ]; then
    echo "🧹 Cleaning build artifacts..."
    cargo clean
fi

if [ "$RELEASE" = true ]; then
    echo "📦 Building release binary..."
    cargo build --release
    BINARY="target/release/source"
else
    echo "📦 Building debug binary..."
    cargo build
    BINARY="target/debug/source"
fi

# Get binary size
SIZE=$(ls -lh "$BINARY" | awk '{print $5}')
echo "✅ Build complete: $BINARY ($SIZE)"

# Test binary
echo "🧪 Testing binary..."
./$BINARY --version

# Show dependency breakdown
echo -e "\n📊 Binary breakdown:"
cargo bloat --release --crates -n 10 2>/dev/null || echo "(cargo-bloat not available)"

echo -e "\n✨ Done! Binary: $BINARY"
