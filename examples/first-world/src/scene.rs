// SPDX-License-Identifier: MPL-2.0
//! "The First World": simulation and layered rendering.
//!
//! Coordinates are in *virtual pixels* on a 320x180 canvas. Rendering at
//! integer scale `s` multiplies every position and size by `s`, so the three
//! internal resolutions (1x/2x/3x) show the same picture with different CPU cost.
use everframe_assets::{art, Animator, Clip};
use everframe_core::Rng;
use everframe_math::{Rect, Vec2};
use everframe_render::{Color, RenderError, SoftwareRenderer, Sprite, Spritesheet};

/// Virtual canvas width.
pub const VW: i32 = 320;
/// Virtual canvas height.
pub const VH: i32 = 180;
/// World width in virtual pixels.
pub const WORLD_W: i32 = 1280;
/// Y of the walkable ground surface.
pub const GROUND_Y: f32 = 140.0;

const COIN: Clip = Clip {
    frames: &[0, 1, 2, 3],
    fps: 8,
    looping: true,
};
const AMBIENT_FIREFLIES: u32 = 24;

/// Sprites shared by every scenario.
pub struct Assets {
    character: Spritesheet,
    grass: Sprite,
    dirt: Sprite,
    tree: Sprite,
    bush: Sprite,
    flowers: Vec<Sprite>,
    tuft: Sprite,
    cloud: Sprite,
    hills_far: Sprite,
    hills_near: Sprite,
    coin: Spritesheet,
    glow_firefly: Sprite,
    glow_dust: Sprite,
    glow_orbs: Vec<Sprite>,
}

impl Assets {
    /// Generates all procedural art.
    ///
    /// # Errors
    /// Propagates [`RenderError`] from sprite generation.
    pub fn generate() -> Result<Self, RenderError> {
        Ok(Self {
            character: art::character_sheet()?,
            grass: art::tile_grass()?,
            dirt: art::tile_dirt()?,
            tree: art::tree()?,
            bush: art::bush()?,
            flowers: (0..4).map(art::flower).collect::<Result<_, _>>()?,
            tuft: art::grass_tuft()?,
            cloud: art::cloud()?,
            hills_far: art::hills(
                320,
                90,
                Color::rgb(92, 70, 128),
                Color::rgb(150, 110, 150),
                11,
            )?,
            hills_near: art::hills(
                320,
                80,
                Color::rgb(46, 98, 92),
                Color::rgb(96, 160, 110),
                29,
            )?,
            coin: art::coin_sheet()?,
            glow_firefly: art::glow(16, Color::rgb(255, 236, 120))?,
            glow_dust: art::glow(8, Color::rgba(230, 220, 200, 200))?,
            glow_orbs: [
                Color::rgb(90, 220, 255),
                Color::rgb(255, 110, 200),
                Color::rgb(255, 170, 70),
            ]
            .into_iter()
            .map(|c| art::glow(16, c))
            .collect::<Result<_, _>>()?,
        })
    }
}

/// One tick of control input.
#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    /// Move left.
    pub left: bool,
    /// Move right.
    pub right: bool,
    /// Jump (edge, consumed by the caller).
    pub jump: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Walk,
    Air,
}

struct Player {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    on_ground: bool,
    facing_left: bool,
    state: State,
    anim: Animator,
}

#[derive(Clone, Copy)]
enum Kind {
    Dust,
    Firefly,
    Orb,
}

#[derive(Clone, Copy)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    phase: f32,
    kind: Kind,
    tint: u8,
}

struct Critter {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    angle: f32,
    spin: f32,
    scale: f32,
    anim: Animator,
}

#[derive(Clone, Copy)]
enum DecorKind {
    Tree,
    Bush,
    Flower(u8),
    Tuft,
}

struct Decor {
    kind: DecorKind,
    x: i32,
}

struct Cloud {
    x: f32,
    y: i32,
    speed: f32,
}

/// Workload description for a scenario.
#[derive(Clone, Copy, Debug)]
pub struct Workload {
    /// Animated, scaled/rotated sprites drawn in screen space.
    pub critters: u32,
    /// Glowing, translucent orb particles (in addition to ambient fireflies).
    pub orbs: u32,
}

