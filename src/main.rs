use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod fetch;
mod convert;
mod serve;
mod cache;

#[derive(Parser)]
#[command(name = "source")]
#[command(about = "Fetch and serve AI-ready documentation", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Fetch all resources from a Sources manifest
    Get {
        /// Path to Sources manifest file
        #[arg(default_value = "Sources")]
        sources_file: PathBuf,

        /// Number of parallel fetches
        #[arg(short, long, default_value = "4")]
        parallel: usize,

        /// Overwrite existing files
        #[arg(short, long)]
        force: bool,

        /// Show what would be fetched without fetching
        #[arg(long)]
        dry_run: bool,

        /// Cache directory
        #[arg(long, default_value = ".source-cache")]
        cache_dir: PathBuf,
    },

    /// Serve fetched resources via HTTP
    Serve {
        /// Directory to serve
        #[arg(default_value = ".")]
        dir: PathBuf,

        /// Port to serve on
        #[arg(short, long, default_value = "3333")]
        port: u16,
    },

    /// List cached resources
    List {
        /// Cache directory
        #[arg(long, default_value = ".source-cache")]
        cache_dir: PathBuf,
    },

    /// Clear the cache
    Clear {
        /// Cache directory
        #[arg(long, default_value = ".source-cache")]
        cache_dir: PathBuf,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Get {
            sources_file,
            parallel,
            force,
            dry_run,
            cache_dir,
        } => {
            fetch::run(sources_file, parallel, force, dry_run, cache_dir).await?;
        }
        Commands::Serve { dir, port } => {
            serve::run(dir, port).await?;
        }
        Commands::List { cache_dir } => {
            cache::list(cache_dir)?;
        }
        Commands::Clear { cache_dir } => {
            cache::clear(cache_dir)?;
        }
    }

    Ok(())
}
