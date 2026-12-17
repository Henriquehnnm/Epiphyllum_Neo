// SPDX-License-Identifier: MIT OR Apache-2.0

//! Minimal Epiphyllum Neo command-line interface.
//!
//! The command parser is deterministic and has no third-party dependency.

#![forbid(unsafe_code)]

use core::fmt;
use std::ffi::OsString;
use std::process::ExitCode;

const USAGE: &str = "\
neo-cli - Epiphyllum Neo command-line tools

USAGE:
    neo-cli <COMMAND> [ARGS...]

COMMANDS:
    doctor      Show environment and build information
    version     Show the neo-cli version
    help        Show this help text
";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Doctor,
    Help,
    Version,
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
    Ok(execute(&command))
}

fn parse_args(args: &[OsString]) -> Result<Command, CliError> {
    let Some(first) = args.first() else {
        return Err(CliError::new("missing command; run `neo-cli help`"));
    };
    let command = first
        .to_str()
        .ok_or_else(|| CliError::new("command is not valid UTF-8"))?;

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
        _ => Err(CliError::new(format!("unknown command: {command}"))),
    }
}

fn ensure_no_extra_args(args: &[OsString], command: &str) -> Result<(), CliError> {
    if args.len() > 1 {
        return Err(CliError::new(format!("{command} accepts no arguments")));
    }
    Ok(())
}

fn execute(command: &Command) -> String {
    match command {
        Command::Doctor => render_doctor(),
        Command::Help => USAGE.to_owned(),
        Command::Version => format!("neo-cli {}\n", env!("CARGO_PKG_VERSION")),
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

#[cfg(test)]
mod tests {
    use super::{CliError, Command, dispatch, parse_args};
    use std::ffi::OsString;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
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
    fn help_lists_initial_commands() {
        let output = dispatch(args(&["help"])).expect("help output");
        assert!(output.contains("doctor"));
        assert!(output.contains("version"));
        assert!(output.contains("help"));
    }
}
