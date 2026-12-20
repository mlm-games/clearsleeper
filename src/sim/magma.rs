//! `dMagma_packet_c` (`tww/src/d/d_magma.cpp`): the lava surface the Magmarock
//! and other lava actors query.
//!
//! Ported: the floor and ball model (`dMagma_floor_c::create` `:176-224`), the
//! ball's own reach test (`rangeCheck` `:62-80`), the surface query
//! (`checkYpos` `:372-406`) and the floor registration (`newFloor` `:406-436`),
//! including the reference's own `@bug` in the ball count (the point walk never
//! advances, so the first point's `mArg3` is summed `m_num` times).
//!
//! Dropped: the whole render path (texture matrices, display lists, the two
//! ball variants' drawing) and the boss-ball placement, which needs
//! `dMagma_ballBoss_c`'s own setup outside the decompiled body.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::path::StagePaths;

pub const MAGMA_ACTORS: [&str; 1] = ["magma"];
/// The packet's eight floors (`d_magma.h`).
pub const FLOOR_MAX: usize = 8;

/// `dMagma_ball_c`: one bubble of the lava surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ball {
    pub pos: Vec3,
    pub scale: f32,
    /// `mBaseY`: the floor height the wave rides.
    pub base_y: f32,
    /// `mWave`/`mWaveTimer`.
    pub wave: i16,
    pub wave_timer: i16,
}

impl Ball {
    /// `rangeCheck` (`:62-80`): the lava height over `pos`, if inside the ball.
    pub fn range_check(&self, pos: Vec3) -> Option<f32> {
        let dx = self.pos.x - pos.x;
        let dz = self.pos.z - pos.z;
        let dist_sq = dx * dx + dz * dz;
        let radius1 = self.scale * 243.6414;
        if dist_sq >= radius1 * radius1 {
            return None;
        }
        let radius2 = self.scale * 800.0;
        let dist = (radius2 * radius2 - dist_sq).sqrt();
        let mut height = self.pos.y - (radius2 - 47.999146);
        height += dist;
        Some(height)
    }

    /// `dMagma_ballPath_c::calc` (`:82-96`): the wave the surface carries,
    /// re-seeded from the path when it runs out.
    pub fn calc(&mut self, paths: Option<&StagePaths>, path_no: u8, room: i32, seed: &mut u32) {
        if self.wave < 0 {
            self.setup(paths, path_no, room, seed);
            self.wave_timer = 0;
            self.wave = 0;
        }
        if self.wave_timer == 0 {
            self.wave = self.wave.wrapping_add(200);
            self.pos.y = self.base_y + (super::walk::from_s16(self.wave).sin() - 1.0) * 100.0;
        } else {
            self.wave_timer -= 1;
        }
    }

    /// `dMagma_ballPath_c::setup` (`:104-128`).
    fn setup(&mut self, paths: Option<&StagePaths>, path_no: u8, room: i32, seed: &mut u32) {
        let point = paths
            .and_then(|paths| paths.get(usize::from(path_no), room))
            .and_then(|path| {
                let count = path.points.len();
                if count == 0 {
                    return None;
                }
                let index = (rnd(seed) * count as f32) as usize % count;
                path.points.get(index).copied()
            })
            .unwrap_or_default();
        let jitter = f32::from(point.arg3) * 100.0;
        self.pos.x = point.pos.x + rnd_fx(seed, jitter);
        self.pos.z = point.pos.z + rnd_fx(seed, jitter);
        self.scale = rnd(seed) + 1.0;
        self.base_y = self.pos.y - rnd(seed) * 20.0;
        self.wave = (rnd(seed) * 8.0 * 4096.0) as i16;
        self.pos.y = self.base_y + (super::walk::from_s16(self.wave).sin() - 1.0) * 100.0;
        self.wave_timer = 0;
    }
}

/// `dMagma_floor_c`: one registered lava floor.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    /// `mPos` is the actor's position five above.
    pub pos: Vec3,
    pub scale_x: f32,
    pub scale_z: f32,
    pub path_no: i16,
    pub balls: Vec<Ball>,
}

impl Floor {
    /// `create` (`:176-224`) with the path-based balls `:196-223`.
    fn create(
        pos: Vec3,
        scale: Vec3,
        path_no: i16,
        ball_num: u8,
        room: i32,
        paths: Option<&StagePaths>,
        seed: &mut u32,
    ) -> Self {
        let floor_pos = Vec3::new(pos.x, pos.y + 5.0, pos.z);
        let mut balls = Vec::with_capacity(usize::from(ball_num));
        for index in 0..ball_num {
            let mut ball = Ball {
                pos: Vec3::ZERO,
                scale: 0.0,
                base_y: 0.0,
                wave: -1,
                wave_timer: 0,
            };
            ball.setup(paths, path_no.max(0) as u8, room, seed);
            let _ = index;
            balls.push(ball);
        }
        Self {
            pos: floor_pos,
            scale_x: scale.x,
            scale_z: scale.z,
            path_no,
            balls,
        }
    }
}

