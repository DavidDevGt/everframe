// SPDX-License-Identifier: MPL-2.0
//! PNG decoding into [`Sprite`]s, with hard limits applied before allocation.
use crate::AssetError;
use everframe_render::Sprite;
use std::io::Cursor;

/// Bounds applied to every image. Defaults suit a 512 MB device: a worst-case
/// image is 4 MiB of pixels = 16 MiB of sprite memory, plus a transient decode buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum width and maximum height.
    pub max_side: u32,
    /// Maximum `width * height`.
    pub max_pixels: u64,
    /// Maximum size of the encoded file.
    pub max_file_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_side: 4096,
            max_pixels: 4 * 1024 * 1024,
            max_file_bytes: 16 * 1024 * 1024,
        }
    }
}

/// Decodes PNG `bytes` into a straight-alpha `0xAARRGGBB` [`Sprite`].
///
/// Accepts grayscale, gray+alpha, RGB, RGBA and indexed (with `tRNS`) at any
/// bit depth, interlaced or not; 16-bit channels are reduced to 8. The header
/// is validated against `limits` before the pixel buffer is allocated.
/// `name` only labels error messages.
///
/// # Errors
/// [`AssetError`] for corrupt data, empty images and images over `limits`.
pub fn decode_png(name: &str, bytes: &[u8], limits: &Limits) -> Result<Sprite, AssetError> {
    let decode = |e: png::DecodingError| AssetError::Decode {
        name: name.to_string(),
        reason: e.to_string(),
    };
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    decoder.set_limits(png::Limits {
        bytes: usize::try_from(limits.max_pixels.saturating_mul(8)).unwrap_or(usize::MAX),
    });
    let mut reader = decoder.read_info().map_err(decode)?;
    let (w, h) = {
        let info = reader.info();
        (info.width, info.height)
    };
    if w == 0 || h == 0 {
        return Err(AssetError::Empty {
            name: name.to_string(),
        });
    }
    if w > limits.max_side || h > limits.max_side || u64::from(w) * u64::from(h) > limits.max_pixels
    {
        return Err(AssetError::TooLarge {
            name: name.to_string(),
            width: w,
            height: h,
            max_side: limits.max_side,
            max_pixels: limits.max_pixels,
        });
    }
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| AssetError::Decode {
            name: name.to_string(),
            reason: "decoded size overflows".to_string(),
        })?;
    let mut buf = vec![0u8; size];
    let frame = reader.next_frame(&mut buf).map_err(decode)?;
    let data = buf.get(..frame.buffer_size()).unwrap_or(&[]);

    let pixel = |c: &[u8]| -> u32 {
        match *c {
            [g] => argb(255, g, g, g),
            [g, a] => argb(a, g, g, g),
            [r, g, b] => argb(255, r, g, b),
            [r, g, b, a] => argb(a, r, g, b),
            _ => 0,
        }
    };
    let channels = frame.color_type.samples();
    if channels == 0 || channels > 4 || frame.bit_depth != png::BitDepth::Eight {
        return Err(AssetError::Decode {
            name: name.to_string(),
            reason: format!(
                "unsupported layout {:?}/{:?}",
                frame.color_type, frame.bit_depth
            ),
        });
    }
    let pixels: Vec<u32> = data.chunks_exact(channels).map(pixel).collect();
    Sprite::new(w as i32, h as i32, pixels).map_err(|e| AssetError::Decode {
        name: name.to_string(),
        reason: e.to_string(),
    })
}

const fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    (a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32
}
