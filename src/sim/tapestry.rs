//! `daObjTapestryPacket_c` (`tww/src/d/actor/d_a_obj_tapestry.cpp`): the
//! hanging tapestry, an `8 x 6` spring mesh.
//!
//! Ported: the attribute row (`l_attr` `:69-73`, fields named by their header
//! indices `d_a_obj_tapestry.h:18-40`), the mesh set-up (`init` `:555-582`: the
//! local grid is `x = col * 40 - 100`, `y = (7 - row) * 297 / 7 - 297`,
//! `z = 10`), the double-buffered integration (`calc` `:840-850`, `calc_pos`
//! `:762-782`, `calc_acc_spring_sub` `:589-597`, `calc_acc_spring` `:598-670`,
//! `calc_acc_gravity` `:671-676`, `calc_acc_wave` `:677-709`,
//! `calc_acc_hit` `:710-723`, `calc_spd` `:724-737`, `calc_pos_crr`
//! `:738-761`), the periodic wind (`calc_wind` `:840-878`) and the hit
//! projection (`calc_hit` `:879-911`, `set_hit` `:907-930`).
//!
//! Dropped, each needing a system the port lacks: the model, the draw packet
//! and the vertex normals; the fire spread and its alpha/particles; the smoke,
//! the point light and the sound; and the `dCcD_Tri` body whose hits are what
//! feed [`Tapestry::set_hit`] - the method is exposed so a caller with a
//! collision source can drive it.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::ground;
use super::jnt_hit::ssin;

fn scos(angle: i16) -> f32 {
    super::jnt_hit::scos(angle)
}

pub const TAPESTRY_ACTOR: &str = "Mcrtn";

pub const ROWS: usize = 8;
pub const COLS: usize = 6;
/// The grid spacing (`init` `:567-569` with the `200 x 297` scale).
const SPACING_X: f32 = 40.0;
const SPACING_Y: f32 = 297.0 / 7.0;
/// `l_mesh_diagonal` (`:69`).
const MESH_DIAGONAL: f32 = 58.310_265;

/// `l_attr` (`:69-73`), by header index (`d_a_obj_tapestry.h:18-40`).
pub struct Attr;
impl Attr {
    /// `m00`: the mass divisor.
    pub const M00: f32 = 2.0;
    /// `m04`: the spring stiffness.
    pub const M04: f32 = 0.9;
    /// `m08`: the damping.
    pub const M08: f32 = 0.28;
    /// `m0C`: the damping of a grounded point.
    pub const M0C: f32 = 0.35;
    /// `m10`: the ambient-wind scale.
    pub const M10: f32 = 0.4;
    /// `m14`: the sway scale.
    pub const M14: f32 = 0.3;
    /// `m18`: the noise scale.
    pub const M18: f32 = 0.4;
    /// `m1C`/`m20`/`m24`: the three band scales.
    pub const M1C: f32 = 1.0;
    pub const M20: f32 = 1.5;
    pub const M24: f32 = 2.0;
    /// `mGravity`.
    pub const GRAVITY: f32 = -980.0;
    /// `m2C`/`m30`/`m34`: orthogonal, far and diagonal stiffness.
    pub const M2C: f32 = 1.0;
    pub const M30: f32 = 1.0;
    pub const M34: f32 = 1.0;
    /// `m38`: the push away from the wall.
    pub const M38: f32 = 30.0;
    /// `m3C`: the hit force.
    pub const M3C: f32 = 50.0;
}

/// One mesh point's data, the two draw buffers' positions and the working speed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub pos: [Vec3; 2],
    pub spd: Vec3,
    pub flags: u8,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Tapestry {
    pub entered: bool,
    pub points: [[Point; COLS]; ROWS],
    pub buffer: usize,
    /// The actor matrix: position and Y rotation, the model's base transform.
    pub base_pos: Vec3,
    pub base_yaw: i16,
    // Wind
    pub wind_ambient: Vec3,
    pub wind_local: Vec3,
    pub sway_phase: i16,
    pub sway: Vec3,
    pub band_phase: [i16; 3],
    pub band: [Vec3; 3],
    pub band_on: bool,
    // Hit
    pub hit_pos: Vec3,
    pub hit_dir: Vec3,
    pub hit_power: f32,
    pub hit_range: f32,
    pub hit_scale: f32,
    pub hit_row: f32,
    pub hit_col: f32,
    pub ground_correct: bool,
    pub seed: u32,
}

