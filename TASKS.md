# TASKS.md - source

## Phase 1: Core Implementation

### 1.1 Project Setup
- [x] Initialize Rust project with `cargo new`
- [x] Configure Cargo.toml with latest dependencies
- [x] Set up module structure (main, config, fetch, convert, serve, cache)

### 1.2 Config Module (`config.rs`)
- [x] Define SourceConfig struct
- [x] Define Resource struct with all fields
- [x] Implement parse_file() for TOML parsing
- [x] Implement find_sources_file() for auto-discovery
- [ ] Add validation for required fields

### 1.3 Cache Module (`cache.rs`)
- [ ] Define Cache struct
- [ ] Define CacheEntry struct
- [ ] Implement Cache::new()
- [ ] Implement Cache::get()
- [ ] Implement Cache::set()
- [ ] Implement Cache::list()
- [ ] Implement Cache::clear()
- [ ] Use JSON file for storage (no SQLite)

### 1.4 Fetch Module (`fetch.rs`)
- [x] Implement run() main entry
- [x] Implement process_resource()
- [x] Implement fetch_http() with retries
- [x] Implement clone_git()
- [ ] Add progress bar integration
- [ ] Add proper error handling

### 1.5 Convert Module (`convert.rs`)
- [ ] Implement to_markdown()
- [ ] Handle HTML → Markdown conversion
- [ ] Preserve code blocks
- [ ] Handle links and images
- [ ] Skip non-HTML files

### 1.6 Serve Module (`serve.rs`)
- [ ] Implement run() with axum or built-in
- [ ] Add directory listing
- [ ] Add logging middleware
- [ ] Handle graceful shutdown

### 1.7 CLI (`main.rs`)
- [x] Define clap commands
- [x] Wire up all modules
- [ ] Add version info
- [ ] Add help documentation

## Phase 2: Documentation

### 2.1 User Documentation
- [ ] README.md with installation
- [ ] README.md with usage examples
- [ ] Sources manifest format documentation
- [ ] Example Sources file

### 2.2 Code Documentation
- [ ] Add rustdoc comments to all public APIs
- [ ] Document error cases
- [ ] Add inline examples

## Phase 3: Testing

### 3.1 Unit Tests
- [ ] config::parse_file tests
- [ ] cache tests
- [ ] convert tests

### 3.2 Integration Tests
- [ ] End-to-end fetch test
- [ ] Serve test

## Phase 4: Polish

### 4.1 Performance
- [ ] Profile and optimize
- [ ] Add connection pooling
- [ ] Add request timeouts

### 4.2 UX
- [ ] Colored output
- [ ] Better progress indication
- [ ] Verbose mode

## Current Status

Working on: Phase 1.3 (Cache Module)

Next: Implement cache.rs, then convert.rs, then serve.rs
