//! Builds "Focus Stacker.app" in release mode and installs it into /Applications.

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, bail};

/// Bundle name, from `product-name` in `crates/stack-app/Cargo.toml`.
const APP_BUNDLE: &str = "Focus Stacker.app";

/// Where `cargo packager --release` writes the bundle, relative to the workspace root.
const PACKAGER_OUTPUT_DIR: &str = "target/release";

/// Where the bundle is installed.
const APPLICATIONS_DIR: &str = "/Applications";

/// Builds the app bundle, installing `cargo-packager` first if it is missing,
/// then copies the bundle into /Applications over any older copy.
pub fn run() -> anyhow::Result<()> {
    let cargo = cargo_program();
    let root = workspace_root();

    if !packager_installed(&cargo) {
        tracing::info!("cargo-packager not found, installing it (one time only)");
        run_checked(Command::new(&cargo).args(["install", "cargo-packager", "--locked"]))?;
    }
    run_checked(
        Command::new(&cargo)
            .args(["packager", "--release"])
            .current_dir(root),
    )?;

    let built = root.join(PACKAGER_OUTPUT_DIR).join(APP_BUNDLE);
    let installed = Path::new(APPLICATIONS_DIR).join(APP_BUNDLE);
    run_checked(Command::new("ditto").arg(&built).arg(&installed))?;
    // Updates the bundle's date, so Finder and the Dock pick up a changed icon.
    run_checked(Command::new("touch").arg(&installed))?;

    tracing::info!("Installed {}", installed.display());
    Ok(())
}

/// The cargo that started this task. It keeps the same toolchain, and works when
/// `~/.cargo/bin` is missing from PATH (a shell started from Finder or an IDE).
fn cargo_program() -> OsString {
    env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

/// cargo-packager reads its settings from the workspace, so it runs from the root.
fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("xtask lives in crates/xtask, two levels below the workspace root")
}

/// Whether `cargo packager` runs. Its output is hidden; only the exit status matters.
fn packager_installed(cargo: &OsStr) -> bool {
    Command::new(cargo)
        .args(["packager", "--version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Runs a command with its output shown, and fails if it doesn't exit successfully.
fn run_checked(command: &mut Command) -> anyhow::Result<()> {
    let status = command
        .status()
        .with_context(|| format!("failed to start {command:?}"))?;
    if !status.success() {
        bail!("{command:?} failed with {status}");
    }
    Ok(())
}