impl Tapestry {
    pub fn spawn(actor: &Actor) -> Self {
        let mut points = [[Point {
            pos: [Vec3::ZERO; 2],
            spd: Vec3::ZERO,
            flags: 0,
        }; COLS]; ROWS];
        for (row, line) in points.iter_mut().enumerate() {
            for (col, point) in line.iter_mut().enumerate() {
                // `local.y = (7 - row) / 7` at `:566` under the `297` scale
                // and the `-297` translate (`:563`).
                let local = Vec3::new(
                    col as f32 * SPACING_X - 100.0,
                    -(row as f32) * SPACING_Y,
                    10.0,
                );
                point.pos = [local; 2];
            }
        }
        Self {
            entered: false,
            points,
            buffer: 0,
            base_pos: actor.pos,
            base_yaw: actor.shape_angle[1],
            wind_ambient: Vec3::ZERO,
            wind_local: Vec3::ZERO,
            sway_phase: 0,
            sway: Vec3::ZERO,
            band_phase: [0; 3],
            band: [Vec3::ZERO; 3],
            band_on: false,
            hit_pos: Vec3::ZERO,
            hit_dir: Vec3::ZERO,
            hit_power: 0.0,
            hit_range: 0.0,
            hit_scale: 1.0,
            hit_row: 0.5,
            hit_col: 0.5,
            ground_correct: false,
            seed: (actor.pos.x.to_bits() ^ actor.pos.z.to_bits()) | 1,
        }
    }

