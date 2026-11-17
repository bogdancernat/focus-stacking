//! One color channel's tone curve: a piecewise-linear map through paired quantiles.

use super::quantiles::Quantiles;

/// A never-decreasing, piecewise-linear curve through `(input, output)` points.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ChannelCurve {
    /// Strictly increasing, and never empty.
    inputs: Vec<f32>,
    /// Never decreasing, and as long as `inputs`.
    outputs: Vec<f32>,
}

impl ChannelCurve {
    /// The curve that takes each quantile of `source` to the same quantile of `target`.
    ///
    /// Where several source quantiles are equal, as when highlights clip, their targets
    /// are averaged into one point, so each input has a single output.
    pub(crate) fn through(source: &Quantiles, target: &Quantiles) -> Self {
        let pairs: Vec<(f32, f32)> = source
            .values()
            .iter()
            .copied()
            .zip(target.values().iter().copied())
            .collect();
        let mut inputs = Vec::with_capacity(pairs.len());
        let mut outputs = Vec::with_capacity(pairs.len());
        for run in pairs.chunk_by(|left, right| left.0 == right.0) {
            let (input, _) = run[0];
            let output_sum: f32 = run.iter().map(|&(_, output)| output).sum();
            // A run holds at most `QUANTILE_COUNT` points, which f32 counts exactly.
            let run_len = run.len() as f32;
            inputs.push(input);
            outputs.push(output_sum / run_len);
        }
        Self { inputs, outputs }
    }

    /// Maps `value` along the curve. Below the first input it gives the first output,
    /// above the last input the last output. NaN gives the first output.
    pub(crate) fn map(&self, value: f32) -> f32 {
        let above = self.inputs.partition_point(|&input| input <= value);
        if above == 0 {
            return self.outputs[0];
        }
        if above == self.inputs.len() {
            return self.outputs[above - 1];
        }
        let below = above - 1;
        let (low, high) = (self.inputs[below], self.inputs[above]);
        let (low_output, high_output) = (self.outputs[below], self.outputs[above]);
        let along = (value - low) / (high - low);
        low_output + (high_output - low_output) * along
    }
}
