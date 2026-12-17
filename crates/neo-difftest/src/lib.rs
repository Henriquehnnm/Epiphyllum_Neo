// SPDX-License-Identifier: MIT OR Apache-2.0

//! Differential test foundations for Epiphyllum Neo.
//!
//! This crate defines the versioned comparison manifest, deterministic hashing
//! of inputs and artifacts, and synthetic frame and audio comparison primitives.
//! Legacy execution remains an external black-box oracle.

#![forbid(unsafe_code)]

pub mod compare;
pub mod hash;
pub mod manifest;

pub use compare::{
    AudioBuffer, AudioComparison, AudioDifference, FrameBuffer, FrameComparison, PixelDifference,
    compare_audio, compare_frames,
};
pub use hash::{Sha256, is_sha256_hex, sha256, sha256_file_hex, sha256_hex, sha256_reader};
pub use manifest::{CaptureWindow, ComparisonMode, MANIFEST_VERSION, Manifest};