/// The registered floors, one packet for the whole game.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Magma {
    pub floors: Vec<Floor>,
    pub rooms: Vec<Vec<usize>>,
    pub seed: u32,
}

impl Magma {
    /// `checkYpos` (`:372-406`): the highest lava surface under the point,
    /// `-1e8` when nothing covers it.
    pub fn check_ypos(&self, pos: Vec3) -> f32 {
        let mut best = -1e8;
        for floor in &self.floors {
            if floor.balls.is_empty() {
                continue;
            }
            if (pos.y - floor.pos.y).abs() > 236.803879 {
                continue;
            }
            if (pos.x - floor.pos.x).abs() > floor.scale_x * 500.0 {
                continue;
            }
            if (pos.z - floor.pos.z).abs() > floor.scale_z * 500.0 {
                continue;
            }
            for ball in &floor.balls {
                if let Some(mut y) = ball.range_check(pos) {
                    if y < floor.pos.y {
                        y = floor.pos.y;
                    }
                    if y > best {
                        best = y;
                    }
                }
            }
        }
        best
    }

    /// `newFloor` (`:406-436`): register one floor in a free slot.
    pub fn new_floor(
        &mut self,
        pos: Vec3,
        scale: Vec3,
        room: i32,
        path_no: i16,
        paths: Option<&StagePaths>,
    ) -> bool {
        if self.floors.len() >= FLOOR_MAX {
            return false;
        }
        let mut param = 0u32;
        if path_no < 0 {
            param = (-path_no) as u32;
        } else if let Some(path) =
            paths.and_then(|paths| paths.get(usize::from(path_no as u8), room))
        {
            // `d_magma.cpp:420-424`: the point never advances - the reference's own note
            // asks whether that is a bug, and the behaviour is kept.
            let first = path.points.first().copied().unwrap_or_default();
            for _ in 0..path.points.len() {
                param += (f32::from(first.arg3) * 4.0) as u32;
            }
        } else {
            return false;
        }
        let param = param.min(u32::from(u8::MAX)) as u8;
        let mut seed = self.seed;
        let floor = Floor::create(pos, scale, path_no, param, room, paths, &mut seed);
        self.seed = seed;
        let index = self.floors.len();
        self.floors.push(floor);
        while self.rooms.len() <= room.max(0) as usize {
            self.rooms.push(Vec::new());
        }
        if room >= 0 {
            self.rooms[room as usize].push(index);
        }
        true
    }

    /// The per-frame wave update `dMagma_packet_c::calc` runs for every floor.
    pub fn calc(&mut self, paths: Option<&StagePaths>, room: i32) {
        let mut seed = self.seed;
        for floor in &mut self.floors {
            let path_no = floor.path_no.max(0) as u8;
            for ball in &mut floor.balls {
                ball.calc(paths, path_no, room, &mut seed);
            }
        }
        self.seed = seed;
    }
}

/// The magma actor registers its floor and never runs again
/// (`d_a_magma.cpp:16-29` returns `cPhs_ERROR_e`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MagmaTag {
    pub registered: bool,
}

impl MagmaTag {
    pub fn spawn() -> Self {
        Self { registered: false }
    }
}

pub fn is_magma(name: &str) -> bool {
    MAGMA_ACTORS.contains(&name)
}

pub fn control(
    paths: Option<Res<StagePaths>>,
    mut floors: Query<(&mut Actor, &mut MagmaTag), With<MagmaTag>>,
    mut magma: ResMut<Magma>,
) {
    for (actor, mut tag) in &mut floors {
        if tag.registered {
            continue;
        }
        tag.registered = true;
        // `getPathNo` (`d_a_magma.h`): the parameter's low half as `s16`.
        let path_no = (actor.parameters & 0xFFFF) as i16;
        let _ = magma.new_floor(
            actor.pos,
            actor.scale,
            i32::from(actor.room),
            path_no,
            paths.as_deref(),
        );
    }
    magma.calc(paths.as_deref(), 0);
}

fn rnd(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.0
}

fn rnd_fx(seed: &mut u32, range: f32) -> f32 {
    (rnd(seed) * 2.0 - 1.0) * range
}

use super::actor::Actor;
