// SPDX-License-Identifier: MIT OR Apache-2.0

//! Deterministic synthetic frame and audio comparison primitives.
//!
//! These primitives operate on in-memory fixtures and have no host, GPU or
//! audio-device dependency. Comparisons report the maximum difference and the
//! first differing pixel or sample, which keeps differential results explicit.

use neo_core::{Error, Result};
use neo_telemetry::Resolution;

/// RGBA8 frame buffer used by synthetic and captured comparisons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameBuffer {
    resolution: Resolution,
    rgba: Vec<u8>,
}

impl FrameBuffer {
    /// Creates a frame buffer and validates its dimensions and byte length.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the resolution is zero, the expected
    /// byte length overflows, or the byte slice does not match the dimensions.
    pub fn new(resolution: Resolution, rgba: Vec<u8>) -> Result<Self> {
        if !resolution.is_valid() {
            return Err(Error::InvalidData("frame resolution must be non-zero"));
        }
        let expected = expected_rgba_len(resolution)?;
        if rgba.len() != expected {
            return Err(Error::InvalidData(
                "frame buffer length does not match resolution",
            ));
        }
        Ok(Self { resolution, rgba })
    }

    /// Generates a deterministic synthetic RGBA8 frame.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`FrameBuffer::new`] when the resolution is
    /// invalid or its byte length overflows.
    pub fn synthetic(resolution: Resolution, seed: u8) -> Result<Self> {
        if !resolution.is_valid() {
            return Err(Error::InvalidData("frame resolution must be non-zero"));
        }
        let expected = expected_rgba_len(resolution)?;
        let mut rgba = Vec::with_capacity(expected);
        let seed = u64::from(seed);

        for y in 0..resolution.height {
            for x in 0..resolution.width {
                let x = u64::from(x);
                let y = u64::from(y);
                let red = u8::try_from((x + y + seed) % 256).unwrap_or(0);
                let green = u8::try_from((x * 3 + seed) % 256).unwrap_or(0);
                let blue = u8::try_from((y * 5 + seed) % 256).unwrap_or(0);
                rgba.extend_from_slice(&[red, green, blue, 255]);
            }
        }

        Self::new(resolution, rgba)
    }

    /// Returns the frame resolution.
    #[must_use]
    pub const fn resolution(&self) -> Resolution {
        self.resolution
    }

    /// Returns the raw RGBA8 pixel bytes.
    #[must_use]
    pub fn as_rgba(&self) -> &[u8] {
        &self.rgba
    }
}

/// First differing pixel channel in a frame comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelDifference {
    /// Pixel column.
    pub x: u32,

    /// Pixel row.
    pub y: u32,

    /// RGBA channel index from zero to three.
    pub channel: u8,

    /// Left frame channel value.
    pub left: u8,

    /// Right frame channel value.
    pub right: u8,
}

/// Result of comparing two frame buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameComparison {
    /// Number of pixels compared.
    pub compared_pixels: usize,

    /// Number of pixels with at least one differing channel.
    pub differing_pixels: usize,

    /// Maximum absolute difference across every channel.
    pub max_channel_delta: u8,

    /// First differing channel in scan order, if any.
    pub first_difference: Option<PixelDifference>,
}

impl FrameComparison {
    /// Returns `true` when every channel difference is within tolerance.
    #[must_use]
    pub const fn matches(&self, tolerance: u8) -> bool {
        self.max_channel_delta <= tolerance
    }

    /// Returns `true` when both frames are bit-for-bit identical.
    #[must_use]
    pub const fn is_exact(&self) -> bool {
        self.max_channel_delta == 0 && self.differing_pixels == 0
    }
}

