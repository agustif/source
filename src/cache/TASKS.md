# Cache Module - TASKS.md

## Purpose

Manage cached resources without SQLite. All state stored in JSON files.

## Implementation

### Cache Structure

```
.source-cache/
├── cache.json        # Index of all fetched resources
└── responses/        # Optional: cached HTTP responses
    └── <hash>.json
```

### CacheEntry Schema

```json
{
  "url": "https://example.com/docs",
  "output": "./docs/example",
  "fetched_at": "2026-02-21T22:00:00Z",
  "content_type": "text/html",
  "size": 12345
}
```

## Tasks

- [ ] Define Cache struct
- [ ] Define CacheEntry struct  
- [ ] Implement Cache::new(cache_dir)
- [ ] Implement Cache::get(url) -> Option<CacheEntry>
- [ ] Implement Cache::set(url, entry)
- [ ] Implement Cache::list() -> Vec<CacheEntry>
- [ ] Implement Cache::clear()
- [ ] Add error handling
- [ ] Add tests

## Design Decisions

1. **JSON over SQLite** - Simpler, no dependencies, human-readable
2. **In-memory + file** - Load on startup, save on change
3. **No expiration** - User manages staleness with `--force`
