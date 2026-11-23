//! Project tasks that need more than one cargo command, run through the aliases in
//! `.cargo/config.toml`. Cargo aliases can only run cargo commands, so these tasks live in
//! this binary instead (the [cargo-xtask](https://github.com/matklad/cargo-xtask) pattern).

mod install_app;

use clap::{Parser, Subcommand};

/// Runs project tasks for Focus Stacker.
#[derive(Debug, Parser)]
#[command(name = "xtask", about)]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Debug, Subcommand)]
enum Task {
    /// Builds the release app bundle and installs it into /Applications.
    InstallApp,
}

fn main() -> anyhow::Result<()> {
    init_logging();
    let cli = Cli::parse();
    match cli.task {
        Task::InstallApp => install_app::run(),
    }
}

/// Logs status lines to stderr without timestamps, next to cargo's own output.
fn init_logging() {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();
}
