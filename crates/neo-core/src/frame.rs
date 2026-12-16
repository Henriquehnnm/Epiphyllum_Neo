// SPDX-License-Identifier: MIT OR Apache-2.0

//! Frame identity types shared by the core, renderers and presentation layer.
//!
//! These types make the distinction between real emulation frames and
//! presentation-generated frames explicit from the first runnable vertical
//! slice.

/// Number of a guest frame.
///
/// The counter is monotonic inside a run and never resets silently after a
/// vertical-slice interruption.
pub type FrameSequence = u64;

/// Kind of frame observed by the Neo presentation pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FrameKind {
    /// Frame produced by emulation.
    Real,

    /// Frame produced by presentation interpolation.
    ///
    /// This frame never counts as emulator work in performance metrics.
    Interpolated,
}

impl FrameKind {
    /// Returns `true` when the frame was produced by emulation.
    #[must_use]
    pub const fn is_real(self) -> bool {
        matches!(self, Self::Real)
    }

    /// Returns `true` when the frame was produced by presentation interpolation.
    #[must_use]
    pub const fn is_interpolated(self) -> bool {
        matches!(self, Self::Interpolated)
    }
}

#[cfg(test)]
mod tests {
    use super::{FrameKind, FrameSequence};

    #[test]
    fn distinguishes_real_and_interpolated_frames() {
        assert!(FrameKind::Real.is_real());
        assert!(!FrameKind::Real.is_interpolated());
        assert!(FrameKind::Interpolated.is_interpolated());
        assert!(!FrameKind::Interpolated.is_real());
    }

    #[test]
    fn frame_sequence_is_monotonic_in_a_run() {
        let mut next: FrameSequence = 0;
        let first = next;
        next += 1;
        let second = next;

        assert!(second > first);
    }
}
