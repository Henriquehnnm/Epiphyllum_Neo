// SPDX-License-Identifier: MIT OR Apache-2.0

//! Bounded frame recorder.
//!
//! The recorder allocates its storage once at construction and never allocates
//! while recording within capacity. Callers that need a longer run must size
//! the recorder for the run or flush results between windows.

use neo_core::{Error, Result};

use crate::frame::FrameSample;
use crate::metrics::MetricsSummary;

/// Bounded recorder for frame telemetry samples.
#[derive(Debug)]
pub struct FrameRecorder {
    samples: Vec<FrameSample>,
    capacity: usize,
}

impl FrameRecorder {
    /// Creates a recorder with a fixed maximum number of samples.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            samples: Vec::with_capacity(capacity),
            capacity,
        }
    }

    /// Validates and records one sample.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the sample violates its invariants
    /// or when the recorder is already at capacity.
    pub fn record(&mut self, sample: FrameSample) -> Result<()> {
        sample.validate()?;

        if self.samples.len() >= self.capacity {
            return Err(Error::InvalidData("frame recorder is full"));
        }

        self.samples.push(sample);
        Ok(())
    }

    /// Returns the recorded samples in recording order.
    #[must_use]
    pub fn samples(&self) -> &[FrameSample] {
        &self.samples
    }

    /// Returns the number of recorded samples.
    #[must_use]
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Returns `true` when no sample has been recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Returns the maximum number of samples the recorder can hold.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    /// Removes every recorded sample without releasing the allocation.
    pub fn clear(&mut self) {
        self.samples.clear();
    }

    /// Computes metrics for the recorded samples.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`MetricsSummary::from_samples`].
    pub fn summary(&self) -> Result<MetricsSummary> {
        MetricsSummary::from_samples(&self.samples)
    }
}

#[cfg(test)]
mod tests {
    use super::FrameRecorder;
    use crate::frame::{Backend, CaptureState, FrameSample, Resolution};
    use neo_core::FrameKind;

    fn sample(sequence: u64) -> FrameSample {
        FrameSample {
            sequence,
            kind: FrameKind::Real,
            backend: Backend::Vulkan,
            resolution: Resolution::try_new(400, 240).expect("valid resolution"),
            capture_state: CaptureState::Presented,
            emulation_us: 16_000,
            presentation_us: 2_000,
            latency_us: 18_000,
            frame_generation_enabled: false,
            fallback: None,
        }
    }

    #[test]
    fn records_up_to_capacity_without_reallocation() {
        let mut recorder = FrameRecorder::with_capacity(2);
        recorder.record(sample(1)).expect("first sample");
        recorder.record(sample(2)).expect("second sample");

        assert_eq!(recorder.len(), 2);
        assert_eq!(recorder.capacity(), 2);
        assert!(recorder.record(sample(3)).is_err());
        assert_eq!(recorder.samples().len(), 2);
        assert_eq!(recorder.samples()[0].sequence, 1);
        assert_eq!(recorder.samples()[1].sequence, 2);
    }

    #[test]
    fn rejects_invalid_sample() {
        let mut recorder = FrameRecorder::with_capacity(1);
        let mut invalid = sample(1);
        invalid.resolution = Resolution {
            width: 0,
            height: 240,
        };

        assert!(recorder.record(invalid).is_err());
        assert!(recorder.is_empty());
    }

    #[test]
    fn clears_and_keeps_capacity() {
        let mut recorder = FrameRecorder::with_capacity(1);
        recorder.record(sample(1)).expect("first sample");
        recorder.clear();

        assert!(recorder.is_empty());
        assert_eq!(recorder.capacity(), 1);
        recorder.record(sample(2)).expect("sample after clear");
        assert_eq!(recorder.samples()[0].sequence, 2);
    }

    #[test]
    fn summarizes_recorded_samples() {
        let mut recorder = FrameRecorder::with_capacity(2);
        recorder.record(sample(1)).expect("first sample");
        recorder.record(sample(2)).expect("second sample");

        let summary = recorder.summary().expect("valid summary");
        assert_eq!(summary.real_frames, 2);
        assert_eq!(summary.p50_us, 16_000);
    }

    #[test]
    fn summary_of_empty_recorder_reports_invalid_data() {
        let recorder = FrameRecorder::with_capacity(0);
        assert!(recorder.summary().is_err());
    }
}
