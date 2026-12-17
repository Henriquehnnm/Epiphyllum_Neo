// SPDX-License-Identifier: MIT OR Apache-2.0

//! Deterministic key=value manifest parser.
//!
//! The format is intentionally small: UTF-8 text, one `key=value` per line,
//! blank lines and `#` comment lines ignored, duplicate keys rejected except
//! for repeatable `known_limitations`. No third-party serialization crate is
//! used.

use std::collections::BTreeMap;

use neo_difftest::{CaptureWindow, ComparisonMode, Manifest};
use neo_telemetry::{Backend, Resolution};

use crate::CliError;

const KNOWN_KEYS: [&str; 21] = [
    "version",
    "title_id",
    "title_name",
    "title_hash",
    "rom_path",
    "rom_hash",
    "legacy_binary",
    "legacy_commit",
    "neo_binary",
    "neo_commit",
    "backend",
    "layout",
    "resolution",
    "filter",
    "audio_config",
    "input_source",
    "input_hash",
    "frame_indices",
    "capture_window",
    "comparison_mode",
    "known_limitations",
];

pub(crate) fn parse_manifest(text: &str) -> Result<Manifest, CliError> {
    let mut fields: BTreeMap<&str, &str> = BTreeMap::new();
    let mut limitations: Vec<String> = Vec::new();

    for (index, raw_line) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((raw_key, raw_value)) = line.split_once('=') else {
            return Err(line_error(line_number, "expected key=value"));
        };
        let key = raw_key.trim();
        let value = raw_value.trim();
        if key.is_empty() {
            return Err(line_error(line_number, "empty key"));
        }

        if key == "known_limitations" {
            limitations.push(value.to_owned());
            continue;
        }

        if !KNOWN_KEYS.contains(&key) {
            return Err(line_error(line_number, &format!("unknown key: {key}")));
        }

        if fields.insert(key, value).is_some() {
            return Err(line_error(line_number, &format!("duplicate key: {key}")));
        }
    }

    let version = required(&fields, "version")?
        .parse::<u32>()
        .map_err(|_| CliError::new("manifest version must be an unsigned integer"))?;
    let backend = parse_backend(required(&fields, "backend")?)?;
    let resolution = parse_resolution(required(&fields, "resolution")?)?;
    let frame_indices = match fields.get("frame_indices") {
        Some(value) => parse_frame_indices(value)?,
        None => Vec::new(),
    };
    let capture_window = match fields.get("capture_window") {
        Some(value) => Some(parse_capture_window(value)?),
        None => None,
    };
    let comparison_mode = parse_comparison_mode(required(&fields, "comparison_mode")?)?;

    let manifest = Manifest {
        version,
        title_id: required_owned(&fields, "title_id")?,
        title_name: required_owned(&fields, "title_name")?,
        title_hash: required_owned(&fields, "title_hash")?,
        rom_path: optional_owned(&fields, "rom_path"),
        rom_hash: optional_owned(&fields, "rom_hash"),
        legacy_binary: required_owned(&fields, "legacy_binary")?,
        legacy_commit: required_owned(&fields, "legacy_commit")?,
        neo_binary: required_owned(&fields, "neo_binary")?,
        neo_commit: required_owned(&fields, "neo_commit")?,
        backend,
        layout: required_owned(&fields, "layout")?,
        resolution,
        filter: required_owned(&fields, "filter")?,
        audio_config: required_owned(&fields, "audio_config")?,
        input_source: required_owned(&fields, "input_source")?,
        input_hash: required_owned(&fields, "input_hash")?,
        frame_indices,
        capture_window,
        comparison_mode,
        known_limitations: limitations,
    };

    manifest
        .validate()
        .map_err(|error| CliError::new(format!("invalid manifest: {error}")))?;
    Ok(manifest)
}

fn required<'a>(fields: &BTreeMap<&'a str, &'a str>, key: &str) -> Result<&'a str, CliError> {
    fields
        .get(key)
        .copied()
        .ok_or_else(|| CliError::new(format!("manifest missing required key: {key}")))
}

fn required_owned(fields: &BTreeMap<&str, &str>, key: &str) -> Result<String, CliError> {
    required(fields, key).map(str::to_owned)
}

fn optional_owned(fields: &BTreeMap<&str, &str>, key: &str) -> Option<String> {
    fields.get(key).map(|value| (*value).to_owned())
}

fn parse_backend(value: &str) -> Result<Backend, CliError> {
    match value {
        "opengl" => Ok(Backend::OpenGl),
        "vulkan" => Ok(Backend::Vulkan),
        _ => Err(CliError::new(format!("invalid manifest backend: {value}"))),
    }
}

