// SPDX-License-Identifier: MIT OR Apache-2.0

//! Core error and result types.
//!
//! These types are intentionally allocation-free and do not depend on host
//! emulation subsystems.

use core::fmt;

/// Failure modes shared by the Neo core.
///
/// The variants are deliberately static so that early core contracts can stay
/// allocation-free and deterministic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The core received data that violates a documented invariant.
    InvalidData(&'static str),

    /// The requested operation is outside the current core contract.
    Unsupported(&'static str),
}

impl Error {
    /// Returns `true` when the error reports invalid core data.
    #[must_use]
    pub const fn is_invalid_data(&self) -> bool {
        matches!(self, Self::InvalidData(_))
    }

    /// Returns `true` when the error reports an unsupported operation.
    #[must_use]
    pub const fn is_unsupported(&self) -> bool {
        matches!(self, Self::Unsupported(_))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidData(detail) => write!(f, "invalid core data: {detail}"),
            Self::Unsupported(detail) => write!(f, "unsupported core operation: {detail}"),
        }
    }
}

impl core::error::Error for Error {}

/// Shared result type for the Neo core.
pub type Result<T> = core::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn classifies_invalid_data_errors() {
        let error = Error::InvalidData("bad range");

        assert!(error.is_invalid_data());
        assert!(!error.is_unsupported());
    }

    #[test]
    fn classifies_unsupported_errors() {
        let error = Error::Unsupported("not implemented");

        assert!(error.is_unsupported());
        assert!(!error.is_invalid_data());
    }

    #[test]
    fn renders_stable_error_text() {
        let invalid = Error::InvalidData("bad range").to_string();
        let unsupported = Error::Unsupported("no backend").to_string();

        assert_eq!(invalid, "invalid core data: bad range");
        assert_eq!(unsupported, "unsupported core operation: no backend");
    }
}
