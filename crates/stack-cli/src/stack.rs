//! The `stack` command: stacks one focus stack of a folder on the GPU with pyramid
//! fusion, or on the CPU with the reference weighted average, and saves a 16-bit TIFF.

use std::path::PathBuf;

use anyhow::Context as _;
use clap::{Args, ValueEnum};
use stack_core::{
    Alignment, FocusSettings, FocusStack, GpuContext, JobContext, Smoothing, StackOutput,
    StackSettings,
};

use crate::scanned_folder::ScannedFolder;

/// How much the finest detail is averaged where frames are alike, as `--smoothing`
/// names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum SmoothingArg {
    /// The crispest fine detail, with about a single frame's noise.
    Low,
    /// Crisp edges, with noise averaged where frames are alike.
    Medium,
    /// The most averaging, for noisy high-ISO stacks.
    High,
}

impl From<SmoothingArg> for Smoothing {
    fn from(smoothing: SmoothingArg) -> Self {
        match smoothing {
            SmoothingArg::Low => Self::Low,
            SmoothingArg::Medium => Self::Medium,
            SmoothingArg::High => Self::High,
        }
    }
}

/// Arguments of the `stack` command.
#[derive(Debug, Args)]
pub struct StackArgs {
    /// The folder holding the stack's RAW files.
    folder: PathBuf,
    /// Which stack to use, numbered from 1 as `list` shows them.
    #[arg(long, default_value_t = 1)]
    stack: usize,
    /// The 16-bit TIFF file to write. An existing file is replaced.
    #[arg(long)]
    out: PathBuf,
    /// Also save which frame was sharpest at each pixel as a grayscale PNG, nearest white.
    #[arg(long)]
    depth: Option<PathBuf>,
    /// Blur of the sharpness map behind the depth map, in pixels. 0 turns it off.
    #[arg(long, default_value_t = FocusSettings::default().blur_sigma)]
    blur: f32,
    /// Power sharpness is raised to, 1 to 8. The CPU reference's blend uses it: higher
    /// favours the sharpest frame. On the GPU, only the depth map's ranking sees it.
    #[arg(long, default_value_t = FocusSettings::default().sharpness_power)]
    power: f32,
    /// How much the finest detail is averaged where frames are alike [default: medium].
    /// The CPU reference doesn't use it.
    #[arg(long, value_enum)]
    smoothing: Option<SmoothingArg>,
    /// Stack the frames as shot, without correcting focus breathing or movement.
    #[arg(long)]
    no_align: bool,
    /// Stack on the CPU with the reference implementation instead of the GPU.
    /// It never aligns and blends with a sharpness-weighted average, not pyramid
    /// fusion, so only its depth map matches a `--no-align` GPU stack's.
    #[arg(long)]
    cpu: bool,
}

/// Stacks the chosen stack and saves the result.
pub fn run(args: &StackArgs) -> anyhow::Result<()> {
    let stack = find_stack(args)?;
    let settings = FocusSettings {
        blur_sigma: args.blur,
        sharpness_power: args.power,
    };
    tracing::info!("Stacking {} frames, {settings:?}", stack.frames.len());

    let output = stack_on_chosen_device(args, &stack, &settings)?;
    let reference_info = stack.reference_frame().map(|frame| &frame.info);
    stack_core::write_tiff(&output.image, reference_info, &args.out)
        .with_context(|| format!("cannot save {}", args.out.display()))?;
    if let Some(depth_path) = &args.depth {
        stack_core::write_depth_png(&output.depth, depth_path)
            .with_context(|| format!("cannot save {}", depth_path.display()))?;
    }
    Ok(())
}

/// Stacks on the CPU when `--cpu` is given, otherwise on the GPU.
fn stack_on_chosen_device(
    args: &StackArgs,
    stack: &FocusStack,
    settings: &FocusSettings,
) -> anyhow::Result<StackOutput> {
    let job = JobContext::detached();
    let output = if args.cpu {
        if !args.no_align {
            tracing::warn!("the CPU reference doesn't align: stacking the frames as shot");
        }
        if args.smoothing.is_some() {
            tracing::warn!(
                "the CPU reference blends with a weighted average: --smoothing is ignored"
            );
        }
        stack_core::stack_frames(stack, settings, &job)?
    } else {
        let gpu = GpuContext::headless()?;
        let alignment = if args.no_align {
            Alignment::Off
        } else {
            Alignment::Auto
        };
        let settings = StackSettings {
            alignment,
            focus: *settings,
            smoothing: args
                .smoothing
                .map_or_else(Smoothing::default, Smoothing::from),
        };
        tracing::info!("Fusing with {:?} smoothing", settings.smoothing);
        stack_core::stack_frames_on_gpu(&gpu, stack, &settings, &job, None)?
    };
    Ok(output)
}

/// Scans the folder and takes out stack number `args.stack`.
fn find_stack(args: &StackArgs) -> anyhow::Result<FocusStack> {
    let folder = ScannedFolder::scan(&args.folder)?;
    let mut stacks = folder.groups.stacks;
    let stack_count = stacks.len();
    let Some(index) = args
        .stack
        .checked_sub(1)
        .filter(|&index| index < stack_count)
    else {
        anyhow::bail!(
            "there is no stack {} in {}: it has {stack_count} stacks",
            args.stack,
            args.folder.display()
        );
    };
    Ok(stacks.swap_remove(index))
}
