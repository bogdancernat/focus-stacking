//! The hidden `gpu-info` command: opens the GPU and prints what stacking will run on.

use std::io::{self, Write};

use anyhow::Context as _;
use stack_core::GpuContext;

/// Opens the GPU headless and prints its name and largest buffer size, e.g. `4.0 GB`.
pub fn run() -> anyhow::Result<()> {
    let gpu = GpuContext::headless()?;
    let mut out = io::stdout().lock();
    writeln!(out, "GPU: {}", gpu.name()).context("cannot write the GPU info")?;
    writeln!(out, "Max buffer size: {}", gpu.max_buffer_size()).context("cannot write the GPU info")
}
