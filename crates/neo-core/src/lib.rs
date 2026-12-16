// SPDX-License-Identifier: MIT OR Apache-2.0

//! Shared types, errors and invariants for the Epiphyllum Neo core.
//!
//! This crate is the dependency-free foundation of the emulator. It must not
//! depend on host APIs, graphics APIs, audio APIs, frontends or emulation
//! subsystems.
//!
//! Initial modules are intentionally small: they only establish contracts that
//! the target architecture already requires.

#![forbid(unsafe_code)]

pub mod error;
pub mod frame;

pub use error::{Error, Result};
pub use frame::{FrameKind, FrameSequence};
