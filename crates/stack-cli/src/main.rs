//! Command-line entry point: runs engine steps without the GUI, for testing and debugging.

mod convert;
mod list;

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Runs focus stacking steps from the command line.
#[derive(Debug, Parser)]
#[command(name = "stack-cli", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Lists the focus stacks and single images in a folder of RAW files.
    List {
        /// The folder to scan. Subfolders are not searched.
        folder: PathBuf,
    },
    /// Decodes a RAW file and saves it as a 16-bit sRGB TIFF.
    Convert {
        /// The RAW file to decode.
        raw: PathBuf,
        /// The TIFF file to write. An existing file is replaced.
        tiff: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    init_logging();
    let cli = Cli::parse();
    match cli.command {
        Command::List { folder } => list::run(&folder),
        Command::Convert { raw, tiff } => convert::run(&raw, &tiff),
    }
}

/// Logs to stderr, so stdout holds only the command's output.
/// Override the level with e.g. `RUST_LOG=debug`.
fn init_logging() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
}
