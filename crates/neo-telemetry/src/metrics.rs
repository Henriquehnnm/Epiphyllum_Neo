// SPDX-License-Identifier: MIT OR Apache-2.0

//! Deterministic performance metrics computed from real frames only.
//!
//! Interpolated frames are counted for observability but excluded from every
//! timing and rate calculation. Frame times are the emulation work durations in
//! microseconds, which exclude frame limiting and vertical sync.

use core::fmt::Write as _;

use neo_core::{Error, Result};

use crate::frame::FrameSample;

/// Summary of performance metrics for one recorded run.
///
/// All timing metrics are computed from real frames only. An interpolated
/// frame never contributes to FPS, percentiles or low-frame rates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetricsSummary {
    /// Number of real emulation frames included in the timing metrics.
    pub real_frames: usize,

    /// Number of interpolated frames observed during the run.
    pub interpolated_frames: usize,

    /// Sum of emulation work durations of the real frames, in microseconds.
    pub recorded_emulation_us: u64,

    /// Average FPS across the recorded real-frame emulation time.
    pub average_fps: f64,

    /// 50th percentile of real-frame emulation duration, in microseconds.
    pub p50_us: u64,

    /// 95th percentile of real-frame emulation duration, in microseconds.
    pub p95_us: u64,

    /// 99th percentile of real-frame emulation duration, in microseconds.
    pub p99_us: u64,

    /// FPS derived from the slowest 1% of real frames.
    pub one_percent_low_fps: f64,

    /// FPS derived from the slowest 0.1% of real frames.
    pub zero_point_one_percent_low_fps: f64,

    /// Maximum real-frame emulation duration, in microseconds.
    pub max_frame_time_us: u64,

    /// Population standard deviation of real-frame emulation duration, in
    /// microseconds.
    pub stdev_us: f64,

    /// Average presentation duration of real frames, in microseconds.
    pub average_presentation_us: f64,

    /// Maximum presentation duration of real frames, in microseconds.
    pub maximum_presentation_us: u64,

    /// Average end-to-end latency of real frames, in microseconds.
    pub average_latency_us: f64,

    /// Maximum end-to-end latency of real frames, in microseconds.
    pub maximum_latency_us: u64,

    /// Whether frame generation was enabled on any observed frame.
    pub frame_generation_observed: bool,

    /// Number of frames that reported an active presentation fallback.
    pub fallback_frames: usize,
}

impl MetricsSummary {
    /// Computes the summary from a recorded sample slice.
    ///
    /// Every sample is validated first. Interpolated frames are counted but
    /// excluded from the timing metrics. Percentiles use the nearest-rank
    /// definition on the sorted real-frame emulation durations. Low-frame rates
    /// use the average of the slowest `ceil(percentage * real_frames)` frames,
    /// with at least one frame.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when any sample violates its invariant or
    /// when the slice contains no real frames.
    pub fn from_samples(samples: &[FrameSample]) -> Result<Self> {
        let mut durations = Vec::with_capacity(samples.len());
        let mut interpolated_frames = 0_usize;
        let mut recorded_emulation_us = 0_u64;
        let mut presentation_total_us = 0_u128;
        let mut maximum_presentation_us = 0_u64;
        let mut latency_total_us = 0_u128;
        let mut maximum_latency_us = 0_u64;
        let mut frame_generation_observed = false;
        let mut fallback_frames = 0_usize;

        for sample in samples {
            sample.validate()?;

            if sample.frame_generation_enabled {
                frame_generation_observed = true;
            }
            if sample.fallback.is_some() {
                fallback_frames += 1;
            }

            if sample.is_interpolated() {
                interpolated_frames += 1;
                continue;
            }

            durations.push(sample.emulation_us);
            recorded_emulation_us = recorded_emulation_us
                .checked_add(sample.emulation_us)
                .ok_or(Error::InvalidData("emulation duration overflow"))?;
            presentation_total_us += u128::from(sample.presentation_us);
            maximum_presentation_us = maximum_presentation_us.max(sample.presentation_us);
            latency_total_us += u128::from(sample.latency_us);
            maximum_latency_us = maximum_latency_us.max(sample.latency_us);
        }

        if durations.is_empty() {
            return Err(Error::InvalidData(
                "metrics require at least one real frame",
            ));
        }

        durations.sort_unstable();

        let real_frames = durations.len();
        let average_fps = average_rate(real_frames, recorded_emulation_us);
        let p50_us = percentile(&durations, 50);
        let p95_us = percentile(&durations, 95);
        let p99_us = percentile(&durations, 99);
        let one_percent_count = ceil_fraction(real_frames, 100);
        let zero_point_one_percent_count = ceil_fraction(real_frames, 1_000);
        let max_frame_time_us = *durations.last().unwrap_or(&0);
        let stdev_us = population_stdev(&durations);

        Ok(Self {
            real_frames,
            interpolated_frames,
            recorded_emulation_us,
            average_fps,
            p50_us,
            p95_us,
            p99_us,
            one_percent_low_fps: low_rate(&durations, one_percent_count),
            zero_point_one_percent_low_fps: low_rate(&durations, zero_point_one_percent_count),
            max_frame_time_us,
            stdev_us,
            average_presentation_us: average_u128_per_us(presentation_total_us, real_frames),
            maximum_presentation_us,
            average_latency_us: average_u128_per_us(latency_total_us, real_frames),
            maximum_latency_us,
            frame_generation_observed,
            fallback_frames,
        })
    }

