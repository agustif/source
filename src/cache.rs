use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    pub url: String,
    pub output: String,
    pub fetched_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct Cache {
    dir: PathBuf,
    entries: Arc<Mutex<HashMap<String, CacheEntry>>>,
}

impl Cache {
    pub fn new<P: AsRef<Path>>(dir: P) -> Result<Self> {
        let dir = dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&dir)?;

        let entries = Self::load(&dir)?;

        Ok(Cache {
            dir,
            entries: Arc::new(Mutex::new(entries)),
        })
    }

    fn load(dir: &Path) -> Result<HashMap<String, CacheEntry>> {
        let cache_file = dir.join("cache.json");

        if !cache_file.exists() {
            return Ok(HashMap::new());
        }

        let content = std::fs::read_to_string(&cache_file)?;
        let entries: Vec<CacheEntry> = serde_json::from_str(&content)?;

        Ok(entries.into_iter().map(|e| (e.url.clone(), e)).collect())
    }

    fn save(&self) -> Result<()> {
        let cache_file = self.dir.join("cache.json");
        let entries: Vec<_> = self.entries.lock().unwrap().values().cloned().collect();
        let content = serde_json::to_string_pretty(&entries)?;
        std::fs::write(&cache_file, content)?;
        Ok(())
    }

    pub fn get(&self, url: &str) -> Option<CacheEntry> {
        self.entries.lock().unwrap().get(url).cloned()
    }

    pub fn set(&self, url: &str, entry: CacheEntry) -> Result<()> {
        self.entries.lock().unwrap().insert(url.to_string(), entry);
        self.save()
    }

    pub fn list(&self) -> Vec<CacheEntry> {
        self.entries.lock().unwrap().values().cloned().collect()
    }

    pub fn clear(&self) -> Result<()> {
        self.entries.lock().unwrap().clear();
        self.save()
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

pub fn list(cache_dir: PathBuf) -> Result<()> {
    let cache = Cache::new(cache_dir)?;
    let entries = cache.list();

    if entries.is_empty() {
        println!("Cache is empty");
        return Ok(());
    }

    println!("Cached resources ({}):\n", entries.len());
    for entry in entries {
        println!("  • {}", entry.url);
        println!("    → {}", entry.output);
        println!("    fetched: {}", entry.fetched_at);
        if let Some(size) = entry.size {
            println!("    size: {} bytes", size);
        }
        println!();
    }

    Ok(())
}

pub fn clear(cache_dir: PathBuf) -> Result<()> {
    let cache = Cache::new(&cache_dir)?;
    cache.clear()?;

    let cache_file = cache_dir.join("cache.json");
    if cache_file.exists() {
        std::fs::remove_file(&cache_file)?;
    }

    info!("Cache cleared");
    println!("✅ Cache cleared");
    Ok(())
}