/// Compares two frame buffers of equal resolution.
///
/// # Errors
///
/// Returns [`Error::InvalidData`] when the frame resolutions differ.
pub fn compare_frames(left: &FrameBuffer, right: &FrameBuffer) -> Result<FrameComparison> {
    if left.resolution != right.resolution {
        return Err(Error::InvalidData("frame resolutions differ"));
    }

    let width = u64::from(left.resolution.width);
    let mut compared_pixels = 0_usize;
    let mut differing_pixels = 0_usize;
    let mut max_channel_delta = 0_u8;
    let mut first_difference = None;

    for (pixel_index, (left_pixel, right_pixel)) in left
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(right.rgba.as_chunks::<4>().0.iter())
        .enumerate()
    {
        compared_pixels += 1;
        let mut pixel_differs = false;

        for (channel, (&left_value, &right_value)) in left_pixel.iter().zip(right_pixel).enumerate()
        {
            let delta = left_value.abs_diff(right_value);
            if delta != 0 {
                pixel_differs = true;
                max_channel_delta = max_channel_delta.max(delta);
                if first_difference.is_none() {
                    let pixel_index = u64::try_from(pixel_index).unwrap_or(u64::MAX);
                    let x = u32::try_from(pixel_index % width).unwrap_or(0);
                    let y = u32::try_from(pixel_index / width).unwrap_or(0);
                    first_difference = Some(PixelDifference {
                        x,
                        y,
                        channel: u8::try_from(channel).unwrap_or(0),
                        left: left_value,
                        right: right_value,
                    });
                }
            }
        }

        if pixel_differs {
            differing_pixels += 1;
        }
    }

    Ok(FrameComparison {
        compared_pixels,
        differing_pixels,
        max_channel_delta,
        first_difference,
    })
}

/// Interleaved signed 16-bit audio buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioBuffer {
    sample_rate: u32,
    channels: u16,
    samples: Vec<i16>,
}

impl AudioBuffer {
    /// Creates an audio buffer and validates its format and sample count.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the sample rate or channel count is
    /// zero, or when the interleaved sample count is not a whole number of
    /// frames.
    pub fn new(sample_rate: u32, channels: u16, samples: Vec<i16>) -> Result<Self> {
        if sample_rate == 0 {
            return Err(Error::InvalidData("audio sample rate must be non-zero"));
        }
        if channels == 0 {
            return Err(Error::InvalidData("audio channel count must be non-zero"));
        }
        if !samples.len().is_multiple_of(usize::from(channels)) {
            return Err(Error::InvalidData(
                "audio sample count must be a whole number of frames",
            ));
        }
        Ok(Self {
            sample_rate,
            channels,
            samples,
        })
    }

    /// Generates a deterministic synthetic interleaved audio buffer.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the format is invalid or the frame
    /// count overflows the sample length.
    pub fn synthetic(
        sample_rate: u32,
        channels: u16,
        frame_count: usize,
        seed: i16,
    ) -> Result<Self> {
        if sample_rate == 0 {
            return Err(Error::InvalidData("audio sample rate must be non-zero"));
        }
        if channels == 0 {
            return Err(Error::InvalidData("audio channel count must be non-zero"));
        }

        let sample_count = frame_count
            .checked_mul(usize::from(channels))
            .ok_or(Error::InvalidData("audio sample count overflow"))?;
        let mut samples = Vec::with_capacity(sample_count);

        for frame in 0..frame_count {
            for channel in 0..usize::from(channels) {
                let step = (frame + channel * 17) % 2_001;
                let centered = i32::try_from(step).unwrap_or(1_000) - 1_000;
                let value = i16::try_from(centered).unwrap_or(0).saturating_add(seed);
                samples.push(value);
            }
        }

        Self::new(sample_rate, channels, samples)
    }

    /// Returns the sample rate in hertz.
    #[must_use]
    pub const fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Returns the channel count.
    #[must_use]
    pub const fn channels(&self) -> u16 {
        self.channels
    }

    /// Returns the interleaved samples.
    #[must_use]
    pub fn samples(&self) -> &[i16] {
        &self.samples
    }

    /// Returns the number of whole interleaved frames.
    #[must_use]
    pub fn frame_count(&self) -> usize {
        self.samples.len() / usize::from(self.channels)
    }
}

/// First differing sample in an audio comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioDifference {
    /// Sample index in the interleaved buffer.
    pub sample_index: usize,

    /// Left sample value.
    pub left: i16,

    /// Right sample value.
    pub right: i16,

    /// Absolute difference between the two samples.
    pub absolute_delta: u32,
}

/// Result of comparing two audio buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioComparison {
    /// Number of interleaved samples compared.
    pub compared_samples: usize,

    /// Number of samples whose values differ.
    pub differing_samples: usize,

    /// Maximum absolute difference across every sample.
    pub max_absolute_delta: u32,

    /// First differing sample in recording order, if any.
    pub first_difference: Option<AudioDifference>,
}

impl AudioComparison {
    /// Returns `true` when every sample difference is within tolerance.
    #[must_use]
    pub const fn matches(&self, tolerance: u16) -> bool {
        self.max_absolute_delta <= tolerance as u32
    }