/// The whole simulated world.
pub struct World {
    player: Player,
    platforms: Vec<Rect>,
    decor: Vec<Decor>,
    clouds: Vec<Cloud>,
    particles: Vec<Particle>,
    n_fireflies: u32,
    n_orbs: u32,
    target_orbs: u32,
    critters: Vec<Critter>,
    camera_x: f32,
    tick: u64,
    rng: Rng,
}

impl World {
    /// Builds the world deterministically from `seed`.
    pub fn new(seed: u32, workload: Workload) -> Self {
        let mut rng = Rng::new(seed);
        let platforms = vec![
            Rect::new(200, 108, 64, 8),
            Rect::new(300, 86, 48, 8),
            Rect::new(430, 112, 80, 8),
            Rect::new(560, 90, 64, 8),
            Rect::new(700, 110, 96, 8),
            Rect::new(840, 84, 48, 8),
            Rect::new(960, 106, 80, 8),
        ];
        let mut decor = Vec::new();
        let mut x = 30;
        while x < WORLD_W - 20 {
            match rng.below(10) {
                0..=2 => decor.push(Decor {
                    kind: DecorKind::Tree,
                    x,
                }),
                3..=4 => decor.push(Decor {
                    kind: DecorKind::Bush,
                    x,
                }),
                5..=7 => decor.push(Decor {
                    kind: DecorKind::Flower(rng.below(4) as u8),
                    x,
                }),
                _ => decor.push(Decor {
                    kind: DecorKind::Tuft,
                    x,
                }),
            }
            x += 14 + rng.below(40) as i32;
        }
        let clouds = (0..8)
            .map(|i| Cloud {
                x: i as f32 * 90.0 + rng.range_f32(0.0, 40.0),
                y: 14 + rng.below(50) as i32,
                speed: rng.range_f32(2.0, 7.0),
            })
            .collect();
        let capacity = (AMBIENT_FIREFLIES + workload.orbs + 64) as usize;
        let critters = (0..workload.critters)
            .map(|_| {
                let mut anim = Animator::new();
                anim.advance(rng.below(1_000_000_000).into());
                Critter {
                    x: rng.range_f32(0.0, (VW - 12) as f32),
                    y: rng.range_f32(0.0, (VH - 52) as f32),
                    vx: rng.range_f32(-40.0, 40.0),
                    vy: rng.range_f32(-40.0, 40.0),
                    angle: rng.range_f32(0.0, std::f32::consts::TAU),
                    spin: rng.range_f32(-3.0, 3.0),
                    scale: rng.range_f32(0.75, 1.5),
                    anim,
                }
            })
            .collect();
        Self {
            player: Player {
                x: 60.0,
                y: GROUND_Y,
                vx: 0.0,
                vy: 0.0,
                on_ground: true,
                facing_left: false,
                state: State::Idle,
                anim: Animator::new(),
            },
            platforms,
            decor,
            clouds,
            particles: Vec::with_capacity(capacity),
            n_fireflies: 0,
            n_orbs: 0,
            target_orbs: workload.orbs,
            critters,
            camera_x: 0.0,
            tick: 0,
            rng,
        }
    }