    pub fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0
    }

    /// `set_hit` (`:907-930`).
    pub fn set_hit(&mut self, pos: Vec3, dir: Vec3, power: f32, range: f32, ground: bool) {
        self.hit_pos = pos;
        self.hit_dir = dir;
        self.hit_power = power;
        self.hit_range = range;
        if ground {
            self.ground_correct = true;
        }
    }

    /// `mMtx` is the actor's base transform; the sim is in its local space.
    fn to_local(&self, world: Vec3) -> Vec3 {
        let (s, c) = super::walk::from_s16(self.base_yaw).sin_cos();
        let d = world - self.base_pos;
        Vec3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c)
    }

    fn rotate_local(&self, world: Vec3) -> Vec3 {
        let (s, c) = super::walk::from_s16(self.base_yaw).sin_cos();
        Vec3::new(
            world.x * c - world.z * s,
            world.y,
            world.x * s + world.z * c,
        )
    }

    fn from_local(&self, local: Vec3) -> Vec3 {
        let (s, c) = super::walk::from_s16(self.base_yaw).sin_cos();
        self.base_pos
            + Vec3::new(
                local.x * c + local.z * s,
                local.y,
                -local.x * s + local.z * c,
            )
    }

    /// `calc_wind` (`:840-878`).
    fn calc_wind(&mut self) {
        self.wind_ambient *= 0.6;
        if self.wind_ambient.length_squared() < 0.1 {
            self.wind_ambient = Vec3::ZERO;
        }
        let mut wind = self.rotate_local(self.wind_ambient);
        if wind.z < 0.0 {
            wind.z *= -0.5;
        }
        if wind.x.abs() > 0.6 && wind.z.abs() < 0.2 {
            wind.x *= 0.3;
        } else {
            wind.x *= 0.6;
        }
        self.wind_local = wind * Attr::M10;
        self.sway_phase = self.sway_phase.wrapping_add(0x1F4);
        if self.sway_phase > 0 {
            self.sway = Vec3::Z * (ssin(self.sway_phase) * Attr::M14);
        } else {
            self.sway = Vec3::ZERO;
        }
        if self.band_on {
            let s0 = Vec3::new(0.0, ssin(0x3A98), scos(0x3A98));
            let s1 = Vec3::new(0.0, ssin(0x2AF8), scos(0x2AF8));
            let s2 = Vec3::new(0.0, ssin(0x157C), scos(0x157C));
            self.band_phase[0] = self.band_phase[0].wrapping_add(0x556);
            self.band_phase[1] = self.band_phase[1].wrapping_add(0x46D);
            self.band_phase[2] = self.band_phase[2].wrapping_add(0x32B);
            self.band[0] = s0 * ((1.0 + ssin(self.band_phase[0])) * Attr::M1C);
            self.band[1] = s1 * ((1.0 + ssin(self.band_phase[1])) * Attr::M20);
            self.band[2] = s2 * ((1.0 + ssin(self.band_phase[2])) * Attr::M24);
        }
    }

    /// `calc_hit` (`:879-911`): the hit point in mesh coordinates, from the
    /// nearest points on the four border lines.
    fn calc_hit(&mut self) {
        self.hit_power *= 0.5;
        if self.hit_power > 0.01 {
            let local = self.to_local(self.hit_pos);
            let dir = self.rotate_local(self.hit_dir);
            let _ = dir;
            let p00 = self.points[0][0].pos[self.buffer ^ 1];
            let p05 = self.points[0][COLS - 1].pos[self.buffer ^ 1];
            let p70 = self.points[ROWS - 1][0].pos[self.buffer ^ 1];
            let p75 = self.points[ROWS - 1][COLS - 1].pos[self.buffer ^ 1];
            let a = line_cross_param(p00, p70, local);
            let b = line_cross_param(p05, p75, local);
            let c = line_cross_param(p00, p05, local);
            let d = line_cross_param(p70, p75, local);
            self.hit_row = (0.5 * (a + b)).clamp(0.0, 1.0);
            self.hit_col = (0.5 * (c + d)).clamp(0.0, 1.0);
            if self.hit_range > 1.0 {
                self.hit_scale = 1.0 / self.hit_range;
            } else {
                self.hit_scale = 1.0;
            }
        }
    }

    /// `calc(actor)`'s integration half (`:840-850`): buffer swap, wind, hit,
    /// then the point pass.
    pub fn calc(&mut self, collision: Option<&Collision>) {
        self.buffer ^= 1;
        self.calc_wind();
        self.calc_hit();
        self.calc_pos(collision);
    }

    /// `calc_pos` (`:762-782`): per point, the accumulated forces then the
    /// speed and the position.
    fn calc_pos(&mut self, collision: Option<&Collision>) {
        for row in 0..ROWS {
            for col in 0..COLS {
                if row == 0 && self.points[row][col].flags & 1 == 0 {
                    continue;
                }
                let mut acc = Vec3::ZERO;
                acc += self.calc_acc_spring(row, col);
                acc += self.calc_acc_gravity();
                acc += self.calc_acc_wave(row, col);
                acc += self.calc_acc_hit(row, col);
                self.calc_spd(row, col, acc);
                let prev = self.points[row][col].pos[self.buffer ^ 1];
                self.points[row][col].pos[self.buffer] = prev + self.points[row][col].spd;
                self.calc_pos_crr(row, col, collision);
            }
        }
    }

    /// `calc_acc_spring_sub` (`:589-597`).
    fn spring_sub(&self, now: Vec3, other: Vec3, rest: f32, stiff: f32) -> Vec3 {
        let diff = now - other;
        let mag = diff.length();
        if mag > 0.01 {
            diff * ((mag - rest) * -Attr::M04 * stiff) / (mag * Attr::M00)
        } else {
            Vec3::ZERO
        }
    }

    /// `calc_acc_spring` (`:598-670`): the four-connected rows, then the
    /// diagonal and two-step rows.
    fn calc_acc_spring(&self, row: usize, col: usize) -> Vec3 {
        let prev = self.buffer ^ 1;
        let now = self.points[row][col].pos[prev];
        let at = |r: usize, c: usize| self.points[r][c].pos[prev];
        let mut acc = Vec3::ZERO;
        let up = row.checked_sub(1);
        let down = if row + 1 < ROWS { Some(row + 1) } else { None };
        let left = col.checked_sub(1);
        let right = if col + 1 < COLS { Some(col + 1) } else { None };
        let ortho = Attr::M2C;
        let diag = Attr::M34;
        if let Some(up) = up {
            acc += self.spring_sub(now, at(up, col), 42.42857, ortho);
            if let Some(left) = left {
                acc += self.spring_sub(now, at(up, left), MESH_DIAGONAL, diag);
            }
            if let Some(right) = right {
                acc += self.spring_sub(now, at(up, right), MESH_DIAGONAL, diag);
            }
        }
        if let Some(down) = down {
            acc += self.spring_sub(now, at(down, col), 42.42857, ortho);
            if let Some(left) = left {
                acc += self.spring_sub(now, at(down, left), MESH_DIAGONAL, diag);
            }
            if let Some(right) = right {
                acc += self.spring_sub(now, at(down, right), MESH_DIAGONAL, diag);
            }
        }
        if let Some(left) = left {
            acc += self.spring_sub(now, at(row, left), 40.0, ortho);
        }
        if let Some(right) = right {
            acc += self.spring_sub(now, at(row, right), 40.0, ortho);
        }
        let far = Attr::M30;
        if let Some(up2) = row.checked_sub(2) {
            acc += self.spring_sub(now, at(up2, col), 84.85714, far);
        }
        if row + 2 < ROWS {
            acc += self.spring_sub(now, at(row + 2, col), 84.85714, far);
        }
        if let Some(left2) = col.checked_sub(2) {
            acc += self.spring_sub(now, at(row, left2), 80.0, far);
        }
        if col + 2 < COLS {
            acc += self.spring_sub(now, at(row, col + 2), 80.0, far);
        }
        acc
    }

    /// `calc_acc_gravity` (`:671-676`).
    fn calc_acc_gravity(&self) -> Vec3 {
        Vec3::Y * (0.0011111111 * Attr::GRAVITY * Attr::M00)
    }

    /// `calc_acc_wave` (`:677-709`): the periodic sway, the three wind bands,
    /// the noise and the push off the wall.
    fn calc_acc_wave(&mut self, row: usize, col: usize) -> Vec3 {
        let pos = self.points[row][col].pos[self.buffer ^ 1];
        let t = 0.8 + 0.028571429 * row as f32;
        let mut acc = self.wind_local * t;
        acc += self.sway * t;
        if self.band_on {
            let d = (col as f32 - 2.5).abs();
            let k = 0.6 + 0.16 * (2.5 - d);
            if row < 2 {
                acc += self.band[0] * k;
            } else if row < 5 {
                acc += self.band[1] * k;
            } else {
                acc += self.band[2] * k;
            }
        }
        let t = t * Attr::M18;
        acc.x += t * (self.rnd() - 0.5);
        acc.y += t * (self.rnd() - 0.5);
        acc.z += t * (self.rnd() - 0.5);
        if pos.z < 10.0 {
            let mut add = Attr::M38;
            if pos.z > 6.5 {
                add *= 0.1;
            } else if pos.z > 3.5 {
                add *= 0.6;
            }
            acc.z += add;
        }
        acc
    }

    /// `calc_acc_hit` (`:710-723`): a gaussian-ish push around the hit point.
    fn calc_acc_hit(&self, row: usize, col: usize) -> Vec3 {
        if self.hit_power > 0.01 {
            let y = row as f32 / 7.0;
            let x = col as f32 / 5.0;
            let dy = y - self.hit_row;
            let dx = x - self.hit_col;
            let dist = (dy * dy + dx * dx).sqrt();
            if dist < self.hit_range {
                return self.hit_dir * (self.hit_power * (dist * self.hit_scale) * Attr::M3C);
            }
        }
        Vec3::ZERO
    }

    /// `calc_spd` (`:724-737`): the force into the speed, then the damping.
    fn calc_spd(&mut self, row: usize, col: usize, acc: Vec3) {
        let point = &mut self.points[row][col];
        let damp = if point.flags & 2 != 0 {
            -Attr::M0C
        } else {
            -Attr::M08
        };
        point.spd += acc;
        let add = point.spd * damp;
        point.spd += add;
    }

    /// `calc_pos_crr` (`:738-761`): the wall clamp, then the ground
    /// correction in world space when a hit armed it.
    fn calc_pos_crr(&mut self, row: usize, col: usize, collision: Option<&Collision>) {
        let mut now = self.points[row][col].pos[self.buffer];
        if now.z < 1.0 {
            now.z = 1.0;
        }
        if self.ground_correct {
            let world = self.from_local(now);
            if let Some(surface) = ground::surface(collision, world + Vec3::Y * 50.0) {
                let floor = surface + 2.0;
                if world.y < floor {
                    now = self.to_local(Vec3::new(world.x, floor, world.z));
                    self.points[row][col].flags |= 2;
                } else {
                    self.points[row][col].flags &= !2;
                }
            }
        }
        self.points[row][col].pos[self.buffer] = now;
    }
}

/// `cM3d_lineVsPosSuisenCross` (`c_m3d.cpp`): the parameter along `a..b` of the
/// perpendicular foot of `p`.
fn line_cross_param(a: Vec3, b: Vec3, p: Vec3) -> f32 {
    let d = b - a;
    let len2 = d.length_squared();
    if len2 <= 0.0 {
        return 0.0;
    }
    ((p - a).dot(d) / len2).clamp(0.0, 1.0)
}

pub fn is_tapestry(name: &str) -> bool {
    name == TAPESTRY_ACTOR
}

pub fn control(collision: Option<Res<Collision>>, mut cloths: Query<(&mut Actor, &mut Tapestry)>) {
    for (mut actor, mut cloth) in &mut cloths {
        let cloth = &mut *cloth;
        let actor = &mut *actor;
        cloth.base_pos = actor.pos;
        cloth.base_yaw = actor.shape_angle[1];
        cloth.calc(collision.as_deref());
    }
}