    /// Renders a deterministic, locale-independent text report.
    #[must_use]
    pub fn to_text_report(&self) -> String {
        let mut out = String::from("neo-telemetry metrics v1\n");
        let _ = writeln!(out, "real_frames={}", self.real_frames);
        let _ = writeln!(out, "interpolated_frames={}", self.interpolated_frames);
        let _ = writeln!(
            out,
            "frame_generation_observed={}",
            self.frame_generation_observed
        );
        let _ = writeln!(out, "fallback_frames={}", self.fallback_frames);
        let _ = writeln!(out, "average_fps={:.3}", self.average_fps);
        let _ = writeln!(out, "p50_us={}", self.p50_us);
        let _ = writeln!(out, "p95_us={}", self.p95_us);
        let _ = writeln!(out, "p99_us={}", self.p99_us);
        let _ = writeln!(out, "one_percent_low_fps={:.3}", self.one_percent_low_fps);
        let _ = writeln!(
            out,
            "zero_point_one_percent_low_fps={:.3}",
            self.zero_point_one_percent_low_fps
        );
        let _ = writeln!(out, "max_frame_time_us={}", self.max_frame_time_us);
        let _ = writeln!(out, "stdev_us={:.3}", self.stdev_us);
        let _ = writeln!(
            out,
            "average_presentation_us={:.3}",
            self.average_presentation_us
        );
        let _ = writeln!(
            out,
            "maximum_presentation_us={}",
            self.maximum_presentation_us
        );
        let _ = writeln!(out, "average_latency_us={:.3}", self.average_latency_us);
        let _ = writeln!(out, "maximum_latency_us={}", self.maximum_latency_us);
        out
    }

    /// Renders a deterministic CSV report with a header and one value row.
    #[must_use]
    pub fn to_csv(&self) -> String {
        let mut out = String::from(
            "real_frames,interpolated_frames,frame_generation_observed,fallback_frames,\
             average_fps,p50_us,p95_us,p99_us,one_percent_low_fps,\
             zero_point_one_percent_low_fps,max_frame_time_us,stdev_us,\
             average_presentation_us,maximum_presentation_us,\
             average_latency_us,maximum_latency_us\n",
        );
        let _ = writeln!(
            out,
            "{},{},{},{},{:.3},{},{},{},{:.3},{:.3},{},{:.3},{:.3},{},{:.3},{}",
            self.real_frames,
            self.interpolated_frames,
            self.frame_generation_observed,
            self.fallback_frames,
            self.average_fps,
            self.p50_us,
            self.p95_us,
            self.p99_us,
            self.one_percent_low_fps,
            self.zero_point_one_percent_low_fps,
            self.max_frame_time_us,
            self.stdev_us,
            self.average_presentation_us,
            self.maximum_presentation_us,
            self.average_latency_us,
            self.maximum_latency_us
        );
        out
    }
}