fn parse_resolution(value: &str) -> Result<Resolution, CliError> {
    let Some((width_text, height_text)) = value.split_once('x') else {
        return Err(CliError::new("manifest resolution must use WIDTHxHEIGHT"));
    };
    let width = width_text
        .parse::<u32>()
        .map_err(|_| CliError::new("manifest resolution width is invalid"))?;
    let height = height_text
        .parse::<u32>()
        .map_err(|_| CliError::new("manifest resolution height is invalid"))?;
    Resolution::try_new(width, height)
        .map_err(|error| CliError::new(format!("invalid manifest resolution: {error}")))
}

fn parse_frame_indices(value: &str) -> Result<Vec<u64>, CliError> {
    if value.is_empty() {
        return Err(CliError::new("manifest frame_indices must not be empty"));
    }
    let mut indices = Vec::new();
    for item in value.split(',') {
        let index = item
            .parse::<u64>()
            .map_err(|_| CliError::new("manifest frame index is invalid"))?;
        indices.push(index);
    }
    Ok(indices)
}

fn parse_capture_window(value: &str) -> Result<CaptureWindow, CliError> {
    let Some((start_text, end_text)) = value.split_once("..") else {
        return Err(CliError::new("manifest capture_window must use START..END"));
    };
    let start = start_text
        .parse::<u64>()
        .map_err(|_| CliError::new("manifest capture window start is invalid"))?;
    let end = end_text
        .parse::<u64>()
        .map_err(|_| CliError::new("manifest capture window end is invalid"))?;
    CaptureWindow::try_new(start, end)
        .map_err(|error| CliError::new(format!("invalid manifest capture window: {error}")))
}

fn parse_comparison_mode(value: &str) -> Result<ComparisonMode, CliError> {
    if value == "exact" {
        return Ok(ComparisonMode::Exact);
    }
    if let Some(rest) = value.strip_prefix("tolerance:") {
        let mut parts = rest.split(':');
        let frame = parts.next();
        let audio = parts.next();
        if let (Some(frame_text), Some(audio_text), None) = (frame, audio, parts.next()) {
            let frame_tolerance = frame_text
                .parse::<u8>()
                .map_err(|_| CliError::new("manifest frame tolerance is invalid"))?;
            let audio_tolerance = audio_text
                .parse::<u16>()
                .map_err(|_| CliError::new("manifest audio tolerance is invalid"))?;
            return Ok(ComparisonMode::Tolerance {
                frame_channel_tolerance: frame_tolerance,
                audio_sample_tolerance: audio_tolerance,
            });
        }
        return Err(CliError::new(
            "manifest tolerance mode must use tolerance:FRAME:AUDIO",
        ));
    }
    Err(CliError::new(format!(
        "invalid manifest comparison_mode: {value}"
    )))
}

fn line_error(line_number: usize, message: &str) -> CliError {
    CliError::new(format!("manifest line {line_number}: {message}"))
}

#[cfg(test)]
mod tests {
    use super::parse_manifest;
    use crate::CliError;
    use neo_difftest::{CaptureWindow, ComparisonMode};
    use neo_telemetry::{Backend, Resolution};

    const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn valid_manifest_text() -> String {
        format!(
            "\
# synthetic valid manifest
version=1
title_id=0004000000000000
title_name=Synthetic Title
title_hash={HASH}
rom_path=fixtures/synthetic.rom
rom_hash={HASH}
legacy_binary=legacy/epiphyllum
legacy_commit=abc1234
neo_binary=neo/epiphyllum-neo
neo_commit=def5678
backend=vulkan
layout=top-bottom
resolution=400x240
filter=nearest
audio_config=48kHz stereo
input_source=synthetic/input.bin
input_hash={HASH}
frame_indices=0,10,20
comparison_mode=exact
known_limitations=synthetic fixtures only
"
        )
    }

    #[test]
    fn parses_valid_manifest() {
        let manifest = parse_manifest(&valid_manifest_text()).expect("valid manifest");

        assert_eq!(manifest.version, 1);
        assert_eq!(manifest.title_id, "0004000000000000");
        assert_eq!(manifest.title_name, "Synthetic Title");
        assert_eq!(manifest.rom_path.as_deref(), Some("fixtures/synthetic.rom"));
        assert_eq!(manifest.backend, Backend::Vulkan);
        assert_eq!(
            manifest.resolution,
            Resolution::try_new(400, 240).expect("valid resolution")
        );
        assert_eq!(manifest.frame_indices, vec![0, 10, 20]);
        assert_eq!(manifest.capture_window, None);
        assert_eq!(manifest.comparison_mode, ComparisonMode::Exact);
        assert_eq!(manifest.known_limitations, vec!["synthetic fixtures only"]);
    }

