// SPDX-License-Identifier: MIT OR Apache-2.0

//! Versioned differential comparison manifest.
//!
//! The manifest describes the environment, inputs, captures and comparison
//! mode for one differential case. It stores paths and hashes only; ROMs,
//! dumps, saves and raw artifacts remain outside Git.

use neo_core::{Error, Result};
use neo_telemetry::{Backend, Resolution};

use crate::hash::is_sha256_hex;

/// Current manifest schema version.
pub const MANIFEST_VERSION: u32 = 1;

/// Window of captured frame indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureWindow {
    /// First frame index, inclusive.
    pub start: u64,

    /// Last frame index, exclusive.
    pub end: u64,
}

impl CaptureWindow {
    /// Creates a capture window and requires `end > start`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the window is empty or inverted.
    pub const fn try_new(start: u64, end: u64) -> Result<Self> {
        if end <= start {
            return Err(Error::InvalidData(
                "capture window must have end greater than start",
            ));
        }
        Ok(Self { start, end })
    }

    /// Validates the window invariant.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the window is empty or inverted.
    pub const fn validate(&self) -> Result<()> {
        if self.end <= self.start {
            return Err(Error::InvalidData(
                "capture window must have end greater than start",
            ));
        }
        Ok(())
    }
}

/// Method and tolerance used to compare the differential capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonMode {
    /// Both captures must be bit-for-bit identical.
    Exact,

    /// Differences must stay within per-channel and per-sample bounds.
    Tolerance {
        /// Maximum absolute difference per frame channel.
        frame_channel_tolerance: u8,

        /// Maximum absolute difference per audio sample.
        audio_sample_tolerance: u16,
    },
}

impl ComparisonMode {
    /// Returns the stable comparison method identifier.
    #[must_use]
    pub const fn method(&self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Tolerance { .. } => "tolerance",
        }
    }

    /// Returns the frame channel tolerance; zero for exact comparison.
    #[must_use]
    pub const fn frame_channel_tolerance(&self) -> u8 {
        match self {
            Self::Exact => 0,
            Self::Tolerance {
                frame_channel_tolerance,
                ..
            } => *frame_channel_tolerance,
        }
    }

    /// Returns the audio sample tolerance; zero for exact comparison.
    #[must_use]
    pub const fn audio_sample_tolerance(&self) -> u16 {
        match self {
            Self::Exact => 0,
            Self::Tolerance {
                audio_sample_tolerance,
                ..
            } => *audio_sample_tolerance,
        }
    }

    /// Validates the comparison mode.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when tolerance mode allows no tolerance
    /// at all; use [`ComparisonMode::Exact`] instead.
    pub const fn validate(&self) -> Result<()> {
        match self {
            Self::Exact => Ok(()),
            Self::Tolerance {
                frame_channel_tolerance,
                audio_sample_tolerance,
            } => {
                if *frame_channel_tolerance == 0 && *audio_sample_tolerance == 0 {
                    Err(Error::InvalidData(
                        "tolerance comparison mode requires a non-zero tolerance",
                    ))
                } else {
                    Ok(())
                }
            }
        }
    }
}

/// External differential manifest for one comparison case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Manifest schema version; must equal [`MANIFEST_VERSION`].
    pub version: u32,

    /// Title identifier.
    pub title_id: String,

    /// Human-readable title name.
    pub title_name: String,

    /// SHA-256 digest of the title.
    pub title_hash: String,

    /// Path to the ROM, when recorded.
    pub rom_path: Option<String>,

    /// SHA-256 digest of the ROM, when recorded.
    pub rom_hash: Option<String>,

    /// Path to the Legacy oracle binary.
    pub legacy_binary: String,

    /// Legacy commit identifier.
    pub legacy_commit: String,

    /// Path to the Neo binary under test.
    pub neo_binary: String,

    /// Neo commit identifier.
    pub neo_commit: String,

    /// Presentation backend.
    pub backend: Backend,

    /// Screen layout description.
    pub layout: String,

    /// Output resolution.
    pub resolution: Resolution,

    /// Output filter description.
    pub filter: String,

    /// Audio configuration description.
    pub audio_config: String,

    /// Input source identifier or path.
    pub input_source: String,

    /// SHA-256 digest of the input stream.
    pub input_hash: String,

    /// Explicit frame indices to compare; empty when a capture window is used.
    pub frame_indices: Vec<u64>,

    /// Capture window; absent when explicit frame indices are used.
    pub capture_window: Option<CaptureWindow>,

    /// Comparison mode and tolerance.
    pub comparison_mode: ComparisonMode,

    /// Known limitations for this comparison case.
    pub known_limitations: Vec<String>,
}

