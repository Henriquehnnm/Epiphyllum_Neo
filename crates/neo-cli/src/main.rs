// SPDX-License-Identifier: MIT OR Apache-2.0

//! Minimal Epiphyllum Neo command-line interface.
//!
//! The command parser is deterministic and has no third-party dependency.

#![forbid(unsafe_code)]

mod manifest_format;

use core::fmt;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use neo_core::FrameKind;
use neo_difftest::{FrameBuffer, compare_frames, sha256_hex};
use neo_telemetry::{Backend, CaptureState, FrameRecorder, FrameSample, Resolution};

const DEFAULT_WIDTH: u32 = 400;
const DEFAULT_HEIGHT: u32 = 240;

const USAGE: &str = "\
neo-cli - Epiphyllum Neo command-line tools

USAGE:
    neo-cli <COMMAND> [ARGS...]

COMMANDS:
    doctor                              Show environment and build information
    synthetic-frame <seed> [w h]        Generate a synthetic frame and digest
    compare-frame <left> <right> [w h]  Compare two synthetic frames
    telemetry-report [--format text|csv] Record synthetic telemetry and report
    manifest validate <path>            Validate a key=value manifest
    version                             Show the neo-cli version
    help                                Show this help text
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReportFormat {
    Text,
    Csv,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Doctor,
    Help,
    Version,
    SyntheticFrame {
        seed: u8,
        resolution: Resolution,
    },
    CompareFrame {
        left_seed: u8,
        right_seed: u8,
        resolution: Resolution,
    },
    TelemetryReport {
        format: ReportFormat,
    },
    ManifestValidate {
        path: PathBuf,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CliError {
    message: String,
}

impl CliError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

fn main() -> ExitCode {
    match dispatch(std::env::args_os().skip(1)) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn dispatch(args: impl IntoIterator<Item = OsString>) -> Result<String, CliError> {
    let args: Vec<OsString> = args.into_iter().collect();
    let command = parse_args(&args)?;
    execute(&command)
}

fn parse_args(args: &[OsString]) -> Result<Command, CliError> {
    let Some(first) = args.first() else {
        return Err(CliError::new("missing command; run `neo-cli help`"));
    };
    let command = first
        .to_str()
        .ok_or_else(|| CliError::new("command is not valid UTF-8"))?;
    let rest = &args[1..];

    match command {
        "doctor" => {
            ensure_no_extra_args(args, "doctor")?;
            Ok(Command::Doctor)
        }
        "version" | "--version" | "-V" => {
            ensure_no_extra_args(args, "version")?;
            Ok(Command::Version)
        }
        "help" | "--help" | "-h" => {
            ensure_no_extra_args(args, "help")?;
            Ok(Command::Help)
        }
        "synthetic-frame" => parse_synthetic_frame(rest),
        "compare-frame" => parse_compare_frame(rest),
        "telemetry-report" => parse_telemetry_report(rest),
        "manifest" => parse_manifest_command(rest),
        _ => Err(CliError::new(format!("unknown command: {command}"))),
    }
}

fn parse_synthetic_frame(rest: &[OsString]) -> Result<Command, CliError> {
    match rest {
        [seed_arg] => Ok(Command::SyntheticFrame {
            seed: parse_u8_arg(seed_arg, "seed")?,
            resolution: default_resolution()?,
        }),
        [seed_arg, width_arg, height_arg] => Ok(Command::SyntheticFrame {
            seed: parse_u8_arg(seed_arg, "seed")?,
            resolution: parse_resolution_args(width_arg, height_arg)?,
        }),
        _ => Err(CliError::new(
            "synthetic-frame expects <seed> [width height]",
        )),
    }
}

fn parse_compare_frame(rest: &[OsString]) -> Result<Command, CliError> {
    match rest {
        [left_arg, right_arg] => Ok(Command::CompareFrame {
            left_seed: parse_u8_arg(left_arg, "left seed")?,
            right_seed: parse_u8_arg(right_arg, "right seed")?,
            resolution: default_resolution()?,
        }),
        [left_arg, right_arg, width_arg, height_arg] => Ok(Command::CompareFrame {
            left_seed: parse_u8_arg(left_arg, "left seed")?,
            right_seed: parse_u8_arg(right_arg, "right seed")?,
            resolution: parse_resolution_args(width_arg, height_arg)?,
        }),
        _ => Err(CliError::new(
            "compare-frame expects <left> <right> [width height]",
        )),
    }
}

fn parse_telemetry_report(rest: &[OsString]) -> Result<Command, CliError> {
    match rest {
        [] => Ok(Command::TelemetryReport {
            format: ReportFormat::Text,
        }),
        [flag_arg, format_arg] => {
            let flag = arg_str(flag_arg, "telemetry format flag")?;
            if flag != "--format" {
                return Err(CliError::new(
                    "telemetry-report expects [--format text|csv]",
                ));
            }
            let value = arg_str(format_arg, "telemetry report format")?;
            let format = match value {
                "text" => ReportFormat::Text,
                "csv" => ReportFormat::Csv,
                _ => {
                    return Err(CliError::new(format!(
                        "unknown telemetry report format: {value}"
                    )));
                }
            };
            Ok(Command::TelemetryReport { format })
        }
        _ => Err(CliError::new(
            "telemetry-report expects [--format text|csv]",
        )),
    }
}

fn parse_manifest_command(rest: &[OsString]) -> Result<Command, CliError> {
    let Some(subcommand_arg) = rest.first() else {
        return Err(CliError::new(
            "manifest expects subcommand: validate <path>",
        ));
    };
    let subcommand = arg_str(subcommand_arg, "manifest subcommand")?;
    if subcommand != "validate" {
        return Err(CliError::new(format!(
            "unknown manifest subcommand: {subcommand}"
        )));
    }
    if rest.len() != 2 {
        return Err(CliError::new("manifest validate expects <path>"));
    }
    let path = PathBuf::from(&rest[1]);
    if path.as_os_str().is_empty() {
        return Err(CliError::new("manifest validate requires a non-empty path"));
    }
    Ok(Command::ManifestValidate { path })
}

fn ensure_no_extra_args(args: &[OsString], command: &str) -> Result<(), CliError> {
    if args.len() > 1 {
        return Err(CliError::new(format!("{command} accepts no arguments")));
    }
    Ok(())
}

fn arg_str<'a>(arg: &'a OsString, label: &str) -> Result<&'a str, CliError> {
    arg.to_str()
        .ok_or_else(|| CliError::new(format!("{label} is not valid UTF-8")))
}

fn parse_u8_arg(arg: &OsString, label: &str) -> Result<u8, CliError> {
    let value = arg_str(arg, label)?;
    value
        .parse::<u8>()
        .map_err(|_| CliError::new(format!("invalid {label}: {value}")))
}

fn parse_u32_arg(arg: &OsString, label: &str) -> Result<u32, CliError> {
    let value = arg_str(arg, label)?;
    value
        .parse::<u32>()
        .map_err(|_| CliError::new(format!("invalid {label}: {value}")))
}

fn parse_resolution_args(
    width_arg: &OsString,
    height_arg: &OsString,
) -> Result<Resolution, CliError> {
    let width = parse_u32_arg(width_arg, "width")?;
    let height = parse_u32_arg(height_arg, "height")?;
    Resolution::try_new(width, height)
        .map_err(|error| CliError::new(format!("invalid resolution: {error}")))
}

fn default_resolution() -> Result<Resolution, CliError> {
    Resolution::try_new(DEFAULT_WIDTH, DEFAULT_HEIGHT)
        .map_err(|error| CliError::new(format!("default resolution is invalid: {error}")))
}

fn execute(command: &Command) -> Result<String, CliError> {
    match command {
        Command::Doctor => Ok(render_doctor()),
        Command::Help => Ok(USAGE.to_owned()),
        Command::Version => Ok(format!("neo-cli {}\n", env!("CARGO_PKG_VERSION"))),
        Command::SyntheticFrame { seed, resolution } => render_synthetic_frame(*seed, *resolution),
        Command::CompareFrame {
            left_seed,
            right_seed,
            resolution,
        } => render_compare_frame(*left_seed, *right_seed, *resolution),
        Command::TelemetryReport { format } => render_telemetry_report(*format),
        Command::ManifestValidate { path } => validate_manifest_file(path),
    }
}

fn render_doctor() -> String {
    format!(
        "neo-cli doctor\npackage=neo-cli\nversion={}\nos={}\narch={}\nstatus=ok\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

fn render_synthetic_frame(seed: u8, resolution: Resolution) -> Result<String, CliError> {
    let frame = FrameBuffer::synthetic(resolution, seed).map_err(cli_error)?;
    let digest = sha256_hex(frame.as_rgba());
    Ok(format!(
        "command=synthetic-frame\nwidth={}\nheight={}\nseed={seed}\nbytes={}\nsha256={digest}\n",
        resolution.width,
        resolution.height,
        frame.as_rgba().len()
    ))
}

fn render_compare_frame(
    left_seed: u8,
    right_seed: u8,
    resolution: Resolution,
) -> Result<String, CliError> {
    let left = FrameBuffer::synthetic(resolution, left_seed).map_err(cli_error)?;
    let right = FrameBuffer::synthetic(resolution, right_seed).map_err(cli_error)?;
    let comparison = compare_frames(&left, &right).map_err(cli_error)?;
    Ok(format!(
        "command=compare-frame\nwidth={}\nheight={}\nleft_seed={left_seed}\nright_seed={right_seed}\nexact={}\ncompared_pixels={}\ndiffering_pixels={}\nmax_channel_delta={}\n",
        resolution.width,
        resolution.height,
        comparison.is_exact(),
        comparison.compared_pixels,
        comparison.differing_pixels,
        comparison.max_channel_delta
    ))
}

fn render_telemetry_report(format: ReportFormat) -> Result<String, CliError> {
    let recorder = build_telemetry_recorder()?;
    let summary = recorder.summary().map_err(cli_error)?;
    match format {
        ReportFormat::Text => Ok(summary.to_text_report()),
        ReportFormat::Csv => Ok(summary.to_csv()),
    }
}

fn build_telemetry_recorder() -> Result<FrameRecorder, CliError> {
    let resolution = default_resolution()?;
    let mut recorder = FrameRecorder::with_capacity(6);
    let real_durations = [10_000_u64, 12_000, 14_000, 16_000, 18_000];

    for (index, emulation_us) in real_durations.into_iter().enumerate() {
        let sequence = u64::try_from(index).unwrap_or(0).saturating_add(1);
        recorder
            .record(FrameSample {
                sequence,
                kind: FrameKind::Real,
                backend: Backend::Vulkan,
                resolution,
                capture_state: CaptureState::Presented,
                emulation_us,
                presentation_us: 3_000,
                latency_us: 5_000,
                frame_generation_enabled: false,
                fallback: None,
            })
            .map_err(cli_error)?;
    }

    recorder
        .record(FrameSample {
            sequence: 6,
            kind: FrameKind::Interpolated,
            backend: Backend::Vulkan,
            resolution,
            capture_state: CaptureState::Presented,
            emulation_us: 0,
            presentation_us: 1_000,
            latency_us: 6_000,
            frame_generation_enabled: true,
            fallback: None,
        })
        .map_err(cli_error)?;
    Ok(recorder)
}

fn validate_manifest_file(path: &Path) -> Result<String, CliError> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| CliError::new(format!("cannot read {}: {error}", path.display())))?;
    let manifest = manifest_format::parse_manifest(&text)?;
    Ok(format!(
        "command=manifest-validate\nstatus=valid\nversion={}\n",
        manifest.version
    ))
}

fn cli_error(error: impl fmt::Display) -> CliError {
    CliError::new(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::{CliError, Command, ReportFormat, dispatch, parse_args};
    use neo_telemetry::Resolution;
    use std::ffi::OsString;

    const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    fn valid_manifest_text() -> String {
        format!(
            "\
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
    fn parses_doctor_command() {
        assert_eq!(parse_args(&args(&["doctor"])), Ok(Command::Doctor));
    }

    #[test]
    fn parses_help_aliases() {
        assert_eq!(parse_args(&args(&["help"])), Ok(Command::Help));
        assert_eq!(parse_args(&args(&["--help"])), Ok(Command::Help));
        assert_eq!(parse_args(&args(&["-h"])), Ok(Command::Help));
    }

    #[test]
    fn parses_version_aliases() {
        assert_eq!(parse_args(&args(&["version"])), Ok(Command::Version));
        assert_eq!(parse_args(&args(&["--version"])), Ok(Command::Version));
        assert_eq!(parse_args(&args(&["-V"])), Ok(Command::Version));
    }

    #[test]
    fn rejects_missing_command() {
        assert_eq!(
            parse_args(&[]),
            Err(CliError::new("missing command; run `neo-cli help`"))
        );
    }

    #[test]
    fn rejects_unknown_command() {
        assert_eq!(
            parse_args(&args(&["frobnicate"])),
            Err(CliError::new("unknown command: frobnicate"))
        );
    }

    #[test]
    fn rejects_extra_arguments() {
        assert_eq!(
            parse_args(&args(&["doctor", "extra"])),
            Err(CliError::new("doctor accepts no arguments"))
        );
        assert_eq!(
            parse_args(&args(&["help", "extra"])),
            Err(CliError::new("help accepts no arguments"))
        );
    }

    #[test]
    fn parses_synthetic_frame_arguments() {
        let default = parse_args(&args(&["synthetic-frame", "7"])).expect("default resolution");
        assert_eq!(
            default,
            Command::SyntheticFrame {
                seed: 7,
                resolution: Resolution::try_new(400, 240).expect("default resolution"),
            }
        );

        let explicit =
            parse_args(&args(&["synthetic-frame", "7", "4", "3"])).expect("explicit resolution");
        assert_eq!(
            explicit,
            Command::SyntheticFrame {
                seed: 7,
                resolution: Resolution::try_new(4, 3).expect("explicit resolution"),
            }
        );

        assert!(parse_args(&args(&["synthetic-frame"])).is_err());
        assert!(parse_args(&args(&["synthetic-frame", "256"])).is_err());
        assert!(parse_args(&args(&["synthetic-frame", "7", "0", "3"])).is_err());
    }

    #[test]
    fn parses_compare_frame_arguments() {
        let command = parse_args(&args(&["compare-frame", "1", "2", "4", "3"])).expect("command");
        assert_eq!(
            command,
            Command::CompareFrame {
                left_seed: 1,
                right_seed: 2,
                resolution: Resolution::try_new(4, 3).expect("resolution"),
            }
        );
        assert!(parse_args(&args(&["compare-frame", "1"])).is_err());
        assert!(parse_args(&args(&["compare-frame", "a", "2"])).is_err());
    }

    #[test]
    fn parses_telemetry_report_formats() {
        assert_eq!(
            parse_args(&args(&["telemetry-report"])),
            Ok(Command::TelemetryReport {
                format: ReportFormat::Text,
            })
        );
        assert_eq!(
            parse_args(&args(&["telemetry-report", "--format", "text"])),
            Ok(Command::TelemetryReport {
                format: ReportFormat::Text,
            })
        );
        assert_eq!(
            parse_args(&args(&["telemetry-report", "--format", "csv"])),
            Ok(Command::TelemetryReport {
                format: ReportFormat::Csv,
            })
        );
        assert!(parse_args(&args(&["telemetry-report", "--format", "yaml"])).is_err());
        assert!(parse_args(&args(&["telemetry-report", "csv"])).is_err());
    }

    #[test]
    fn parses_manifest_validate_command() {
        let command =
            parse_args(&args(&["manifest", "validate", "case.manifest"])).expect("command");
        assert_eq!(
            command,
            Command::ManifestValidate {
                path: "case.manifest".into(),
            }
        );
        assert!(parse_args(&args(&["manifest"])).is_err());
        assert!(parse_args(&args(&["manifest", "check", "case.manifest"])).is_err());
        assert!(parse_args(&args(&["manifest", "validate"])).is_err());
    }

    #[test]
    fn dispatches_doctor_report() {
        let output = dispatch(args(&["doctor"])).expect("doctor output");

        assert!(output.starts_with("neo-cli doctor\n"));
        assert!(output.contains("version=0.1.0\n"));
        assert!(output.contains(&format!("os={}\n", std::env::consts::OS)));
        assert!(output.contains(&format!("arch={}\n", std::env::consts::ARCH)));
        assert!(output.ends_with("status=ok\n"));
    }

    #[test]
    fn dispatches_version_report() {
        let output = dispatch(args(&["version"])).expect("version output");
        assert_eq!(output, "neo-cli 0.1.0\n");
    }

    #[test]
    fn help_lists_commands() {
        let output = dispatch(args(&["help"])).expect("help output");
        assert!(output.contains("doctor"));
        assert!(output.contains("synthetic-frame"));
        assert!(output.contains("compare-frame"));
        assert!(output.contains("telemetry-report"));
        assert!(output.contains("manifest validate"));
        assert!(output.contains("version"));
        assert!(output.contains("help"));
    }

    #[test]
    fn dispatches_synthetic_frame_report() {
        let first = dispatch(args(&["synthetic-frame", "7", "4", "3"])).expect("frame report");
        let second = dispatch(args(&["synthetic-frame", "7", "4", "3"])).expect("frame report");

        assert_eq!(first, second);
        assert!(first.contains("width=4\n"));
        assert!(first.contains("height=3\n"));
        assert!(first.contains("seed=7\n"));
        assert!(first.contains("bytes=48\n"));
        let digest = first
            .lines()
            .find_map(|line| line.strip_prefix("sha256="))
            .expect("sha256 line");
        assert_eq!(digest.len(), 64);
        assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }

    #[test]
    fn dispatches_compare_frame_reports() {
        let same = dispatch(args(&["compare-frame", "5", "5", "4", "3"])).expect("compare report");
        assert!(same.contains("exact=true\n"));
        assert!(same.contains("differing_pixels=0\n"));
        assert!(same.contains("max_channel_delta=0\n"));

        let different =
            dispatch(args(&["compare-frame", "5", "6", "4", "3"])).expect("compare report");
        assert!(different.contains("exact=false\n"));
        assert!(!different.contains("differing_pixels=0\n"));
    }

    #[test]
    fn dispatches_telemetry_text_and_csv_reports() {
        let text = dispatch(args(&["telemetry-report"])).expect("text report");
        assert!(text.starts_with("neo-telemetry metrics v1\n"));
        assert!(text.contains("real_frames=5\n"));
        assert!(text.contains("interpolated_frames=1\n"));
        assert!(text.contains("frame_generation_observed=true\n"));
        assert!(text.contains("average_fps=71.429\n"));
        assert!(text.contains("p50_us=14000\n"));

        let csv = dispatch(args(&["telemetry-report", "--format", "csv"])).expect("csv report");
        assert_eq!(csv.lines().count(), 2);
        assert!(csv.starts_with(
            "real_frames,interpolated_frames,frame_generation_observed,fallback_frames,\
             average_fps,p50_us,p95_us,p99_us,one_percent_low_fps,\
             zero_point_one_percent_low_fps,max_frame_time_us,stdev_us,\
             average_presentation_us,maximum_presentation_us,\
             average_latency_us,maximum_latency_us\n"
        ));
        assert!(csv.ends_with(
            "5,1,true,0,71.429,14000,18000,18000,55.556,55.556,18000,2828.427,3000.000,3000,5000.000,5000\n"
        ));
    }

    #[test]
    fn validates_manifest_file_and_rejects_invalid_one() {
        let valid_path =
            std::env::temp_dir().join(format!("neo-cli-manifest-valid-{}.kv", std::process::id()));
        std::fs::write(&valid_path, valid_manifest_text()).expect("write valid manifest");
        let valid_args = vec![
            OsString::from("manifest"),
            OsString::from("validate"),
            valid_path.clone().into_os_string(),
        ];
        let output = dispatch(valid_args).expect("valid manifest");
        let _ = std::fs::remove_file(&valid_path);
        assert_eq!(
            output,
            "command=manifest-validate\nstatus=valid\nversion=1\n"
        );

        let invalid_path = std::env::temp_dir().join(format!(
            "neo-cli-manifest-invalid-{}.kv",
            std::process::id()
        ));
        std::fs::write(&invalid_path, "version=1\n").expect("write invalid manifest");
        let invalid_args = vec![
            OsString::from("manifest"),
            OsString::from("validate"),
            invalid_path.clone().into_os_string(),
        ];
        let error = dispatch(invalid_args).expect_err("invalid manifest");
        let _ = std::fs::remove_file(&invalid_path);
        assert!(error.message.contains("manifest missing required key"));
    }
}
