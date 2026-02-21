# Sources Manifest Format

The `Sources` manifest is a TOML file that defines what resources to fetch.

## File Names

`source get` looks for these files in order:
1. `Sources`
2. `sources`
3. `Sources.toml`
4. `sources.toml`
5. `.sources`
6. `.sources.toml`

Or specify explicitly:
```bash
source get ./my-manifest.toml
```

## Structure

```toml
# Optional global settings
cache_dir = ".source-cache"
timeout = 30

# Resources to fetch
[[resources]]
url = "https://example.com/docs"
output = "./docs/example"
# ... more options

[[resources]]
url = "https://github.com/user/repo"
output = "./repos/repo"
type = "git"
# ... more options
```

## Global Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `cache_dir` | string | `.source-cache` | Directory for cache storage |
| `timeout` | integer | `30` | HTTP timeout in seconds |

## Resource Options

| Option | Type | Required | Default | Description |
|--------|------|----------|---------|-------------|
| `url` | string | Yes | - | URL to fetch or clone |
| `output` | string | Yes | - | Output path (file or directory) |
| `type` | string | No | `http` | Resource type: `http` or `git` |
| `description` | string | No | `""` | Human-readable description |
| `convert` | string | No | `markdown` | Conversion mode: `markdown` or `raw` |
| `depth` | integer | No | - | Git clone depth (shallow clone) |
| `branch` | string | No | - | Git branch to clone |
| `overwrite` | boolean | No | `false` | Overwrite existing files |

## Examples

### HTTP Fetch with Markdown Conversion

```toml
[[resources]]
url = "https://example.com/docs/intro.html"
output = "./docs/intro.html"
description = "Introduction documentation"
convert = "markdown"  # HTML files are auto-converted
```

Result: `./docs/intro.html` → `./docs/intro.md`

### HTTP Fetch Raw (No Conversion)

```toml
[[resources]]
url = "https://api.example.com/data.json"
output = "./data/response.json"
description = "API response data"
convert = "raw"  # or just omit, non-HTML stays as-is
```

Result: `./data/response.json` (unchanged)

### Git Clone (Full)

```toml
[[resources]]
url = "https://github.com/vercel/ai"
output = "./repos/vercel-ai"
type = "git"
description = "Vercel AI SDK"
```

### Git Clone (Shallow)

```toml
[[resources]]
url = "https://github.com/vercel/ai"
output = "./repos/vercel-ai"
type = "git"
depth = 1
description = "Vercel AI SDK (shallow)"
```

### Git Clone (Specific Branch)

```toml
[[resources]]
url = "https://github.com/user/repo"
output = "./repos/repo-canary"
type = "git"
branch = "canary"
depth = 1
description = "Repo canary branch"
```

### Multiple Resources

```toml
[[resources]]
url = "https://bun.sh/docs"
output = "./docs/bun"
description = "Bun runtime docs"

[[resources]]
url = "https://raw.githubusercontent.com/oven-sh/bun/main/README.md"
output = "./docs/bun-readme.md"
description = "Bun README"

[[resources]]
url = "https://github.com/oven-sh/bun"
output = "./repos/bun"
type = "git"
depth = 1
description = "Bun source code"
```

## HTML to Markdown Conversion

**Only HTML files are converted.** All other file types remain unchanged.

Conversion behavior:
- `.html` or `.htm` files → `.md` files
- Original HTML file is deleted after conversion
- Non-HTML files (`.json`, `.txt`, `.md`, etc.) → unchanged

Converted elements:
- `<h1>` → `#`
- `<h2>` → `##`
- `<a href="...">` → `[text](url)`
- `<strong>`, `<b>` → `**text**`
- `<em>`, `<i>` → `*text*`
- `<code>` → `` `code` ``
- `<pre>` → code blocks
- `<li>` → `-`
- `<p>` → paragraphs
