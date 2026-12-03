// SPDX-License-Identifier: MPL-2.0
//! F1 diagnostics overlay. Every number shown is a measurement; the label says
//! what was measured.
use everframe_math::Rect;
use everframe_render::{BitmapFont, Color, SoftwareRenderer};
use std::fmt::{self, Write};

/// Values shown by the overlay.
pub struct Diag<'a> {
    pub scenario: &'a str,
    pub fps: f32,
    pub one_percent_low: Option<f32>,
    pub frame_ms: f32,
    pub sim_ms: f32,
    pub render_ms: f32,
    pub present_ms: f32,
    pub width: i32,
    pub height: i32,
    pub scale: i32,
    pub sprites: u32,
    pub fb_bytes: usize,
    pub rss_bytes: Option<u64>,
    pub paused: bool,
    pub window: (u32, u32),
    pub focused: bool,
    pub mouse: Option<(i32, i32)>,
    pub png_images: usize,
    pub png_bytes: usize,
    pub bursts: usize,
}

/// Prints `N/A` for a missing value, otherwise the value scaled and suffixed.
struct Maybe(Option<f64>, &'static str);

impl fmt::Display for Maybe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(v) => write!(f, "{v:.1}{}", self.1),
            None => f.write_str("N/A"),
        }
    }
}

const ROWS: i32 = 11;
/// Widest line, in characters; sizes the translucent panel.
const COLS: i32 = 41;

/// Draws the panel. Owns one reusable text buffer, so a frame performs no
/// heap allocation once the buffer has grown to the longest line.
#[derive(Default)]
pub struct Overlay {
    line: String,
}

impl Overlay {
    /// Draws the panel in the top-left corner at `text_scale` (usually the render scale).
    pub fn draw(&mut self, r: &mut SoftwareRenderer, d: &Diag<'_>, text_scale: i32) {
        let s = text_scale.max(1);
        r.fill_rect(
            Rect::new(2 * s, 2 * s, (COLS * 6 + 4) * s, (ROWS * 9 + 4) * s),
            Color::rgba(8, 8, 20, 190),
        );
        let low = Maybe(d.one_percent_low.map(f64::from), "");
        let rss = Maybe(d.rss_bytes.map(|b| b as f64 / 1_048_576.0), " MIB");
        let paused = if d.paused { " PAUSED" } else { "" };
        let version = everframe_core::VERSION;

        self.put(
            r,
            0,
            s,
            format_args!("EVERFRAME {version} - SOFTWARE (CPU){paused}"),
        );
        self.put(r, 1, s, format_args!("FPS {:.1}   1% LOW {low}", d.fps));
        self.put(
            r,
            2,
            s,
            format_args!("FRAME {:.2} MS (INCL. PACING SLEEP)", d.frame_ms),
        );
        self.put(
            r,
            3,
            s,
            format_args!("SIM {:.3} MS   RENDER {:.3} MS", d.sim_ms, d.render_ms),
        );
        self.put(r, 4, s, format_args!("PRESENT {:.3} MS", d.present_ms));
        self.put(
            r,
            5,
            s,
            format_args!(
                "RES {}X{} (X{})   {}",
                d.width, d.height, d.scale, d.scenario
            ),
        );
        self.put(
            r,
            6,
            s,
            format_args!("SPRITES {}   FB {} KIB", d.sprites, d.fb_bytes / 1024),
        );
        self.put(r, 7, s, format_args!("RSS {rss}"));
        let focus = if d.focused { "FOCUS" } else { "NO FOCUS" };
        let (ww, wh) = d.window;
        match d.mouse {
            Some((x, y)) => self.put(
                r,
                8,
                s,
                format_args!("WIN {ww}X{wh} {focus}  MOUSE {x},{y}"),
            ),
            None => self.put(r, 8, s, format_args!("WIN {ww}X{wh} {focus}  MOUSE OUT")),
        }
        self.put(
            r,
            9,
            s,
            format_args!(
                "PNG {} ({} KIB)  BURSTS {} (CLICK)",
                d.png_images,
                d.png_bytes / 1024,
                d.bursts
            ),
        );
        self.put(r, 10, s, format_args!("F1 DIAG  F2 RES  P PAUSE  ESC QUIT"));
    }

    /// Formats one line into the reused buffer and draws it on `row`.
    fn put(&mut self, r: &mut SoftwareRenderer, row: i32, s: i32, args: fmt::Arguments<'_>) {
        self.line.clear();
        let _ = self.line.write_fmt(args); // writing to a String cannot fail
        r.draw_text(
            &BitmapFont::builtin(),
            &self.line,
            4 * s,
            (4 + row * 9) * s,
            Color::rgb(235, 245, 255),
            s,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diag() -> Diag<'static> {
        Diag {
            scenario: "TEST",
            fps: 60.0,
            one_percent_low: None,
            frame_ms: 16.6,
            sim_ms: 0.1,
            render_ms: 1.0,
            present_ms: 0.5,
            width: 320,
            height: 180,
            scale: 1,
            sprites: 12,
            fb_bytes: 230_400,
            rss_bytes: None,
            paused: false,
            window: (960, 540),
            focused: true,
            mouse: None,
            png_images: 2,
            png_bytes: 1024,
            bursts: 0,
        }
    }

    #[test]
    fn missing_values_print_na_not_zero() {
        assert_eq!(Maybe(None, "").to_string(), "N/A");
        assert_eq!(Maybe(Some(12.34), " X").to_string(), "12.3 X");
    }

    #[test]
    fn draws_inside_the_panel_without_panicking() {
        let mut r = SoftwareRenderer::new(320, 180).unwrap_or_else(|_| unreachable!());
        let mut o = Overlay::default();
        o.draw(&mut r, &diag(), 1);
        let lit = r
            .framebuffer()
            .pixels()
            .iter()
            .filter(|&&p| p != 0xFF00_0000)
            .count();
        assert!(
            lit > 500,
            "panel and text should cover many pixels, got {lit}"
        );
        // Panel is bounded: bottom-right corner stays untouched.
        assert_eq!(
            r.framebuffer().get(319, 179).map(|c| c.0),
            Some(0xFF00_0000)
        );
        // Tiny framebuffers and large scales must clip, not panic.
        let mut tiny = SoftwareRenderer::new(8, 8).unwrap_or_else(|_| unreachable!());
        o.draw(&mut tiny, &diag(), 3);
    }
}