    /// Number of live particles.
    #[cfg(test)]
    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }

    /// Hero horizontal position (for tests and diagnostics).
    #[cfg(test)]
    pub fn player_x(&self) -> f32 {
        self.player.x
    }

    /// Hero feet Y.
    #[cfg(test)]
    pub fn player_y(&self) -> f32 {
        self.player.y
    }

    /// Camera left edge in world pixels.
    #[cfg(test)]
    pub fn camera_x(&self) -> f32 {
        self.camera_x
    }

    /// Live-count of kinds that are kept at a target population (dust is not).
    fn population(&mut self, kind: Kind) -> Option<&mut u32> {
        match kind {
            Kind::Firefly => Some(&mut self.n_fireflies),
            Kind::Orb => Some(&mut self.n_orbs),
            Kind::Dust => None,
        }
    }

    fn spawn(&mut self, p: Particle) {
        // Capacity is reserved up front; never grow in the frame path.
        if self.particles.len() < self.particles.capacity() {
            if let Some(n) = self.population(p.kind) {
                *n += 1;
            }
            self.particles.push(p);
        }
    }

    fn dust(&mut self, n: u32) {
        for _ in 0..n {
            let (vx, vy) = (
                self.rng.range_f32(-25.0, 25.0),
                self.rng.range_f32(-30.0, -5.0),
            );
            let max_life = self.rng.range_f32(0.25, 0.5);
            let (x, y) = (self.player.x, self.player.y - 1.0);
            self.spawn(Particle {
                x,
                y,
                vx,
                vy,
                life: max_life,
                max_life,
                phase: 0.0,
                kind: Kind::Dust,
                tint: 0,
            });
        }
    }

    /// Advances the world by one fixed step of `dt_ns` nanoseconds.
    ///
    /// Never reads the clock: all time comes from `dt_ns`, all randomness from
    /// the seeded RNG, so identical inputs give identical worlds.
    pub fn step(&mut self, c: Controls, dt_ns: u64) {
        let dt = dt_ns as f32 / 1e9;
        self.tick += 1;

        // --- hero ---
        let dir = i32::from(c.right) - i32::from(c.left);
        let target = dir as f32 * 90.0;
        let p = &mut self.player;
        p.vx += (target - p.vx) * (14.0 * dt).min(1.0);
        let jumped = c.jump && p.on_ground;
        if jumped {
            p.vy = -250.0;
            p.on_ground = false;
        }
        p.vy = (p.vy + 700.0 * dt).min(420.0);
        let prev_feet = p.y;
        p.x = (p.x + p.vx * dt).clamp(12.0, (WORLD_W - 12) as f32);
        p.y += p.vy * dt;
        let was_airborne = !p.on_ground;
        let impact = p.vy;
        p.on_ground = false;
        if p.vy >= 0.0 {
            for r in &self.platforms {
                let top = r.y as f32;
                if prev_feet <= top + 0.01
                    && p.y >= top
                    && p.x >= r.x as f32 - 4.0
                    && p.x <= r.right() as f32 + 4.0
                {
                    p.y = top;
                    p.vy = 0.0;
                    p.on_ground = true;
                }
            }
            if p.y >= GROUND_Y {
                p.y = GROUND_Y;
                p.vy = 0.0;
                p.on_ground = true;
            }
        }
        if p.vx.abs() > 5.0 {
            p.facing_left = p.vx < 0.0;
        }
        let state = if !p.on_ground {
            State::Air
        } else if p.vx.abs() > 10.0 {
            State::Walk
        } else {
            State::Idle
        };
        if state != p.state {
            p.state = state;
            p.anim.restart();
        }
        p.anim.advance(dt_ns);
        let (landed, walking) = (
            was_airborne && p.on_ground && impact > 120.0,
            p.on_ground && state == State::Walk,
        );
        if jumped || landed {
            self.dust(6);
        } else if walking && self.tick.is_multiple_of(7) {
            self.dust(1);
        }

        // --- camera ---
        let want = (self.player.x - VW as f32 * 0.5).clamp(0.0, (WORLD_W - VW) as f32);
        self.camera_x += (want - self.camera_x) * (6.0 * dt).min(1.0);

        // --- clouds ---
        for cl in &mut self.clouds {
            cl.x += cl.speed * dt;
        }

        // --- particles ---
        self.keep_ambient_populations();
        let t = self.tick as f32 * dt;
        let mut i = self.particles.len();
        while i > 0 {
            i -= 1;
            let mut q = self.particles[i];
            q.life -= dt;
            if q.life <= 0.0 {
                if let Some(n) = self.population(q.kind) {
                    *n -= 1;
                }
                self.particles.swap_remove(i);
                continue;
            }
            match q.kind {
                Kind::Dust => {
                    q.vy -= 10.0 * dt;
                    q.x += q.vx * dt;
                    q.y += q.vy * dt;
                }
                Kind::Firefly => {
                    q.x += ((t * 1.5 + q.phase).sin() * 12.0 + q.vx) * dt;
                    q.y += ((t * 2.1 + q.phase).cos() * 8.0 + q.vy) * dt;
                }
                Kind::Orb => {
                    q.x += q.vx * dt;
                    q.y += q.vy * dt;
                    if q.x < 0.0 || q.x > VW as f32 {
                        q.vx = -q.vx;
                    }
                    if q.y < 0.0 || q.y > VH as f32 {
                        q.vy = -q.vy;
                    }
                }
            }
            self.particles[i] = q;
        }

        // --- critters (screen-space workload) ---
        let (max_x, max_y) = ((VW - 12) as f32, (VH - 12) as f32);
        for c in &mut self.critters {
            c.x += c.vx * dt;
            c.y += c.vy * dt;
            if c.x < 0.0 || c.x > max_x {
                c.vx = -c.vx;
                c.x = c.x.clamp(0.0, max_x);
            }
            if c.y < 0.0 || c.y > max_y {
                c.vy = -c.vy;
                c.y = c.y.clamp(0.0, max_y);
            }
            c.angle += c.spin * dt;
            c.anim.advance(dt_ns);
        }
    }

    fn keep_ambient_populations(&mut self) {
        let cam = self.camera_x;
        if self.n_fireflies < AMBIENT_FIREFLIES && self.tick.is_multiple_of(4) {
            let x = cam + self.rng.range_f32(-20.0, VW as f32 + 20.0);
            let y = self.rng.range_f32(50.0, 135.0);
            let max_life = self.rng.range_f32(4.0, 9.0);
            let phase = self.rng.range_f32(0.0, std::f32::consts::TAU);
            self.spawn(Particle {
                x,
                y,
                vx: 0.0,
                vy: 0.0,
                life: max_life,
                max_life,
                phase,
                kind: Kind::Firefly,
                tint: 0,
            });
        }
        let mut budget = 16;
        while self.n_orbs < self.target_orbs && budget > 0 {
            budget -= 1;
            let (x, y) = (
                self.rng.range_f32(0.0, VW as f32),
                self.rng.range_f32(0.0, VH as f32),
            );
            let (vx, vy) = (
                self.rng.range_f32(-50.0, 50.0),
                self.rng.range_f32(-50.0, 50.0),
            );
            let max_life = self.rng.range_f32(1.0, 4.0);
            let tint = self.rng.below(3) as u8;
            self.spawn(Particle {
                x,
                y,
                vx,
                vy,
                life: max_life,
                max_life,
                phase: 0.0,
                kind: Kind::Orb,
                tint,
            });
        }
    }
}