fn percentile(sorted: &[u64], percentile: u8) -> u64 {
    let rank = (usize::from(percentile) * sorted.len()).div_ceil(100);
    let index = rank.saturating_sub(1).min(sorted.len().saturating_sub(1));
    sorted.get(index).copied().unwrap_or(0)
}

fn ceil_fraction(count: usize, divisor: usize) -> usize {
    let value = count.div_ceil(divisor);
    if value == 0 { 1 } else { value }
}

#[allow(clippy::cast_precision_loss)]
fn average_rate(count: usize, total_us: u64) -> f64 {
    if total_us == 0 {
        return 0.0;
    }
    count as f64 * 1_000_000.0 / total_us as f64
}

#[allow(clippy::cast_precision_loss)]
fn low_rate(sorted: &[u64], count: usize) -> f64 {
    let start = sorted.len().saturating_sub(count);
    let worst = sorted.get(start..).unwrap_or(&[]);
    if worst.is_empty() {
        return 0.0;
    }

    let sum: u128 = worst.iter().map(|&value| u128::from(value)).sum();
    let average = sum as f64 / worst.len() as f64;
    if average == 0.0 {
        0.0
    } else {
        1_000_000.0 / average
    }
}

#[allow(clippy::cast_precision_loss)]
fn population_stdev(values: &[u64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }

    let sum: u128 = values.iter().map(|&value| u128::from(value)).sum();
    let mean = sum as f64 / values.len() as f64;
    let variance = values
        .iter()
        .map(|&value| {
            let difference = value as f64 - mean;
            difference * difference
        })
        .sum::<f64>()
        / values.len() as f64;

    variance.sqrt()
}

#[allow(clippy::cast_precision_loss)]
fn average_u128_per_us(total: u128, count: usize) -> f64 {
    if count == 0 {
        return 0.0;
    }
    total as f64 / count as f64
}

#[cfg(test)]
mod tests {
    use super::MetricsSummary;
    use crate::frame::{Backend, CaptureState, FallbackReason, FrameSample, Resolution};
    use neo_core::FrameKind;

    fn real_sample(sequence: u64, emulation_us: u64) -> FrameSample {
        FrameSample {
            sequence,
            kind: FrameKind::Real,
            backend: Backend::OpenGl,
            resolution: Resolution::try_new(400, 240).expect("valid resolution"),
            capture_state: CaptureState::Presented,
            emulation_us,
            presentation_us: 3_000,
            latency_us: 5_000,
            frame_generation_enabled: false,
            fallback: None,
        }
    }

