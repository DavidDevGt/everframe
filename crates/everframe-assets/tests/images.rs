// SPDX-License-Identifier: MPL-2.0
//! Image loading and store behaviour, using only the public API.
#![allow(clippy::expect_used)]
use everframe_assets::{decode_png, AssetError, ImageStore, Limits};
use std::path::PathBuf;

fn encode(w: u32, h: u32, color: png::ColorType, depth: png::BitDepth, data: &[u8]) -> Vec<u8> {
    encode_with(w, h, color, depth, data, |_| {})
}

fn encode_with(
    w: u32,
    h: u32,
    color: png::ColorType,
    depth: png::BitDepth,
    data: &[u8],
    setup: impl FnOnce(&mut png::Encoder<'_, &mut Vec<u8>>),
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(color);
    enc.set_depth(depth);
    setup(&mut enc);
    let mut writer = enc.write_header().expect("header");
    writer.write_image_data(data).expect("data");
    writer.finish().expect("finish");
    out
}

fn rgba_2x1() -> Vec<u8> {
    encode(
        2,
        1,
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        &[10, 20, 30, 40, 255, 0, 0, 255],
    )
}

fn tmp(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("images");
    std::fs::create_dir_all(&dir).expect("tmp dir");
    dir.join(name)
}

#[test]
fn rgba_maps_to_argb_straight_alpha() {
    let s = decode_png("t", &rgba_2x1(), &Limits::default()).expect("decode");
    assert_eq!((s.width(), s.height()), (2, 1));
    assert_eq!(s.pixels(), &[0x280A141E, 0xFFFF0000]);
}

#[test]
fn gray_gray_alpha_rgb_and_16bit() {
    let l = Limits::default();
    let g = encode(1, 1, png::ColorType::Grayscale, png::BitDepth::Eight, &[7]);
    assert_eq!(decode_png("g", &g, &l).expect("g").pixels(), &[0xFF070707]);
    let ga = encode(
        1,
        1,
        png::ColorType::GrayscaleAlpha,
        png::BitDepth::Eight,
        &[9, 128],
    );
    assert_eq!(
        decode_png("ga", &ga, &l).expect("ga").pixels(),
        &[0x80090909]
    );
    let rgb = encode(1, 1, png::ColorType::Rgb, png::BitDepth::Eight, &[1, 2, 3]);
    assert_eq!(
        decode_png("rgb", &rgb, &l).expect("rgb").pixels(),
        &[0xFF010203]
    );
    let deep = encode(
        1,
        1,
        png::ColorType::Rgb,
        png::BitDepth::Sixteen,
        &[0xAB, 0xCD, 0x12, 0x34, 0xFF, 0x00],
    );
    assert_eq!(
        decode_png("16", &deep, &l).expect("16").pixels(),
        &[0xFFAB12FF]
    );
}

#[test]
fn indexed_with_transparency_and_low_bit_depth() {
    // 2-bit palette, 4 pixels in one row: indices 0,1,2,3 packed as 00 01 10 11.
    let png = encode_with(
        4,
        1,
        png::ColorType::Indexed,
        png::BitDepth::Two,
        &[0b0001_1011],
        |e| {
            e.set_palette(vec![0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255]);
            e.set_trns(vec![0, 128]);
        },
    );
    let s = decode_png("p", &png, &Limits::default()).expect("decode");
    assert_eq!(
        s.pixels(),
        &[0x00000000, 0x80FF0000, 0xFF00FF00, 0xFF0000FF]
    );
}

#[test]
fn corrupt_and_truncated_data_is_an_error_not_a_panic() {
    let l = Limits::default();
    for bytes in [&b""[..], b"not a png at all", &[0x89, b'P', b'N', b'G']] {
        assert!(matches!(
            decode_png("bad", bytes, &l),
            Err(AssetError::Decode { .. })
        ));
    }
    let good = rgba_2x1();
    for cut in [8, 20, good.len() - 5] {
        let r = decode_png("cut", &good[..cut], &l);
        assert!(
            matches!(r, Err(AssetError::Decode { .. })),
            "cut at {cut}: {r:?}"
        );
    }
    let mut flipped = good.clone();
    let mid = flipped.len() / 2;
    flipped[mid] ^= 0xFF; // damage IDAT or its CRC
    assert!(decode_png("flip", &flipped, &l).is_err());
}

#[test]
fn oversize_images_are_rejected_from_the_header() {
    let tight = Limits {
        max_side: 8,
        max_pixels: 40,
        max_file_bytes: 1 << 20,
    };
    let wide = encode(
        9,
        1,
        png::ColorType::Grayscale,
        png::BitDepth::Eight,
        &[0; 9],
    );
    assert!(matches!(
        decode_png("wide", &wide, &tight),
        Err(AssetError::TooLarge {
            width: 9,
            height: 1,
            ..
        })
    ));
    let many = encode(
        8,
        8,
        png::ColorType::Grayscale,
        png::BitDepth::Eight,
        &[0; 64],
    );
    assert!(matches!(
        decode_png("many", &many, &tight),
        Err(AssetError::TooLarge { .. })
    ));
    let ok = encode(
        8,
        5,
        png::ColorType::Grayscale,
        png::BitDepth::Eight,
        &[0; 40],
    );
    assert!(decode_png("ok", &ok, &tight).is_ok());
}

#[test]
fn store_reports_missing_file_clearly() {
    let mut store = ImageStore::default();
    let err = store.load("definitely/missing.png").expect_err("missing");
    assert!(matches!(err, AssetError::Io { .. }));
    assert!(err.to_string().contains("definitely/missing.png"));
    assert!(store.is_empty());
}

#[test]
fn store_rejects_corrupt_and_oversized_files_without_storing() {
    let bad = tmp("corrupt.png");
    std::fs::write(&bad, b"garbage").expect("write");
    let mut store = ImageStore::default();
    assert!(matches!(
        store.load(bad.to_str().expect("utf8")),
        Err(AssetError::Decode { .. })
    ));
    let mut small = ImageStore::new(Limits {
        max_file_bytes: 10,
        ..Limits::default()
    });
    let good = tmp("good_small_limit.png");
    std::fs::write(&good, rgba_2x1()).expect("write");
    assert!(matches!(
        small.load(good.to_str().expect("utf8")),
        Err(AssetError::FileTooLarge { .. })
    ));
    assert!(store.is_empty() && small.is_empty());
}

#[test]
fn identical_files_share_one_image_and_release_is_counted() {
    let path = tmp("shared.png");
    std::fs::write(&path, rgba_2x1()).expect("write");
    let p = path.to_str().expect("utf8");
    // Same file spelled two ways.
    let alt = format!(
        "{}/../images/shared.png",
        path.parent().expect("dir").display()
    );

    let mut store = ImageStore::default();
    let a = store.load(p).expect("load");
    let b = store.load(&alt).expect("load alt");
    assert_eq!(a, b, "one decoded image for one file");
    assert_eq!(store.len(), 1);
    assert_eq!(store.pixel_bytes(), 8);
    assert_eq!(store.get(a).map(|s| s.width()), Some(2));

    assert!(!store.release(a), "one reference remains");
    assert!(store.get(b).is_some());
    assert!(store.release(b), "last reference frees");
    assert!(store.get(a).is_none(), "handle is stale");
    assert!(store.is_empty() && store.pixel_bytes() == 0);
    assert!(!store.release(a), "double release is harmless");
}

#[test]
fn reused_slot_does_not_resurrect_old_handle() {
    let mut store = ImageStore::default();
    let old = store.load_memory("one", &rgba_2x1()).expect("load");
    assert!(store.release(old));
    let new = store.load_memory("two", &rgba_2x1()).expect("load");
    assert_ne!(old, new);
    assert!(store.get(old).is_none());
    assert!(store.get(new).is_some());
}

#[test]
fn memory_loads_dedupe_by_key() {
    let mut store = ImageStore::default();
    let a = store.load_memory("embedded:x", &rgba_2x1()).expect("a");
    let b = store
        .load_memory("embedded:x", &[])
        .expect("cached, bytes unused");
    assert_eq!(a, b);
    assert!(store.load_memory("embedded:bad", b"nope").is_err());
    assert_eq!(store.len(), 1);
}