/// Rendering state that depends on the internal resolution.
pub struct View {
    scale: i32,
    backdrop: Sprite,
}

impl View {
    /// Creates a view for a framebuffer of `fb_w` x `fb_h` at integer `scale`.
    ///
    /// # Errors
    /// Propagates [`RenderError`] when the backdrop cannot be generated.
    pub fn new(fb_w: i32, fb_h: i32, scale: i32) -> Result<Self, RenderError> {
        Ok(Self {
            scale,
            backdrop: art::sky(fb_w, fb_h)?,
        })
    }

    /// Integer scale factor (1, 2 or 3).
    pub fn scale(&self) -> i32 {
        self.scale
    }
}

/// Everything one frame of drawing needs, so each layer is a small method.
///
/// Positions are virtual pixels; `s` is the integer view scale applied at draw time.
struct FrameCtx<'a> {
    r: &'a mut SoftwareRenderer,
    world: &'a World,
    assets: &'a Assets,
    s: i32,
    cam: f32,
    cam_i: i32,
}

impl FrameCtx<'_> {
    /// Virtual-pixel value to framebuffer pixels (nearest integer).
    fn px(&self, v: f32) -> i32 {
        (v * self.s as f32).round() as i32
    }

    /// Draws `src` of `sprite` into the virtual rectangle `(x, y, w, h)`.
    fn draw(
        &mut self,
        sprite: &Sprite,
        src: Rect,
        area: Rect,
        flip: bool,
    ) -> Result<(), RenderError> {
        let s = self.s;
        let dst = Rect::new(
            area.x.saturating_mul(s),
            area.y.saturating_mul(s),
            area.w.saturating_mul(s),
            area.h.saturating_mul(s),
        );
        self.r.draw_sprite_scaled(sprite, src, dst, flip)
    }

    /// Draws the whole sprite at its native size, top-left at virtual `(x, y)`.
    fn native(&mut self, sprite: &Sprite, x: i32, y: i32) -> Result<(), RenderError> {
        self.draw(
            sprite,
            sprite.bounds(),
            Rect::new(x, y, sprite.width(), sprite.height()),
            false,
        )
    }

    fn hills(&mut self, sprite: &Sprite, parallax: f32, y: i32) -> Result<(), RenderError> {
        let ox = -((self.cam * parallax).rem_euclid(VW as f32)).round() as i32;
        for tile in 0..2 {
            self.native(sprite, ox + tile * VW, y)?;
            if ox + (tile + 1) * VW >= VW {
                break;
            }
        }
        Ok(())
    }

    fn clouds(&mut self) -> Result<(), RenderError> {
        let assets = self.assets;
        for cl in &self.world.clouds {
            let cx = ((cl.x - self.cam * 0.1).rem_euclid((VW + 64) as f32)).round() as i32 - 64;
            self.native(&assets.cloud, cx, cl.y)?;
        }
        Ok(())
    }

    /// Large decor drawn behind the hero (trees, bushes).
    fn decor_behind(&mut self) -> Result<(), RenderError> {
        let (assets, g) = (self.assets, GROUND_Y as i32);
        for d in &self.world.decor {
            let sx = d.x - self.cam_i;
            if !(-48..=VW + 48).contains(&sx) {
                continue;
            }
            match d.kind {
                DecorKind::Tree => self.native(&assets.tree, sx - 20, g - 54)?,
                DecorKind::Bush => self.native(&assets.bush, sx - 10, g - 9)?,
                DecorKind::Flower(_) | DecorKind::Tuft => {}
            }
        }
        Ok(())
    }

    fn ground(&mut self) -> Result<(), RenderError> {
        let (assets, g) = (self.assets, GROUND_Y as i32);
        let first = self.cam_i.div_euclid(16);
        for col in first..first + VW / 16 + 2 {
            let x = col * 16 - self.cam_i;
            self.native(&assets.grass, x, g)?;
            self.native(&assets.dirt, x, g + 16)?;
            self.native(&assets.dirt, x, g + 32)?;
        }
        Ok(())
    }

    /// Floating platforms: the top 8 rows of the grass tile, repeated.
    fn platforms(&mut self) -> Result<(), RenderError> {
        let grass = &self.assets.grass;
        let top_strip = Rect::new(0, 0, 16, 8);
        for p in &self.world.platforms {
            let sx = p.x - self.cam_i;
            if sx > VW || sx + p.w < 0 {
                continue;
            }
            for k in 0..p.w / 16 {
                self.draw(grass, top_strip, Rect::new(sx + k * 16, p.y, 16, 8), false)?;
            }
        }
        Ok(())
    }

    /// Small decor in front of platforms (flowers, tufts).
    fn decor_small(&mut self) -> Result<(), RenderError> {
        let (assets, g) = (self.assets, GROUND_Y as i32);
        for d in &self.world.decor {
            let sx = d.x - self.cam_i;
            if !(-8..=VW + 8).contains(&sx) {
                continue;
            }
            match d.kind {
                DecorKind::Flower(v) => {
                    if let Some(f) = assets.flowers.get(usize::from(v)) {
                        self.native(f, sx, g - 7)?;
                    }
                }
                DecorKind::Tuft => self.native(&assets.tuft, sx, g - 4)?,
                DecorKind::Tree | DecorKind::Bush => {}
            }
        }
        Ok(())
    }

    /// Screen-space critters (benchmark workload): every third one rotates.
    fn critters(&mut self) -> Result<(), RenderError> {
        let coin = &self.assets.coin;
        for (i, c) in self.world.critters.iter().enumerate() {
            let Some(src) = coin.frame_rect(c.anim.frame(&COIN)) else {
                continue;
            };
            if i % 3 == 0 {
                let centre = Vec2::new((c.x + 6.0) * self.s as f32, (c.y + 6.0) * self.s as f32);
                let scale = c.scale * self.s as f32;
                self.r
                    .draw_sprite_rotated(coin.sprite(), src, centre, c.angle, scale)?;
            } else {
                let side = self.px(12.0 * c.scale);
                let dst = Rect::new(self.px(c.x), self.px(c.y), side, side);
                self.r
                    .draw_sprite_scaled(coin.sprite(), src, dst, c.vx < 0.0)?;
            }
        }
        Ok(())
    }

    /// The hero: feet at `player.y`, 24x32 frame.
    fn hero(&mut self) -> Result<(), RenderError> {
        let (p, sheet) = (&self.world.player, &self.assets.character);
        let frame = match p.state {
            State::Idle => p.anim.frame(&art::character::IDLE),
            State::Walk => p.anim.frame(&art::character::WALK),
            State::Air if p.vy < 0.0 => art::character::JUMP_UP,
            State::Air => art::character::JUMP_DOWN,
        };
        if let Some(src) = sheet.frame_rect(frame) {
            let area = Rect::new(
                (p.x - self.cam).round() as i32 - 12,
                p.y.round() as i32 - 32,
                24,
                32,
            );
            self.draw(sheet.sprite(), src, area, p.facing_left)?;
        }
        Ok(())
    }

    /// Translucent glows: dust and fireflies (world space), orbs (screen space).
    fn particles(&mut self) -> Result<(), RenderError> {
        let assets = self.assets;
        for q in &self.world.particles {
            let k = (q.life / q.max_life).clamp(0.0, 1.0);
            let (sprite, size, sx, sy) = match q.kind {
                Kind::Dust => (
                    &assets.glow_dust,
                    3.0 + 4.0 * (1.0 - k),
                    q.x - self.cam,
                    q.y,
                ),
                Kind::Firefly => {
                    let pulse = 0.65 + 0.35 * (q.phase + self.world.tick as f32 * 0.08).sin();
                    (
                        &assets.glow_firefly,
                        12.0 * pulse * (k * 4.0).min(1.0),
                        q.x - self.cam,
                        q.y,
                    )
                }
                Kind::Orb => {
                    let sprite = assets
                        .glow_orbs
                        .get(usize::from(q.tint))
                        .unwrap_or(&assets.glow_firefly);
                    (sprite, 6.0 + 10.0 * k, q.x, q.y)
                }
            };
            let side = self.px(size).max(1);
            let dst = Rect::new(self.px(sx) - side / 2, self.px(sy) - side / 2, side, side);
            self.r
                .draw_sprite_scaled(sprite, sprite.bounds(), dst, false)?;
        }
        Ok(())
    }

    /// Foreground tufts (parallax > 1) along the bottom edge.
    fn foreground(&mut self) -> Result<(), RenderError> {
        let tuft = &self.assets.tuft;
        let fg = (self.cam * 1.4).round() as i32;
        for i in 0..10 {
            let x = (i * 61 + 13 - fg).rem_euclid(VW + 40) - 20;
            self.draw(
                tuft,
                tuft.bounds(),
                Rect::new(x, VH - 12, 16, 12),
                i % 2 == 0,
            )?;
        }
        Ok(())
    }
}

