use std::f64::consts::{PI, TAU};
use std::sync::LazyLock;

// Blackman-windowed sinc. Cutoff is 90% of the output Nyquist frequency,
// leaving a transition band before frequencies can fold into the output.
const HALF: usize = 63;
const TAPS: usize = 2 * HALF + 1;
const CUTOFF: f64 = 0.225;

static KERNEL: LazyLock<[f64; TAPS]> = LazyLock::new(|| {
    let mut kernel = std::array::from_fn(|i| {
        let offset = i as f64 - HALF as f64;
        let window = 0.42
            + 0.50 * (PI * offset / HALF as f64).cos()
            + 0.08 * (TAU * offset / HALF as f64).cos();
        let ideal = if i == HALF {
            2.0 * CUTOFF
        } else {
            (TAU * CUTOFF * offset).sin() / (PI * offset)
        };
        window * ideal
    });
    let sum = kernel.iter().sum::<f64>();
    for weight in &mut kernel {
        *weight /= sum;
    }
    kernel
});

/// Center the filter on input samples 0, 2, 4, ... so it adds no delay.
/// The signal is zero outside the render interval.
pub(crate) fn decimate_twofold(input: &[f32], output_frames: usize) -> Vec<f32> {
    (0..output_frames)
        .map(|frame| {
            let center = 2 * frame;
            let start = center.saturating_sub(HALF);
            let end = (center + HALF + 1).min(input.len());
            let kernel_start = start + HALF - center;
            input[start..end]
                .iter()
                .zip(&KERNEL[kernel_start..])
                .map(|(&sample, weight)| f64::from(sample) * weight)
                .sum::<f64>() as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passband_is_flat_and_foldback_is_rejected() {
        let power = |hz: f64| {
            let input: Vec<_> = (0..4800)
                .map(|frame| (TAU * hz * frame as f64 / 48_000.0).sin() as f32)
                .collect();
            let output = decimate_twofold(&input, 2400);
            output[120..2280].iter().map(|s| s * s).sum::<f32>() / 2160.0
        };
        assert!((power(2000.0) - 0.5).abs() < 0.001);
        assert!(power(12_500.0) < 1e-6);
    }

    #[test]
    fn output_has_no_group_delay() {
        let mut input = vec![0.0; 512];
        input[220] = 1.0;
        let output = decimate_twofold(&input, 256);
        let peak = output
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();
        assert_eq!(peak.0, 110);
        assert_eq!(output[109], output[111]);
    }
}
