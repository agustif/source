use anyhow::Result;
use regex::Regex;
use scraper::{Html, Selector};
use std::path::PathBuf;

pub fn to_markdown(input_path: &PathBuf) -> Result<PathBuf> {
    let content = std::fs::read_to_string(input_path)?;
    let ext = input_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    let (markdown, output_path) = match ext.as_str() {
        "md" => (content, input_path.to_path_buf()),
        "html" | "htm" => {
            let md = html_to_markdown(&content);
            let output = input_path.with_extension("md");
            (md, output)
        }
        _ => {
            let md = format!("```\n{}\n```", content);
            let output = input_path.with_extension(format!("{}.md", ext));
            (md, output)
        }
    };

    if output_path != *input_path {
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&output_path, markdown)?;
        std::fs::remove_file(input_path)?;
    }

    Ok(output_path)
}

fn html_to_markdown(html: &str) -> String {
    let document = Html::parse_document(html);
    let mut result = String::new();

    if let Ok(title_sel) = Selector::parse("title") {
        if let Some(title) = document.select(&title_sel).next() {
            let text = title.text().collect::<String>();
            if !text.is_empty() {
                result.push_str(&format!("# {}\n\n", text.trim()));
            }
        }
    }

    if let Ok(body_sel) = Selector::parse("body") {
        if let Some(body) = document.select(&body_sel).next() {
            result.push_str(&node_to_markdown(body.html().as_str()));
        }
    } else {
        result.push_str(&node_to_markdown(html));
    }

    cleanup_markdown(&result)
}

fn node_to_markdown(html: &str) -> String {
    let mut result = html.to_string();

    let replacements = [
        (r"<h1[^>]*>([^<]*)</h1>", "# $1\n\n"),
        (r"<h2[^>]*>([^<]*)</h2>", "## $1\n\n"),
        (r"<h3[^>]*>([^<]*)</h3>", "### $1\n\n"),
        (r"<h4[^>]*>([^<]*)</h4>", "#### $1\n\n"),
        (r"<h5[^>]*>([^<]*)</h5>", "##### $1\n\n"),
        (r"<h6[^>]*>([^<]*)</h6>", "###### $1\n\n"),
        (r#"<a[^>]*href="([^"]+)"[^>]*>([^<]*)</a>"#, "[$2]($1)"),
        (r"<strong[^>]*>([^<]*)</strong>", "**$1**"),
        (r"<b[^>]*>([^<]*)</b>", "**$1**"),
        (r"<em[^>]*>([^<]*)</em>", "*$1*"),
        (r"<i[^>]*>([^<]*)</i>", "*$1*"),
        (r"<code[^>]*>([^<]*)</code>", "`$1`"),
        (r"<li[^>]*>([^<]*)</li>", "- $1\n"),
        (r"<br\s*/?>", "\n"),
        (r"<p[^>]*>([^<]*)</p>", "$1\n\n"),
    ];

    for (pattern, replacement) in replacements {
        if let Ok(re) = Regex::new(pattern) {
            result = re.replace_all(&result, replacement).to_string();
        }
    }

    let code_block_re = Regex::new(r"<pre[^>]*>([\s\S]*?)</pre>").unwrap();
    result = code_block_re
        .replace_all(&result, |caps: &regex::Captures| {
            let code = caps.get(1).map_or("", |m| m.as_str());
            format!("```\n{}\n```\n", code.trim())
        })
        .to_string();

    let tag_re = Regex::new(r"<[^>]+>").unwrap();
    result = tag_re.replace_all(&result, "").to_string();

    result
}

fn cleanup_markdown(md: &str) -> String {
    let mut result = md.to_string();

    let multi_newline = Regex::new(r"\n{3,}").unwrap();
    result = multi_newline.replace_all(&result, "\n\n").to_string();

    let trailing_space = Regex::new(r" +\n").unwrap();
    result = trailing_space.replace_all(&result, "\n").to_string();

    result.trim().to_string()
}