    fn known_samples() -> Vec<FrameSample> {
        vec![
            real_sample(1, 10_000),
            real_sample(2, 12_000),
            real_sample(3, 14_000),
            real_sample(4, 16_000),
            real_sample(5, 18_000),
        ]
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-6,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn computes_known_vector_metrics_from_real_frames() {
        let summary = MetricsSummary::from_samples(&known_samples()).expect("valid metrics");

        assert_eq!(summary.real_frames, 5);
        assert_eq!(summary.interpolated_frames, 0);
        assert_eq!(summary.recorded_emulation_us, 70_000);
        assert_close(summary.average_fps, 5.0 * 1_000_000.0 / 70_000.0);
        assert_eq!(summary.p50_us, 14_000);
        assert_eq!(summary.p95_us, 18_000);
        assert_eq!(summary.p99_us, 18_000);
        assert_close(summary.one_percent_low_fps, 1_000_000.0 / 18_000.0);
        assert_close(
            summary.zero_point_one_percent_low_fps,
            1_000_000.0 / 18_000.0,
        );
        assert_eq!(summary.max_frame_time_us, 18_000);
        assert_close(summary.stdev_us, 2_828.427_124_746_19);
        assert_close(summary.average_presentation_us, 3_000.0);
        assert_eq!(summary.maximum_presentation_us, 3_000);
        assert_close(summary.average_latency_us, 5_000.0);
        assert_eq!(summary.maximum_latency_us, 5_000);
        assert!(!summary.frame_generation_observed);
        assert_eq!(summary.fallback_frames, 0);
    }

    #[test]
    fn ignores_interpolated_frames_in_timing_metrics() {
        let mut interpolated = real_sample(99, 0);
        interpolated.kind = FrameKind::Interpolated;

        let real_only = MetricsSummary::from_samples(&known_samples()).expect("valid metrics");
        let mut samples = known_samples();
        samples.push(interpolated);
        let mixed = MetricsSummary::from_samples(&samples).expect("valid metrics");

        assert_eq!(mixed.real_frames, real_only.real_frames);
        assert_eq!(mixed.interpolated_frames, 1);
        assert_eq!(mixed.recorded_emulation_us, real_only.recorded_emulation_us);
        assert_eq!(mixed.p50_us, real_only.p50_us);
        assert_eq!(mixed.p95_us, real_only.p95_us);
        assert_eq!(mixed.p99_us, real_only.p99_us);
    }

    #[test]
    fn computes_low_frame_rates_over_the_slowest_frames() {
        let mut samples = Vec::new();
        for sequence in 0..100 {
            samples.push(real_sample(sequence, 10_000));
        }
        samples.push(real_sample(100, 100_000));

        let summary = MetricsSummary::from_samples(&samples).expect("valid metrics");
        let expected_worst = f64::midpoint(10_000.0, 100_000.0);

        assert_eq!(summary.real_frames, 101);
        assert_eq!(summary.p99_us, 10_000);
        assert_eq!(summary.max_frame_time_us, 100_000);
        assert_close(summary.one_percent_low_fps, 1_000_000.0 / expected_worst);
        assert_close(
            summary.zero_point_one_percent_low_fps,
            1_000_000.0 / 100_000.0,
        );
    }

    #[test]
    fn counts_frame_generation_and_fallbacks() {
        let mut enabled = real_sample(10, 16_000);
        enabled.frame_generation_enabled = true;
        enabled.fallback = Some(FallbackReason::UnsupportedGpuApi);

        let summary =
            MetricsSummary::from_samples(&[real_sample(1, 16_000), enabled]).expect("valid");
        assert!(summary.frame_generation_observed);
        assert_eq!(summary.fallback_frames, 1);
    }

    #[test]
    fn rejects_empty_or_interpolated_only_runs() {
        assert!(MetricsSummary::from_samples(&[]).is_err());

        let mut interpolated = real_sample(1, 0);
        interpolated.kind = FrameKind::Interpolated;
        assert!(MetricsSummary::from_samples(&[interpolated]).is_err());
    }

    #[test]
    fn rejects_invalid_samples() {
        let mut invalid = real_sample(1, 16_000);
        invalid.presentation_us = 0;
        invalid.resolution = Resolution {
            width: 0,
            height: 240,
        };

        assert!(MetricsSummary::from_samples(&[invalid]).is_err());
    }

    #[test]
    fn renders_deterministic_text_and_csv_reports() {
        let summary = MetricsSummary::from_samples(&known_samples()).expect("valid metrics");
        let first_text = summary.to_text_report();
        let second_text = summary.to_text_report();
        let first_csv = summary.to_csv();
        let second_csv = summary.to_csv();

        assert_eq!(first_text, second_text);
        assert_eq!(first_csv, second_csv);
        assert!(first_text.starts_with("neo-telemetry metrics v1\n"));
        assert!(first_text.contains("real_frames=5\n"));
        assert!(first_text.contains("p50_us=14000\n"));
        assert!(first_text.contains("average_fps=71.429\n"));
        assert_eq!(first_csv.lines().count(), 2);
        assert!(first_csv.starts_with("real_frames,interpolated_frames,"));
        assert!(first_csv.ends_with(
            "71.429,14000,18000,18000,55.556,55.556,18000,2828.427,3000.000,3000,5000.000,5000\n"
        ));
    }
}
