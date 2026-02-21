use anyhow::Result;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tracing::info;

pub async fn run(dir: PathBuf, port: u16) -> Result<()> {
    let abs_dir = std::fs::canonicalize(&dir)?;
    
    if !abs_dir.is_dir() {
        anyhow::bail!("Not a directory: {}", abs_dir.display());
    }

    let addr: SocketAddr = ([0, 0, 0, 0], port).into();
    let listener = TcpListener::bind(addr).await?;

    info!("🌐 Serving {} at http://localhost:{}", abs_dir.display(), port);
    println!("\n🌐 Serving {} at http://localhost:{}\n", abs_dir.display(), port);
    println!("📖 AI-ready resources:\n");
    list_resources(&abs_dir)?;
    println!("\nPress Ctrl+C to stop\n");

    let dir = Arc::new(abs_dir);

    loop {
        let (mut stream, addr) = listener.accept().await?;
        let dir = dir.clone();

        tokio::spawn(async move {
            let mut buffer = [0u8; 8192];
            match stream.read(&mut buffer).await {
                Ok(n) if n > 0 => {
                    let request = String::from_utf8_lossy(&buffer[..n]);
                    if let Some(path) = parse_request(&request) {
                        info!("📥 {} {}", addr, path);
                        
                        let decoded_path = urlencoding_decode(&path);
                        let file_path = dir.join(decoded_path.trim_start_matches('/'));

                        if file_path.starts_with(dir.as_ref()) {
                            if file_path.is_file() {
                                if let Ok(content) = std::fs::read(&file_path) {
                                    let content_type = guess_content_type(&file_path);
                                    let response = format!(
                                        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                                        content_type,
                                        content.len()
                                    );
                                    let _ = stream.write_all(response.as_bytes()).await;
                                    let _ = stream.write_all(&content).await;
                                    return;
                                }
                            } else if file_path.is_dir() {
                                let index = file_path.join("index.html");
                                if index.exists() {
                                    if let Ok(content) = std::fs::read(&index) {
                                        let response = format!(
                                            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                                            content.len()
                                        );
                                        let _ = stream.write_all(response.as_bytes()).await;
                                        let _ = stream.write_all(&content).await;
                                        return;
                                    }
                                }
                                if let Ok(listing) = generate_dir_listing(&file_path, &path) {
                                    let response = format!(
                                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n{}",
                                        listing.len(),
                                        listing
                                    );
                                    let _ = stream.write_all(response.as_bytes()).await;
                                    return;
                                }
                            }
                        }
                        
                        let response = "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nAccess-Control-Allow-Origin: *\r\n\r\nNot Found";
                        let _ = stream.write_all(response.as_bytes()).await;
                    }
                }
                _ => {}
            }
        });
    }
}

fn parse_request(request: &str) -> Option<String> {
    let first_line = request.lines().next()?;
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() >= 2 && parts[0] == "GET" {
        let path = parts[1].split('?').next().unwrap_or("/");
        Some(urlencoding_decode(path))
    } else {
        None
    }
}

fn urlencoding_decode(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    
    while let Some(c) = chars.next() {
        if c == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                result.push(byte as char);
            } else {
                result.push('%');
                result.push_str(&hex);
            }
        } else if c == '+' {
            result.push(' ');
        } else {
            result.push(c);
        }
    }
    
    result
}

fn guess_content_type(path: &PathBuf) -> String {
    match path.extension().and_then(|s| s.to_str()) {
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("css") => "text/css",
        Some("js") => "application/javascript",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        Some("md") => "text/markdown; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("xml") => "application/xml",
        Some("pdf") => "application/pdf",
        Some("zip") => "application/zip",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }.to_string()
}

fn list_resources(dir: &PathBuf) -> Result<()> {
    fn walk(dir: &PathBuf, base: &PathBuf, results: &mut Vec<String>) -> Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_dir() {
                walk(&path, base, results)?;
            } else if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                if ["md", "txt", "json", "html", "htm"].contains(&ext) {
                    if let Ok(rel) = path.strip_prefix(base) {
                        results.push(format!("   • http://localhost:3333/{}", rel.display()));
                    }
                }
            }
        }
        Ok(())
    }
    
    let mut results = Vec::new();
    walk(dir, dir, &mut results)?;
    results.sort();
    
    for r in results {
        println!("{}", r);
    }
    
    Ok(())
}

fn generate_dir_listing(dir: &PathBuf, request_path: &str) -> Result<String> {
    let mut html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Index of {}</title>
    <style>
        body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; margin: 40px; }}
        h1 {{ font-size: 24px; margin-bottom: 20px; }}
        ul {{ list-style: none; padding: 0; }}
        li {{ padding: 8px 0; border-bottom: 1px solid #eee; }}
        a {{ color: #0066cc; text-decoration: none; }}
        a:hover {{ text-decoration: underline; }}
        .dir {{ font-weight: bold; }}
        .size {{ color: #666; margin-left: 20px; font-size: 12px; }}
    </style>
</head>
<body>
    <h1>Index of {}</h1>
    <ul>
"#,
        request_path, request_path
    );

    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());

    if request_path != "/" {
        html.push_str(r#"        <li><a href="../">📁 ../</a></li>"#);
        html.push('\n');
    }

    for entry in entries {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        let is_dir = path.is_dir();
        
        let icon = if is_dir { "📁" } else { "📄" };
        let class = if is_dir { "dir" } else { "file" };
        let suffix = if is_dir { "/" } else { "" };
        let size = if !is_dir {
            if let Ok(meta) = entry.metadata() {
                format!("<span class=\"size\">{} bytes</span>", meta.len())
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        html.push_str(&format!(
            r#"        <li><a href="./{}{}" class="{}">{} {}{}</a>{}</li>"#,
            name, suffix, class, icon, name, suffix, size
        ));
        html.push('\n');
    }

    html.push_str(
        r#"    </ul>
</body>
</html>"#,
    );

    Ok(html)
}
