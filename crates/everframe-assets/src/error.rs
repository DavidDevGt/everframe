// SPDX-License-Identifier: MPL-2.0
use std::fmt;
use std::io;

/// Why an image could not be loaded. Every message names the file (or key),
/// what was wrong and what to do about it. Bad files never panic.
#[derive(Debug)]
pub enum AssetError {
    /// The file could not be read.
    Io {
        /// Path as given by the caller.
        path: String,
        /// Underlying OS error.
        source: io::Error,
    },
    /// The file is larger than [`crate::Limits::max_file_bytes`].
    FileTooLarge {
        /// Path or key.
        name: String,
        /// Size on disk.
        bytes: u64,
        /// Configured maximum.
        max: u64,
    },
    /// The bytes are not a valid PNG (wrong signature, corrupt or truncated data).
    Decode {
        /// Path or key.
        name: String,
        /// Decoder message.
        reason: String,
    },
    /// The image is larger than the configured limits (checked from the header,
    /// **before** any pixel memory is allocated).
    TooLarge {
        /// Path or key.
        name: String,
        /// Declared width.
        width: u32,
        /// Declared height.
        height: u32,
        /// Maximum accepted width or height.
        max_side: u32,
        /// Maximum accepted pixel count.
        max_pixels: u64,
    },
    /// The image has zero width or height.
    Empty {
        /// Path or key.
        name: String,
    },
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "cannot read '{path}': {source} (check the path and permissions)")
            }
            Self::FileTooLarge { name, bytes, max } => write!(
                f,
                "'{name}' is {bytes} bytes, above the {max}-byte limit; use a smaller image or raise Limits::max_file_bytes"
            ),
            Self::Decode { name, reason } => write!(
                f,
                "'{name}' is not a valid PNG: {reason} (re-export it as a standard PNG)"
            ),
            Self::TooLarge { name, width, height, max_side, max_pixels } => write!(
                f,
                "'{name}' is {width}x{height}; the limits are {max_side} per side and {max_pixels} pixels in total"
            ),
            Self::Empty { name } => write!(f, "'{name}' has zero width or height"),
        }
    }
}

impl std::error::Error for AssetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
