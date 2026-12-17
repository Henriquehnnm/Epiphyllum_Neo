// SPDX-License-Identifier: MIT OR Apache-2.0

//! Observability foundation for Epiphyllum Neo.
//!
//! This crate provides the frame model, structured logging boundary and
//! performance metrics required before any emulator subsystem exists. It has no
//! host, graphics, audio or emulation dependency beyond the shared core types.
//!
//! Dominant rule: an interpolated frame is recorded and reported, but it never
//! counts as real emulator work in performance metrics.

#![forbid(unsafe_code)]

pub mod frame;
pub mod log;
pub mod metrics;
pub mod recorder;

pub use frame::{Backend, CaptureState, FallbackReason, FrameSample, Resolution};
pub use log::{LogLevel, LogRecord, LogSink, StderrLogSink};
pub use metrics::MetricsSummary;
pub use recorder::FrameRecorder;