    /// Returns `true` when both buffers are sample-for-sample identical.
    #[must_use]
    pub const fn is_exact(&self) -> bool {
        self.max_absolute_delta == 0 && self.differing_samples == 0
    }
}

/// Compares two audio buffers of equal format and length.
///
/// # Errors
///
/// Returns [`Error::InvalidData`] when sample rate, channel count or sample
/// count differ between the buffers.
pub fn compare_audio(left: &AudioBuffer, right: &AudioBuffer) -> Result<AudioComparison> {
    if left.sample_rate != right.sample_rate || left.channels != right.channels {
        return Err(Error::InvalidData("audio formats differ"));
    }
    if left.samples.len() != right.samples.len() {
        return Err(Error::InvalidData("audio sample counts differ"));
    }

    let mut compared_samples = 0_usize;
    let mut differing_samples = 0_usize;
    let mut max_absolute_delta = 0_u32;
    let mut first_difference = None;

    for (sample_index, (&left_value, &right_value)) in
        left.samples.iter().zip(&right.samples).enumerate()
    {
        compared_samples += 1;
        let absolute_delta = i32::from(left_value).abs_diff(i32::from(right_value));
        if absolute_delta != 0 {
            differing_samples += 1;
            max_absolute_delta = max_absolute_delta.max(absolute_delta);
            if first_difference.is_none() {
                first_difference = Some(AudioDifference {
                    sample_index,
                    left: left_value,
                    right: right_value,
                    absolute_delta,
                });
            }
        }
    }

    Ok(AudioComparison {
        compared_samples,
        differing_samples,
        max_absolute_delta,
        first_difference,
    })
}

fn expected_rgba_len(resolution: Resolution) -> Result<usize> {
    let pixels = u64::from(resolution.width)
        .checked_mul(u64::from(resolution.height))
        .ok_or(Error::InvalidData("frame pixel count overflow"))?;
    let bytes = pixels
        .checked_mul(4)
        .ok_or(Error::InvalidData("frame byte count overflow"))?;
    usize::try_from(bytes).map_err(|_| Error::InvalidData("frame byte count overflow"))
}

#[cfg(test)]
mod tests {
    use neo_core::Error;
    use neo_telemetry::Resolution;

    use super::{AudioBuffer, FrameBuffer, compare_audio, compare_frames};

    fn resolution() -> Resolution {
        Resolution::try_new(4, 3).expect("valid resolution")
    }

    #[test]
    fn synthetic_frames_are_deterministic_and_valid() {
        let first = FrameBuffer::synthetic(resolution(), 7).expect("synthetic frame");
        let second = FrameBuffer::synthetic(resolution(), 7).expect("synthetic frame");
        let other = FrameBuffer::synthetic(resolution(), 8).expect("synthetic frame");

        assert_eq!(first, second);
        assert_ne!(first, other);
        assert_eq!(first.resolution(), resolution());
        assert_eq!(first.as_rgba().len(), 4 * 3 * 4);
    }

    #[test]
    fn rejects_invalid_frame_buffers() {
        let zero = Resolution {
            width: 0,
            height: 3,
        };
        assert!(FrameBuffer::new(zero, vec![0; 0]).is_err());
        assert!(FrameBuffer::new(resolution(), vec![0; 3]).is_err());
        assert!(FrameBuffer::synthetic(zero, 0).is_err());
    }

    #[test]
    fn identical_frames_compare_exact() {
        let frame = FrameBuffer::synthetic(resolution(), 3).expect("synthetic frame");
        let comparison = compare_frames(&frame, &frame).expect("same resolution");

        assert_eq!(comparison.compared_pixels, 12);
        assert_eq!(comparison.differing_pixels, 0);
        assert_eq!(comparison.max_channel_delta, 0);
        assert_eq!(comparison.first_difference, None);
        assert!(comparison.is_exact());
        assert!(comparison.matches(0));
    }

