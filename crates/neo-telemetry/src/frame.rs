// SPDX-License-Identifier: MIT OR Apache-2.0

//! Frame identity and telemetry sample types.

use neo_core::{Error, FrameKind, FrameSequence, Result};

/// Output resolution associated with a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Resolution {
    /// Width in pixels.
    pub width: u32,

    /// Height in pixels.
    pub height: u32,
}

impl Resolution {
    /// Creates a resolution and rejects zero-sized destinations.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when either dimension is zero.
    pub const fn try_new(width: u32, height: u32) -> Result<Self> {
        if width == 0 || height == 0 {
            return Err(Error::InvalidData("resolution must be non-zero"));
        }

        Ok(Self { width, height })
    }

    /// Returns `true` when both dimensions are non-zero.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.width != 0 && self.height != 0
    }
}

/// Presentation backend that produced or received a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Backend {
    /// OpenGL/GLES backend.
    OpenGl,

    /// Vulkan backend.
    Vulkan,
}

impl Backend {
    /// Returns a stable identifier for reports.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::OpenGl => "opengl",
            Self::Vulkan => "vulkan",
        }
    }
}

/// Deterministic reason why presentation fell back to a normal path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FallbackReason {
    /// The GPU or API does not support the requested path.
    UnsupportedGpuApi,

    /// Required explicit queues could not be created.
    MissingRequiredQueues,

    /// Backend interoperability is unavailable.
    InteroperabilityUnavailable,

    /// Interpolation recording failed and presentation degraded.
    InterpolationRecordingFailed,

    /// Latency or present timing could not be measured.
    MeasurementUnavailable,

    /// A static reason outside the enumerated set.
    Other(&'static str),
}

impl FallbackReason {
    /// Returns a stable identifier for reports.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::UnsupportedGpuApi => "unsupported_gpu_api",
            Self::MissingRequiredQueues => "missing_required_queues",
            Self::InteroperabilityUnavailable => "interoperability_unavailable",
            Self::InterpolationRecordingFailed => "interpolation_recording_failed",
            Self::MeasurementUnavailable => "measurement_unavailable",
            Self::Other(reason) => reason,
        }
    }
}

/// Capture state associated with a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CaptureState {
    /// The frame was presented only.
    Presented,

    /// The frame was also captured for screenshot or video dumping.
    Captured,
}

/// One telemetry sample.
///
/// Durations are stored in microseconds to keep units explicit and avoid
/// per-frame floating-point work on the hot path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameSample {
    /// Guest frame sequence.
    pub sequence: FrameSequence,

    /// Real emulator frame or presentation-generated frame.
    pub kind: FrameKind,

    /// Backend that produced the frame.
    pub backend: Backend,

    /// Output resolution of the composed frame.
    pub resolution: Resolution,

    /// State of the capture pipeline for this frame.
    pub capture_state: CaptureState,

    /// Emulation work duration in microseconds.
    pub emulation_us: u64,

    /// Presentation duration in microseconds.
    pub presentation_us: u64,

    /// Estimated end-to-end latency in microseconds.
    pub latency_us: u64,

    /// Whether frame generation was enabled for this frame.
    pub frame_generation_enabled: bool,

    /// Active fallback, if any.
    pub fallback: Option<FallbackReason>,
}

impl FrameSample {
    /// Returns `true` when the frame is produced by emulation.
    #[must_use]
    pub const fn is_real(&self) -> bool {
        self.kind.is_real()
    }

    /// Returns `true` when the frame is produced by interpolation.
    #[must_use]
    pub const fn is_interpolated(&self) -> bool {
        self.kind.is_interpolated()
    }

    /// Validates the sample invariants.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the resolution is invalid or when an
    /// interpolated frame claims real emulation work.
    pub fn validate(&self) -> Result<()> {
        if !self.resolution.is_valid() {
            return Err(Error::InvalidData("frame resolution must be non-zero"));
        }

        if self.is_interpolated() && self.emulation_us != 0 {
            return Err(Error::InvalidData(
                "interpolated frames must not measure emulator work",
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Backend, CaptureState, FallbackReason, FrameSample, Resolution};
    use neo_core::FrameKind;

    fn sample() -> FrameSample {
        FrameSample {
            sequence: 1,
            kind: FrameKind::Real,
            backend: Backend::OpenGl,
            resolution: Resolution::try_new(400, 240).expect("valid resolution"),
            capture_state: CaptureState::Presented,
            emulation_us: 16_600,
            presentation_us: 3_200,
            latency_us: 19_800,
            frame_generation_enabled: false,
            fallback: None,
        }
    }

    #[test]
    fn rejects_zero_resolution() {
        assert!(Resolution::try_new(0, 240).is_err());
        assert!(Resolution::try_new(400, 0).is_err());
    }

    #[test]
    fn validates_a_real_frame() {
        assert!(sample().validate().is_ok());
    }

    #[test]
    fn rejects_interpolated_frames_with_emulator_work() {
        let mut interpolated = sample();
        interpolated.kind = FrameKind::Interpolated;

        assert!(interpolated.validate().is_err());
    }

    #[test]
    fn reports_stable_identifiers() {
        assert_eq!(Backend::OpenGl.as_str(), "opengl");
        assert_eq!(Backend::Vulkan.as_str(), "vulkan");
        assert_eq!(
            FallbackReason::UnsupportedGpuApi.as_str(),
            "unsupported_gpu_api"
        );
    }
}