impl Manifest {
    /// Validates every required field, hash, path and selection rule.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the version is unsupported, a
    /// required field is empty, a hash or path is malformed, neither or both
    /// frame selections are provided, frame indices are not strictly
    /// increasing, or the comparison mode is invalid.
    pub fn validate(&self) -> Result<()> {
        if self.version != MANIFEST_VERSION {
            return Err(Error::InvalidData("unsupported manifest version"));
        }

        validate_text("title_id", &self.title_id)?;
        validate_text("title_name", &self.title_name)?;
        validate_text("legacy_commit", &self.legacy_commit)?;
        validate_text("neo_commit", &self.neo_commit)?;
        validate_text("layout", &self.layout)?;
        validate_text("filter", &self.filter)?;
        validate_text("audio_config", &self.audio_config)?;
        validate_text("input_source", &self.input_source)?;

        validate_path("legacy_binary", &self.legacy_binary)?;
        validate_path("neo_binary", &self.neo_binary)?;

        validate_hash("title_hash", &self.title_hash)?;
        validate_hash("input_hash", &self.input_hash)?;

        if self.rom_path.is_none() && self.rom_hash.is_none() {
            return Err(Error::InvalidData("manifest requires rom_path or rom_hash"));
        }
        if let Some(path) = &self.rom_path {
            validate_path("rom_path", path)?;
        }
        if let Some(hash) = &self.rom_hash {
            validate_hash("rom_hash", hash)?;
        }

        if !self.resolution.is_valid() {
            return Err(Error::InvalidData("manifest resolution must be non-zero"));
        }

        self.comparison_mode.validate()?;

        match (self.frame_indices.is_empty(), &self.capture_window) {
            (true, None) => {
                return Err(Error::InvalidData(
                    "manifest requires frame_indices or capture_window",
                ));
            }
            (false, Some(_)) => {
                return Err(Error::InvalidData(
                    "manifest accepts frame_indices or capture_window, not both",
                ));
            }
            (true, Some(window)) => window.validate()?,
            (false, None) => validate_frame_indices(&self.frame_indices)?,
        }

        for limitation in &self.known_limitations {
            validate_text("known_limitations entry", limitation)?;
        }

        Ok(())
    }
}

fn validate_text(field: &'static str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::InvalidData(field));
    }
    if value.chars().any(char::is_control) {
        return Err(Error::InvalidData(field));
    }
    Ok(())
}

fn validate_path(field: &'static str, value: &str) -> Result<()> {
    validate_text(field, value)?;
    if value.ends_with('/') {
        return Err(Error::InvalidData(field));
    }
    Ok(())
}

fn validate_hash(field: &'static str, value: &str) -> Result<()> {
    if is_sha256_hex(value) {
        Ok(())
    } else {
        Err(Error::InvalidData(field))
    }
}

