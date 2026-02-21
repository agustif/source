use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod cache;
mod config;
mod convert;
mod fetch;

#[derive(Parser)]
#[command(name = "source")]
#[command(about = "Fetch AI-ready documentation from manifest", long_about = None)]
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

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Get {
            sources_file,
            parallel,
            force,
            dry_run,
            cache_dir,
        } => {
            fetch::run(sources_file, parallel, force, dry_run, cache_dir)?;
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
