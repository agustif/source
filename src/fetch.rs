use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

use crate::cache::Cache;
use crate::config::{parse_file, Resource, SourceType};
use crate::convert;

pub fn run(
    sources_file: PathBuf,
    parallel: usize,
    force: bool,
    dry_run: bool,
    cache_dir: PathBuf,
) -> Result<()> {
    println!("Loading sources from: {}", sources_file.display());

    let config = parse_file(&sources_file)?;
    let resource_count = config.resources.len();
    println!("Found {} resources", resource_count);

    if dry_run {
        println!("\n📋 Resources to fetch:\n");
        for r in &config.resources {
            println!("  • {} → {}", r.url, r.output);
            if !r.description.is_empty() {
                println!("    {}", r.description);
            }
        }
        return Ok(());
    }

    let cache = Arc::new(Cache::new(cache_dir)?);
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(config.timeout))
        .user_agent("source/0.1.0")
        .pool_max_idle_per_host(10)
        .tcp_nodelay(true)
        .build()?;

    let pb = Arc::new(ProgressBar::new(resource_count as u64));
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}",
        )
        .unwrap(),
    );

    let errors: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    rayon::ThreadPoolBuilder::new()
        .num_threads(parallel)
        .build()?
        .install(|| {
            config.resources.into_par_iter().for_each(|resource| {
                if let Err(e) = process_resource(&client, &resource, &cache, force) {
                    errors
                        .lock()
                        .unwrap()
                        .push(format!("{}: {}", resource.url, e));
                }
                pb.inc(1);
            });
        });

    pb.finish_with_message("Done");

    let errors = errors.lock().unwrap();
    if !errors.is_empty() {
        eprintln!("\n❌ {} errors occurred:", errors.len());
        for e in errors.iter() {
            eprintln!("  • {}", e);
        }
    }

    println!("\n✅ Fetched {} resources", resource_count);
    Ok(())
}

fn process_resource(
    client: &reqwest::blocking::Client,
    resource: &Resource,
    cache: &Cache,
    force: bool,
) -> Result<()> {
    println!("\n📦 Processing: {}", resource.url);

    if !resource.description.is_empty() {
        println!("   {}", resource.description);
    }

    let output_path = PathBuf::from(&resource.output);

    if !force && output_path.exists() {
        println!("  ⏭ Skipping (exists): {}", resource.output);
        return Ok(());
    }

    match resource.r#type {
        SourceType::Http => fetch_http(client, resource, &output_path)?,
        SourceType::Git => clone_git(resource, &output_path)?,
    }

    if resource.convert == "markdown" {
        let converted = convert::to_markdown(&output_path)?;
        if converted != output_path {
            println!("  📝 Converted to: {}", converted.display());
        }
    }

    let cache_entry = crate::cache::CacheEntry {
        url: resource.url.clone(),
        output: resource.output.clone(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
    };
    cache.set(&resource.url, cache_entry)?;

    Ok(())
}

fn fetch_http(
    client: &reqwest::blocking::Client,
    resource: &Resource,
    output_path: &PathBuf,
) -> Result<()> {
    let max_retries = 3;
    let mut last_error = None;

    for attempt in 1..=max_retries {
        if attempt > 1 {
            println!("  ↻ Retry {}/{}", attempt, max_retries);
            std::thread::sleep(std::time::Duration::from_secs(attempt));
        }

        match try_fetch(client, &resource.url, output_path) {
            Ok(size) => {
                println!("  ✓ Fetched {} bytes to {}", size, output_path.display());
                return Ok(());
            }
            Err(e) => {
                last_error = Some(e);
            }
        }
    }

    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Unknown error")))
}

fn try_fetch(client: &reqwest::blocking::Client, url: &str, output_path: &PathBuf) -> Result<u64> {
    let response = client
        .get(url)
        .send()
        .with_context(|| format!("Failed to fetch: {}", url))?;

    if !response.status().is_success() {
        anyhow::bail!("HTTP {} for {}", response.status(), url);
    }

    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create dir: {}", parent.display()))?;
    }

    let content = response
        .bytes()
        .with_context(|| "Failed to read response body")?;

    std::fs::write(output_path, &content)
        .with_context(|| format!("Failed to write: {}", output_path.display()))?;

    Ok(content.len() as u64)
}

fn clone_git(resource: &Resource, output_path: &PathBuf) -> Result<()> {
    if output_path.exists() {
        std::fs::remove_dir_all(output_path)
            .with_context(|| format!("Failed to remove: {}", output_path.display()))?;
    }

    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create dir: {}", parent.display()))?;
    }

    let mut args: Vec<String> = vec!["clone".to_string()];

    if let Some(depth) = resource.depth {
        args.push("--depth".to_string());
        args.push(depth.to_string());
    }

    if let Some(branch) = &resource.branch {
        args.push("--branch".to_string());
        args.push(branch.clone());
    }

    args.push(resource.url.clone());
    args.push(output_path.to_str().unwrap().to_string());

    let output = Command::new("git")
        .args(&args)
        .output()
        .with_context(|| "Failed to run git")?;

    if !output.status.success() {
        anyhow::bail!(
            "git clone failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    println!("  ✓ Cloned to {}", output_path.display());
    Ok(())
}
