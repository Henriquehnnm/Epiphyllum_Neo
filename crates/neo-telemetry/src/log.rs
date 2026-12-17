// SPDX-License-Identifier: MIT OR Apache-2.0

//! Structured logging boundary.
//!
//! This is intentionally an internal boundary now. A concrete tracing stack is
//! selected only when the CLI and differential harness are implemented; the
//! contract is small enough to stay allocation-free on the hot path.

use core::fmt;

/// Severity of a structured log record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    /// Very fine-grained diagnostic events.
    Trace,

    /// Diagnostic events useful while developing a subsystem.
    Debug,

    /// Normal lifecycle event.
    Info,

    /// Recoverable condition that deserves attention.
    Warn,

    /// Error that changes observable behavior.
    Error,
}

impl LogLevel {
    /// Returns a stable identifier for reports.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Trace => "trace",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One structured log record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogRecord<'a> {
    /// Severity of the record.
    pub level: LogLevel,

    /// Stable subsystem or module target.
    pub target: &'a str,

    /// Human-readable message.
    pub message: &'a str,
}

impl<'a> LogRecord<'a> {
    /// Creates a new structured record.
    #[must_use]
    pub const fn new(level: LogLevel, target: &'a str, message: &'a str) -> Self {
        Self {
            level,
            target,
            message,
        }
    }
}

/// Destination for structured records.
pub trait LogSink {
    /// Records one structured event.
    fn record(&self, record: &LogRecord<'_>);
}

/// Sink that writes to standard error.
#[derive(Debug, Clone, Copy, Default)]
pub struct StderrLogSink;

impl LogSink for StderrLogSink {
    fn record(&self, record: &LogRecord<'_>) {
        eprintln!(
            "level={} target={} message={}",
            record.level, record.target, record.message
        );
    }
}

#[cfg(test)]
mod tests {
    use core::cell::RefCell;

    use super::{LogLevel, LogRecord, LogSink};

    struct MemorySink {
        records: RefCell<Vec<String>>,
    }

    impl MemorySink {
        fn new() -> Self {
            Self {
                records: RefCell::new(Vec::new()),
            }
        }
    }

    impl LogSink for MemorySink {
        fn record(&self, record: &LogRecord<'_>) {
            self.records.borrow_mut().push(format!(
                "{}:{}:{}",
                record.level, record.target, record.message
            ));
        }
    }

    #[test]
    fn records_stable_structured_events() {
        let sink = MemorySink::new();
        let record = LogRecord::new(LogLevel::Info, "neo.telemetry", "initialized");

        sink.record(&record);

        let records = sink.records.borrow();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0], "info:neo.telemetry:initialized");
    }

    #[test]
    fn levels_have_stable_names() {
        assert_eq!(LogLevel::Warn.as_str(), "warn");
        assert_eq!(LogLevel::Error.as_str(), "error");
    }
}