    #[test]
    fn parses_window_tolerance_and_repeated_limitations() {
        let text = valid_manifest_text()
            .replace("frame_indices=0,10,20", "capture_window=10..20")
            .replace("comparison_mode=exact", "comparison_mode=tolerance:2:4")
            .replace(
                "known_limitations=synthetic fixtures only",
                "known_limitations=first\nknown_limitations=second",
            );
        let manifest = parse_manifest(&text).expect("valid manifest");

        assert_eq!(
            manifest.capture_window,
            Some(CaptureWindow { start: 10, end: 20 })
        );
        assert_eq!(manifest.frame_indices, Vec::<u64>::new());
        assert_eq!(
            manifest.comparison_mode,
            ComparisonMode::Tolerance {
                frame_channel_tolerance: 2,
                audio_sample_tolerance: 4,
            }
        );
        assert_eq!(manifest.known_limitations, vec!["first", "second"]);
    }

    #[test]
    fn ignores_blank_and_comment_lines() {
        let text = format!("\n# header\n{}\n\n# trailing\n", valid_manifest_text());
        assert!(parse_manifest(&text).is_ok());
    }

    #[test]
    fn rejects_malformed_lines_and_duplicate_keys() {
        assert_eq!(
            parse_manifest("version"),
            Err(CliError::new("manifest line 1: expected key=value"))
        );
        assert_eq!(
            parse_manifest("=value"),
            Err(CliError::new("manifest line 1: empty key"))
        );
        assert_eq!(
            parse_manifest("version=1\nversion=1"),
            Err(CliError::new("manifest line 2: duplicate key: version"))
        );
    }

    #[test]
    fn rejects_unknown_and_missing_keys() {
        assert_eq!(
            parse_manifest("version=1\nunknown=value"),
            Err(CliError::new("manifest line 2: unknown key: unknown"))
        );

        let error = parse_manifest("version=1").expect_err("missing keys");
        assert!(error.message.contains("manifest missing required key"));
    }

    #[test]
    fn rejects_malformed_typed_fields() {
        let malformed_backend = valid_manifest_text().replace("backend=vulkan", "backend=metal");
        assert!(parse_manifest(&malformed_backend).is_err());

        let malformed_resolution =
            valid_manifest_text().replace("resolution=400x240", "resolution=400");
        assert!(parse_manifest(&malformed_resolution).is_err());

        let zero_resolution =
            valid_manifest_text().replace("resolution=400x240", "resolution=0x240");
        assert!(parse_manifest(&zero_resolution).is_err());

        let malformed_indices =
            valid_manifest_text().replace("frame_indices=0,10,20", "frame_indices=0,x");
        assert!(parse_manifest(&malformed_indices).is_err());

        let empty_indices =
            valid_manifest_text().replace("frame_indices=0,10,20", "frame_indices=");
        assert!(parse_manifest(&empty_indices).is_err());

        let malformed_window =
            valid_manifest_text().replace("frame_indices=0,10,20", "capture_window=20..10");
        assert!(parse_manifest(&malformed_window).is_err());

        let malformed_mode =
            valid_manifest_text().replace("comparison_mode=exact", "comparison_mode=tolerance:2");
        assert!(parse_manifest(&malformed_mode).is_err());

        let malformed_mode_number = valid_manifest_text()
            .replace("comparison_mode=exact", "comparison_mode=tolerance:999:0");
        assert!(parse_manifest(&malformed_mode_number).is_err());
    }

    #[test]
    fn rejects_invalid_manifest_fields_through_validation() {
        let bad_hash =
            valid_manifest_text().replace(&format!("title_hash={HASH}"), "title_hash=not-a-hash");
        assert!(parse_manifest(&bad_hash).is_err());

        let empty_title =
            valid_manifest_text().replace("title_name=Synthetic Title", "title_name=");
        assert!(parse_manifest(&empty_title).is_err());

        let both_selections = valid_manifest_text().replace(
            "frame_indices=0,10,20",
            "frame_indices=0\ncapture_window=10..20",
        );
        assert!(parse_manifest(&both_selections).is_err());

        let zero_tolerance =
            valid_manifest_text().replace("comparison_mode=exact", "comparison_mode=tolerance:0:0");
        assert!(parse_manifest(&zero_tolerance).is_err());

        let bad_path = valid_manifest_text().replace(
            "legacy_binary=legacy/epiphyllum",
            "legacy_binary=legacy/\u{0007}binary",
        );
        assert!(parse_manifest(&bad_path).is_err());
    }
}
