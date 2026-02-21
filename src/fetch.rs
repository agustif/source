use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tracing::{info, warn};

use crate::cache::Cache;
use crate::config::{parse_file, Resource, SourceType};
use crate::convert;

pub async fn run(
    sources_file: PathBuf,
    parallel: usize,
    force: bool,
    dry_run: bool,
    cache_dir: PathBuf,
) -> Result<()> {
    info!("Loading sources from: {}", sources_file.display());

    let config = parse_file(&sources_file)?;
    let resource_count = config.resources.len();
    info!("Found {} resources", resource_count);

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

    let cache = Cache::new(cache_dir)?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(config.timeout))
        .user_agent("source/0.1.0")
        .build()?;

    let sem = Arc::new(Semaphore::new(parallel));
    let mut tasks = Vec::new();

    let pb = ProgressBar::new(resource_count as u64);
    pb.set_style(
        ProgressStyle::with_template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap(),
    );

    for resource in config.resources {
        let permit = sem.clone().acquire_owned().await.unwrap();
        let client = client.clone();
        let cache = cache.clone();
        let pb = pb.clone();

        let task = tokio::spawn(async move {
            let result = process_resource(&client, &resource, &cache, force).await;
            drop(permit);
            pb.inc(1);
            result
        });

        tasks.push(task);
    }

    let mut errors = Vec::new();
    for task in tasks {
        match task.await? {
            Ok(_) => {}
            Err(e) => errors.push(e),
        }
    }

    pb.finish_with_message("Done");

    if !errors.is_empty() {
        warn!("\n❌ {} errors occurred:", errors.len());
        for e in &errors {
            warn!("  • {}", e);
        }
    }

    info!("\n✅ Fetched {} resources", resource_count);
    Ok(())
}

async fn process_resource(
    client: &reqwest::Client,
    resource: &Resource,
    cache: &Cache,
    force: bool,
) -> Result<()> {
    info!("\n📦 Processing: {}", resource.url);

    if !resource.description.is_empty() {
        info!("   {}", resource.description);
    }

    let output_path = PathBuf::from(&resource.output);

    if !force && output_path.exists() {
        info!("  ⏭ Skipping (exists): {}", resource.output);
        return Ok(());
    }

    match resource.r#type {
        SourceType::Http => fetch_http(client, resource, &output_path).await?,
        SourceType::Git => clone_git(resource, &output_path)?,
    }

    if resource.convert == "markdown" {
        let converted = convert::to_markdown(&output_path)?;
        if converted != output_path {
            info!("  📝 Converted to: {}", converted.display());
        }
    }

    let cache_entry = crate::cache::CacheEntry {
        url: resource.url.clone(),
        output: resource.output.clone(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
        content_type: None,
        size: None,
    };
    cache.set(&resource.url, cache_entry)?;

    Ok(())
}

async fn fetch_http(
    client: &reqwest::Client,
    resource: &Resource,
    output_path: &PathBuf,
) -> Result<()> {
    let max_retries = 3;
    let mut last_error = None;

    for attempt in 1..=max_retries {
        if attempt > 1 {
            info!("  ↻ Retry {}/{}", attempt, max_retries);
            tokio::time::sleep(std::time::Duration::from_secs(attempt)).await;
        }

        match try_fetch(client, &resource.url, output_path).await {
            Ok(size) => {
                info!("  ✓ Fetched {} bytes to {}", size, output_path.display());
                return Ok(());
            }
            Err(e) => {
                last_error = Some(e);
            }
        }
    }

    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Unknown error")))
}

async fn try_fetch(
    client: &reqwest::Client,
    url: &str,
    output_path: &PathBuf,
) -> Result<u64> {
    let response = client
        .get(url)
        .send()
        .await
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
        .await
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

    info!("  ✓ Cloned to {}", output_path.display());
    Ok(())
}
