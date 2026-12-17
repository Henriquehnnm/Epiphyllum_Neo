// SPDX-License-Identifier: MIT OR Apache-2.0

//! CLI smoke tests invoking the built `neo-cli` binary.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_neo-cli"))
        .args(args)
        .output()
        .expect("run neo-cli")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn fixture_str(name: &str) -> String {
    fixture_path(name).to_string_lossy().into_owned()
}

#[test]
fn doctor_command_succeeds() {
    let output = run(&["doctor"]);

    assert!(output.status.success());
    let stdout = stdout_of(&output);
    assert!(stdout.starts_with("neo-cli doctor\n"));
    assert!(stdout.contains("package=neo-cli\n"));
    assert!(stdout.contains("version=0.1.0\n"));
    assert!(stdout.ends_with("status=ok\n"));
    assert_eq!(stderr_of(&output), "");
}

#[test]
fn help_command_lists_test_target_commands() {
    let output = run(&["help"]);

    assert!(output.status.success());
    let stdout = stdout_of(&output);
    assert!(stdout.contains("doctor"));
    assert!(stdout.contains("synthetic-frame"));
    assert!(stdout.contains("compare-frame"));
    assert!(stdout.contains("telemetry-report"));
    assert!(stdout.contains("manifest validate"));
}

#[test]
fn synthetic_frame_command_is_deterministic() {
    let first = run(&["synthetic-frame", "7", "8", "6"]);
    let second = run(&["synthetic-frame", "7", "8", "6"]);

    assert!(first.status.success());
    assert!(second.status.success());
    let stdout = stdout_of(&first);
    assert_eq!(stdout, stdout_of(&second));
    assert!(stdout.contains("width=8\n"));
    assert!(stdout.contains("height=6\n"));
    assert!(stdout.contains("seed=7\n"));
    assert!(stdout.contains("bytes=192\n"));
    let digest = stdout
        .lines()
        .find_map(|line| line.strip_prefix("sha256="))
        .expect("sha256 line");
    assert_eq!(digest.len(), 64);
    assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
}

#[test]
fn compare_frame_command_reports_exact_and_different() {
    let same = run(&["compare-frame", "5", "5", "4", "3"]);
    assert!(same.status.success());
    let same_stdout = stdout_of(&same);
    assert!(same_stdout.contains("exact=true\n"));
    assert!(same_stdout.contains("differing_pixels=0\n"));
    assert!(same_stdout.contains("max_channel_delta=0\n"));

    let different = run(&["compare-frame", "5", "6", "4", "3"]);
    assert!(different.status.success());
    let different_stdout = stdout_of(&different);
    assert!(different_stdout.contains("exact=false\n"));
    assert!(!different_stdout.contains("differing_pixels=0\n"));
}

#[test]
fn telemetry_report_command_separates_real_and_interpolated() {
    let text = run(&["telemetry-report"]);
    assert!(text.status.success());
    let text_stdout = stdout_of(&text);
    assert!(text_stdout.starts_with("neo-telemetry metrics v1\n"));
    assert!(text_stdout.contains("real_frames=5\n"));
    assert!(text_stdout.contains("interpolated_frames=1\n"));
    assert!(text_stdout.contains("frame_generation_observed=true\n"));
    assert!(text_stdout.contains("average_fps=71.429\n"));

    let csv = run(&["telemetry-report", "--format", "csv"]);
    assert!(csv.status.success());
    let csv_stdout = stdout_of(&csv);
    assert_eq!(csv_stdout.lines().count(), 2);
    assert!(csv_stdout.ends_with(
        "5,1,true,0,71.429,14000,18000,18000,55.556,55.556,18000,2828.427,3000.000,3000,5000.000,5000\n"
    ));
}

#[test]
fn valid_manifest_fixture_is_accepted() {
    let path = fixture_str("valid-manifest.kv");
    let output = run(&["manifest", "validate", &path]);

    assert!(output.status.success());
    assert_eq!(
        stdout_of(&output),
        "command=manifest-validate\nstatus=valid\nversion=1\n"
    );
    assert_eq!(stderr_of(&output), "");
}

#[test]
fn invalid_manifest_fixture_is_rejected_with_nonzero_exit() {
    let path = fixture_str("invalid-manifest.kv");
    let output = run(&["manifest", "validate", &path]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout_of(&output), "");
    let stderr = stderr_of(&output);
    assert!(stderr.starts_with("error: "));
    assert!(stderr.contains("unsupported manifest version"));
}

#[test]
fn unknown_command_exits_nonzero() {
    let output = run(&["frobnicate"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout_of(&output), "");
    assert_eq!(stderr_of(&output), "error: unknown command: frobnicate\n");
}