fn validate_frame_indices(indices: &[u64]) -> Result<()> {
    for pair in indices.windows(2) {
        if pair[1] <= pair[0] {
            return Err(Error::InvalidData(
                "frame_indices must be strictly increasing",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use neo_core::Error;
    use neo_telemetry::{Backend, Resolution};

    use super::{CaptureWindow, ComparisonMode, MANIFEST_VERSION, Manifest};

    const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn valid_manifest() -> Manifest {
        Manifest {
            version: MANIFEST_VERSION,
            title_id: "0004000000000000".to_owned(),
            title_name: "Synthetic Title".to_owned(),
            title_hash: HASH.to_owned(),
            rom_path: Some("fixtures/synthetic.rom".to_owned()),
            rom_hash: Some(HASH.to_owned()),
            legacy_binary: "legacy/epiphyllum".to_owned(),
            legacy_commit: "abc1234".to_owned(),
            neo_binary: "neo/epiphyllum-neo".to_owned(),
            neo_commit: "def5678".to_owned(),
            backend: Backend::Vulkan,
            layout: "top-bottom".to_owned(),
            resolution: Resolution::try_new(400, 240).expect("valid resolution"),
            filter: "nearest".to_owned(),
            audio_config: "48kHz stereo".to_owned(),
            input_source: "synthetic/input.bin".to_owned(),
            input_hash: HASH.to_owned(),
            frame_indices: vec![0, 10, 20],
            capture_window: None,
            comparison_mode: ComparisonMode::Exact,
            known_limitations: vec!["synthetic fixtures only".to_owned()],
        }
    }

    #[test]
    fn accepts_valid_manifest_with_frame_indices() {
        assert!(valid_manifest().validate().is_ok());
    }

    #[test]
    fn accepts_valid_manifest_with_capture_window_and_rom_hash() {
        let mut manifest = valid_manifest();
        manifest.frame_indices.clear();
        manifest.capture_window =
            Some(CaptureWindow::try_new(10, 20).expect("valid capture window"));
        manifest.rom_path = None;
        manifest.comparison_mode = ComparisonMode::Tolerance {
            frame_channel_tolerance: 2,
            audio_sample_tolerance: 4,
        };

        assert!(manifest.validate().is_ok());
    }

    #[test]
    fn rejects_unsupported_version() {
        let mut manifest = valid_manifest();
        manifest.version = MANIFEST_VERSION + 1;

        assert_eq!(
            manifest.validate(),
            Err(Error::InvalidData("unsupported manifest version"))
        );
    }

    #[test]
    fn rejects_empty_required_text_fields() {
        let mut manifest = valid_manifest();
        manifest.title_id = "   ".to_owned();
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.layout.clear();
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.known_limitations = vec![String::new()];
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn rejects_invalid_paths() {
        let mut manifest = valid_manifest();
        manifest.neo_binary = "neo/\u{0007}binary".to_owned();
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.legacy_binary = "legacy/".to_owned();
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.rom_path = Some("   ".to_owned());
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn rejects_missing_or_invalid_hashes() {
        let mut manifest = valid_manifest();
        manifest.rom_path = None;
        manifest.rom_hash = None;
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.input_hash = "not-a-digest".to_owned();
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.title_hash = HASH.to_uppercase();
        assert!(manifest.validate().is_ok());
    }

    #[test]
    fn rejects_invalid_resolution() {
        let mut manifest = valid_manifest();
        manifest.resolution = Resolution {
            width: 0,
            height: 240,
        };
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn validates_frame_selection_rules() {
        let mut manifest = valid_manifest();
        manifest.frame_indices.clear();
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.capture_window = Some(CaptureWindow { start: 5, end: 5 });
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.frame_indices = vec![0, 2, 2];
        assert!(manifest.validate().is_err());

        let mut manifest = valid_manifest();
        manifest.frame_indices = vec![3, 2];
        assert!(manifest.validate().is_err());
    }

    #[test]
    fn validates_capture_window_constructor() {
        assert!(CaptureWindow::try_new(5, 5).is_err());
        assert!(CaptureWindow::try_new(6, 5).is_err());
        assert_eq!(
            CaptureWindow::try_new(5, 6),
            Ok(CaptureWindow { start: 5, end: 6 })
        );
    }

    #[test]
    fn validates_comparison_mode_rules() {
        assert_eq!(ComparisonMode::Exact.method(), "exact");
        assert_eq!(ComparisonMode::Exact.frame_channel_tolerance(), 0);
        assert_eq!(ComparisonMode::Exact.audio_sample_tolerance(), 0);
        assert!(ComparisonMode::Exact.validate().is_ok());

        let invalid = ComparisonMode::Tolerance {
            frame_channel_tolerance: 0,
            audio_sample_tolerance: 0,
        };
        assert!(invalid.validate().is_err());

        let tolerance = ComparisonMode::Tolerance {
            frame_channel_tolerance: 2,
            audio_sample_tolerance: 0,
        };
        assert_eq!(tolerance.method(), "tolerance");
        assert_eq!(tolerance.frame_channel_tolerance(), 2);
        assert_eq!(tolerance.audio_sample_tolerance(), 0);
        assert!(tolerance.validate().is_ok());

        let mut manifest = valid_manifest();
        manifest.comparison_mode = invalid;
        assert!(manifest.validate().is_err());
    }
}