/// Draws one frame of the world into `r`, back to front (no allocation).
///
/// # Errors
/// Propagates [`RenderError`]; with the built-in assets this does not occur.
pub fn render(
    world: &World,
    assets: &Assets,
    view: &View,
    r: &mut SoftwareRenderer,
) -> Result<(), RenderError> {
    r.begin_frame();
    // Sky: opaque, pre-rendered at framebuffer size.
    r.draw_sprite(&view.backdrop, 0, 0);
    let mut f = FrameCtx {
        r,
        world,
        assets,
        s: view.scale,
        cam: world.camera_x,
        cam_i: world.camera_x.round() as i32,
    };
    f.hills(&assets.hills_far, 0.15, 62)?;
    f.clouds()?;
    f.hills(&assets.hills_near, 0.4, 84)?;
    f.decor_behind()?;
    f.ground()?;
    f.platforms()?;
    f.decor_small()?;
    f.critters()?;
    f.hero()?;
    f.particles()?;
    f.foreground()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: u64 = 16_666_667;

    fn world(workload: Workload) -> World {
        World::new(1, workload)
    }

    fn quiet() -> Workload {
        Workload {
            critters: 0,
            orbs: 0,
        }
    }

    #[test]
    fn hero_lands_on_ground_and_stays_inside_world() {
        let mut w = world(quiet());
        for _ in 0..600 {
            w.step(
                Controls {
                    left: true,
                    ..Controls::default()
                },
                DT,
            );
        }
        assert!(w.player_x() >= 12.0);
        assert!((w.player_y() - GROUND_Y).abs() < 0.01);
        for _ in 0..3000 {
            w.step(
                Controls {
                    right: true,
                    ..Controls::default()
                },
                DT,
            );
        }
        assert!(w.player_x() <= (WORLD_W - 12) as f32);
        assert!(w.camera_x() <= (WORLD_W - VW) as f32);
    }

    #[test]
    fn jump_leaves_ground_and_returns() {
        let mut w = world(quiet());
        w.step(
            Controls {
                jump: true,
                ..Controls::default()
            },
            DT,
        );
        assert!(w.player_y() < GROUND_Y);
        let mut apex = w.player_y();
        for _ in 0..120 {
            w.step(Controls::default(), DT);
            apex = apex.min(w.player_y());
        }
        assert!(GROUND_Y - apex > 30.0, "apex height {}", GROUND_Y - apex);
        assert!((w.player_y() - GROUND_Y).abs() < 0.01);
    }

    #[test]
    fn cannot_double_jump_in_air() {
        // Identical worlds; one also presses jump while airborne. They must not differ.
        let (mut a, mut b) = (world(quiet()), world(quiet()));
        for t in 0..40 {
            let first = t == 0;
            a.step(
                Controls {
                    jump: first,
                    ..Controls::default()
                },
                DT,
            );
            b.step(
                Controls {
                    jump: first || t == 12,
                    ..Controls::default()
                },
                DT,
            );
        }
        assert_eq!(a.player_y(), b.player_y());
    }

    #[test]
    fn simulation_is_deterministic_and_clock_free() {
        let run = || {
            let mut w = world(Workload {
                critters: 50,
                orbs: 30,
            });
            for t in 0..500u32 {
                w.step(
                    Controls {
                        right: t % 200 < 120,
                        left: false,
                        jump: t % 70 == 0,
                    },
                    DT,
                );
            }
            (
                w.player_x(),
                w.player_y(),
                w.camera_x(),
                w.particle_count(),
                w.critters[3].x,
            )
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn particle_populations_respect_capacity() {
        let mut w = world(Workload {
            critters: 0,
            orbs: 500,
        });
        let cap = w.particles.capacity();
        for _ in 0..600 {
            w.step(
                Controls {
                    right: true,
                    jump: true,
                    ..Controls::default()
                },
                DT,
            );
            assert!(w.particle_count() <= cap);
        }
        assert_eq!(w.particles.capacity(), cap, "must never reallocate");
        assert!(w.n_orbs > 400);
        assert!(w.n_fireflies > 0);
    }

    #[test]
    fn render_draws_something_at_every_resolution_without_error() -> Result<(), RenderError> {
        let assets = Assets::generate()?;
        let mut w = world(Workload {
            critters: 100,
            orbs: 50,
        });
        for _ in 0..30 {
            w.step(
                Controls {
                    right: true,
                    ..Controls::default()
                },
                DT,
            );
        }
        for s in 1..=3 {
            let mut r = SoftwareRenderer::new(VW * s, VH * s)?;
            let view = View::new(VW * s, VH * s, s)?;
            render(&w, &assets, &view, &mut r)?;
            assert!(r.stats().sprites_drawn > 100, "scale {s}");
            let distinct: std::collections::HashSet<u32> =
                r.framebuffer().pixels().iter().copied().collect();
            assert!(
                distinct.len() > 200,
                "scale {s}: only {} colours",
                distinct.len()
            );
        }
        Ok(())
    }
}
