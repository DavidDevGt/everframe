// SPDX-License-Identifier: MPL-2.0
//! The demo's interactive layer, built entirely from **external PNG files**:
//! a cursor reticle and a click-spawned animated burst. It exercises the asset
//! store, spritesheet animation, mouse input and scaling. Benchmarks do not use
//! it, so their scenes stay identical across versions.
use everframe_assets::{Animator, AssetError, Clip, ImageHandle, ImageStore};
use everframe_math::Rect;
use everframe_render::{RenderError, SoftwareRenderer};
use std::path::{Path, PathBuf};

/// Frame size of `burst.png` (4 frames in one row).
const FRAME: i32 = 16;
const BURST: Clip = Clip {
    frames: &[0, 1, 2, 3],
    fps: 12,
    looping: false,
};
/// Bursts alive at once; a slot is recycled when full (no allocation after start).
const MAX_BURSTS: usize = 32;

struct Burst {
    x: i32,
    y: i32,
    anim: Animator,
}

pub struct Playground {
    store: ImageStore,
    cursor: ImageHandle,
    burst: ImageHandle,
    bursts: Vec<Burst>,
    next_slot: usize,
}

/// Directory holding the demo assets: `--assets`, else `assets/` beside the
/// binary, else `./assets`, else the source tree's copy.
pub fn assets_dir(arg: Option<&str>) -> PathBuf {
    if let Some(dir) = arg {
        return PathBuf::from(dir);
    }
    let beside_exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("assets")));
    let candidates = [
        beside_exe,
        Some(PathBuf::from("assets")),
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")),
    ];
    let mut fallback = PathBuf::from("assets");
    for dir in candidates.into_iter().flatten() {
        if dir.join("cursor.png").is_file() {
            return dir;
        }
        fallback = dir;
    }
    fallback
}

impl Playground {
    /// Loads `cursor.png` and `burst.png` from `dir`, validating the burst sheet layout.
    pub fn load(dir: &Path) -> Result<Self, AssetError> {
        let mut store = ImageStore::default();
        let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let cursor = store.load(&path("cursor.png"))?;
        let burst = store.load(&path("burst.png"))?;
        let sheet_ok = store
            .get(burst)
            .is_some_and(|s| s.height() == FRAME && s.width() == FRAME * BURST.frames.len() as i32);
        if !sheet_ok {
            return Err(AssetError::Decode {
                name: path("burst.png"),
                reason: format!("expected a {}x{FRAME} sheet of 4 frames", FRAME * 4),
            });
        }
        Ok(Self {
            store,
            cursor,
            burst,
            bursts: Vec::with_capacity(MAX_BURSTS),
            next_slot: 0,
        })
    }

    /// Starts a burst centred on framebuffer pixel `(x, y)`.
    pub fn spawn(&mut self, x: i32, y: i32) {
        let b = Burst {
            x,
            y,
            anim: Animator::new(),
        };
        if self.bursts.len() < MAX_BURSTS {
            self.bursts.push(b);
        } else if let Some(slot) = self.bursts.get_mut(self.next_slot) {
            *slot = b;
            self.next_slot = (self.next_slot + 1) % MAX_BURSTS;
        }
    }

    /// Advances animations by one fixed simulation step and drops finished bursts.
    pub fn step(&mut self, dt_ns: u64) {
        for b in &mut self.bursts {
            b.anim.advance(dt_ns);
        }
        self.bursts.retain(|b| !b.anim.finished(&BURST));
    }

    pub fn active_bursts(&self) -> usize {
        self.bursts.len()
    }

    pub fn image_count(&self) -> usize {
        self.store.len()
    }

    pub fn image_bytes(&self) -> usize {
        self.store.pixel_bytes()
    }

    /// Draws bursts, then the cursor reticle at `cursor` when it is over the picture.
    pub fn draw(
        &self,
        r: &mut SoftwareRenderer,
        scale: i32,
        cursor: Option<(i32, i32)>,
    ) -> Result<(), RenderError> {
        let s = scale.max(1);
        let area =
            |x: i32, y: i32| Rect::new(x - FRAME / 2 * s, y - FRAME / 2 * s, FRAME * s, FRAME * s);
        if let Some(sheet) = self.store.get(self.burst) {
            for b in &self.bursts {
                let f = FRAME * b.anim.frame(&BURST) as i32;
                r.draw_sprite_scaled(sheet, Rect::new(f, 0, FRAME, FRAME), area(b.x, b.y), false)?;
            }
        }
        if let (Some(sprite), Some((x, y))) = (self.store.get(self.cursor), cursor) {
            r.draw_sprite_scaled(sprite, sprite.bounds(), area(x, y), false)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
    }

    #[test]
    fn shipped_assets_load_and_animate_to_completion() -> Result<(), Box<dyn std::error::Error>> {
        let mut p = Playground::load(&dir())?;
        assert_eq!(p.image_count(), 2);
        p.spawn(10, 10);
        assert_eq!(p.active_bursts(), 1);
        for _ in 0..30 {
            p.step(16_666_667);
        }
        assert_eq!(
            p.active_bursts(),
            0,
            "a 4-frame clip at 12 fps ends within 0.5 s"
        );
        Ok(())
    }

    #[test]
    fn burst_pool_is_bounded() -> Result<(), Box<dyn std::error::Error>> {
        let mut p = Playground::load(&dir())?;
        for i in 0..(MAX_BURSTS as i32 * 3) {
            p.spawn(i, i);
        }
        assert_eq!(p.active_bursts(), MAX_BURSTS);
        Ok(())
    }

    #[test]
    fn draws_inside_a_small_framebuffer_and_marks_cursor() -> Result<(), Box<dyn std::error::Error>>
    {
        let p = Playground::load(&dir())?;
        let mut r = SoftwareRenderer::new(64, 64)?;
        r.begin_frame();
        p.draw(&mut r, 1, Some((32, 32)))?;
        assert!(r.framebuffer().pixels().iter().any(|&px| px != 0xFF00_0000));
        p.draw(&mut r, 3, Some((-50, 9999)))?; // off-screen must clip, not fail
        Ok(())
    }

    #[test]
    fn missing_directory_is_a_clear_error() {
        let err = Playground::load(Path::new("no/such/dir"))
            .err()
            .map(|e| e.to_string());
        assert!(err.is_some_and(|m| m.contains("cursor.png")));
    }
}