    #[test]
    fn reports_first_differing_pixel_and_tolerance() {
        let left_bytes = vec![0_u8; 4 * 2 * 2];
        let mut right_bytes = left_bytes.clone();
        right_bytes[4 * 3 + 1] = 10;

        let left = FrameBuffer::new(Resolution::try_new(2, 2).expect("resolution"), left_bytes)
            .expect("valid frame");
        let right = FrameBuffer::new(Resolution::try_new(2, 2).expect("resolution"), right_bytes)
            .expect("valid frame");

        let comparison = compare_frames(&left, &right).expect("same resolution");
        assert_eq!(comparison.compared_pixels, 4);
        assert_eq!(comparison.differing_pixels, 1);
        assert_eq!(comparison.max_channel_delta, 10);
        assert!(!comparison.is_exact());
        assert!(comparison.matches(10));
        assert!(!comparison.matches(9));

        let difference = comparison.first_difference.expect("first difference");
        assert_eq!(difference.x, 1);
        assert_eq!(difference.y, 1);
        assert_eq!(difference.channel, 1);
        assert_eq!(difference.left, 0);
        assert_eq!(difference.right, 10);
    }

    #[test]
    fn rejects_frame_resolution_mismatch() {
        let left = FrameBuffer::synthetic(resolution(), 1).expect("synthetic frame");
        let right = FrameBuffer::synthetic(Resolution::try_new(2, 2).expect("resolution"), 1)
            .expect("synthetic frame");

        assert_eq!(
            compare_frames(&left, &right),
            Err(Error::InvalidData("frame resolutions differ"))
        );
    }

    #[test]
    fn synthetic_audio_is_deterministic_and_valid() {
        let first = AudioBuffer::synthetic(48_000, 2, 10, 3).expect("synthetic audio");
        let second = AudioBuffer::synthetic(48_000, 2, 10, 3).expect("synthetic audio");
        let other = AudioBuffer::synthetic(48_000, 2, 10, 4).expect("synthetic audio");

        assert_eq!(first, second);
        assert_ne!(first, other);
        assert_eq!(first.sample_rate(), 48_000);
        assert_eq!(first.channels(), 2);
        assert_eq!(first.frame_count(), 10);
        assert_eq!(first.samples().len(), 20);
    }

    #[test]
    fn rejects_invalid_audio_buffers() {
        assert!(AudioBuffer::new(0, 2, vec![0, 0]).is_err());
        assert!(AudioBuffer::new(48_000, 0, vec![0, 0]).is_err());
        assert!(AudioBuffer::new(48_000, 2, vec![0]).is_err());
        assert!(AudioBuffer::synthetic(0, 2, 1, 0).is_err());
        assert!(AudioBuffer::synthetic(48_000, 0, 1, 0).is_err());
    }

    #[test]
    fn identical_audio_compares_exact() {
        let audio = AudioBuffer::synthetic(48_000, 2, 8, 0).expect("synthetic audio");
        let comparison = compare_audio(&audio, &audio).expect("same audio format");

        assert_eq!(comparison.compared_samples, 16);
        assert_eq!(comparison.differing_samples, 0);
        assert_eq!(comparison.max_absolute_delta, 0);
        assert_eq!(comparison.first_difference, None);
        assert!(comparison.is_exact());
        assert!(comparison.matches(0));
    }

    #[test]
    fn reports_first_differing_sample_and_tolerance() {
        let left = AudioBuffer::new(48_000, 1, vec![-100, 0, 100]).expect("valid audio");
        let right = AudioBuffer::new(48_000, 1, vec![-100, 7, 100]).expect("valid audio");
        let comparison = compare_audio(&left, &right).expect("same audio format");

        assert_eq!(comparison.compared_samples, 3);
        assert_eq!(comparison.differing_samples, 1);
        assert_eq!(comparison.max_absolute_delta, 7);
        assert!(!comparison.is_exact());
        assert!(comparison.matches(7));
        assert!(!comparison.matches(6));

        let difference = comparison.first_difference.expect("first difference");
        assert_eq!(difference.sample_index, 1);
        assert_eq!(difference.left, 0);
        assert_eq!(difference.right, 7);
        assert_eq!(difference.absolute_delta, 7);
    }

    #[test]
    fn rejects_audio_format_or_length_mismatch() {
        let stereo = AudioBuffer::new(48_000, 2, vec![0, 0]).expect("valid audio");
        let mono = AudioBuffer::new(48_000, 1, vec![0]).expect("valid audio");
        assert_eq!(
            compare_audio(&stereo, &mono),
            Err(Error::InvalidData("audio formats differ"))
        );

        let one_sample = AudioBuffer::new(48_000, 1, vec![0]).expect("valid audio");
        let two_samples = AudioBuffer::new(48_000, 1, vec![0, 0]).expect("valid audio");
        assert_eq!(
            compare_audio(&one_sample, &two_samples),
            Err(Error::InvalidData("audio sample counts differ"))
        );
    }
}
