.PHONY: all build release clean test install bloat help

BINARY := target/release/source

all: release

build:
	@echo "🔨 Building debug binary..."
	cargo build
	@ls -lh target/debug/source

release:
	@echo "🔨 Building release binary..."
	cargo build --release
	@echo "✅ Built:"
	@ls -lh $(BINARY)

clean:
	@echo "🧹 Cleaning..."
	cargo clean
	rm -rf test-output .source-cache

test:
	@echo "🧪 Testing..."
	cargo test
	@./$(BINARY) --version

install: release
	@echo "📦 Installing to ~/.local/bin..."
	cp $(BINARY) ~/.local/bin/
	@echo "✅ Installed: ~/.local/bin/source"

bloat:
	@echo "📊 Analyzing binary size..."
	cargo bloat --release --crates -n 20

help:
	@echo "source CLI build commands:"
	@echo "  make build     - Build debug binary"
	@echo "  make release   - Build release binary"
	@echo "  make clean     - Remove build artifacts"
	@echo "  make test      - Run tests"
	@echo "  make install   - Install to ~/.local/bin"
	@echo "  make bloat     - Analyze binary size"
