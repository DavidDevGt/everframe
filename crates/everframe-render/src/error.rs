// SPDX-License-Identifier: MPL-2.0
use everframe_math::Rect;
use std::fmt;

/// Errors produced by the renderer for invalid resources or arguments.
///
/// Drawing with valid arguments never fails; positions that fall outside the
/// framebuffer are clipped, not errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderError {
    /// Width or height is zero or larger than [`crate::MAX_DIMENSION`].
    InvalidDimensions {
        /// Requested width.
        width: i32,
        /// Requested height.
        height: i32,
    },
    /// The pixel vector length does not equal `width * height`.
    PixelCountMismatch {
        /// Expected number of pixels.
        expected: usize,
        /// Number of pixels supplied.
        actual: usize,
    },
    /// A source region is empty or not fully inside the sprite.
    RegionOutOfBounds {
        /// The offending region.
        region: Rect,
    },
    /// A rotation/scale/position argument is NaN, infinite or non-positive scale.
    InvalidTransform,
    /// Frame size is zero or does not evenly divide the sprite sheet.
    InvalidFrameSize {
        /// Frame width requested.
        frame_w: i32,
        /// Frame height requested.
        frame_h: i32,
    },
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimensions { width, height } => write!(
                f,
                "invalid dimensions {width}x{height} (each side must be 1..={})",
                crate::MAX_DIMENSION
            ),
            Self::PixelCountMismatch { expected, actual } => {
                write!(f, "pixel buffer has {actual} pixels, expected {expected}")
            }
            Self::RegionOutOfBounds { region } => write!(
                f,
                "source region ({}, {}, {}x{}) is empty or outside the sprite",
                region.x, region.y, region.w, region.h
            ),
            Self::InvalidTransform => {
                write!(
                    f,
                    "transform has a non-finite value or a non-positive scale"
                )
            }
            Self::InvalidFrameSize { frame_w, frame_h } => write!(
                f,
                "frame size {frame_w}x{frame_h} does not evenly divide the sprite sheet"
            ),
        }
    }
}

impl std::error::Error for RenderError {}
