//! `daObjTrap_c` (`tww/src/d/actor/d_a_obj_trap.cpp`): the blade trap.
//!
//! Ported: the path ping-pong with the speed and wait tables (`:229-255`,
//! `set_move_info` `:200-220`, `check_arrival` `:222-227`), the wall probe
//! (`check_wall` `:229-...`), the player search (`circle_search` `:176-190`), the
//! vibrate and bound modes (`:...-...`), the four-mode machine of `_execute`
//! (`:331-431`) and the damage cylinder's reach.
//!
//! Dropped, each needing a system the port lacks: the model and BTK shine
//! (`set_shine`/`shine_move` drive a material animation), the moving background
//! and its `dBgW` matrix (the blade's own DZB is not spliced, since line checks in
//! this sim cannot exclude the actor's own background the way `SetActorPid`
//! does), the `Movebox` walk-check half of `check_block` (`chk_walk` has no port
//! counterpart), and the `CcD` cylinder body (the port's body table has no row
//! for this actor), so a player inside the cylinder is hurt on a local timer.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::events::{SimEvent, SimEvents};
use super::health::Health;
use super::path::StagePaths;
use super::player::Player;
use super::walk;

pub const TRAP_ACTORS: [&str; 1] = ["Trap"];

/// `M_speed_table` / `M_wait_f_table` (`d_a_obj_trap.cpp:17-18`).
const SPEED_TABLE: [f32; 3] = [50.0, 80.0, 100.0];
const WAIT_TABLE: [i16; 3] = [30, 10, 0];
const PATH_NONE: u8 = 0xFF;
/// The damage cylinder (`d_a_obj_trap.cpp:46`): centre 40 below the actor, radius
/// 155, height 100.
const CYL_RADIUS: f32 = 155.0;
const CYL_CENTER_Y: f32 = -40.0;
const CYL_HALF_HEIGHT: f32 = 50.0;
const SE_STOP: u32 = 0x6A02; // <- JA_SE_OBJ_WDUN_TRAP_STOP
const SE_MOVE: u32 = 0x704F; // <- JA_SE_OBJ_WDUN_TRAP_MOVE

const MODE_MOVE: u8 = 0;
const MODE_FAST: u8 = 1;
const MODE_VIBRATE: u8 = 2;
const MODE_WAIT: u8 = 3;

const VIBRATE_FRAMES: u16 = 6;
const BOUNCE_FRAMES: u16 = 16;
const BOUNCE_AMPLITUDE: f32 = 35.0;
const FAST_CHASE_SCALE: f32 = 0.06;
const FAST_CHASE_STEP: f32 = 100.0;
const SEARCH_RANGE: f32 = 400.0;
const HIT_WAIT: u16 = 30;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Trap {
    /// `mPathNo` / `mSpeedType` (`d_a_obj_trap.cpp:83-89`).
    pub path_no: u8,
    pub speed_type: u8,
    pub move_speed: f32,
    pub wait_frames: i16,
    /// `mPathPoint` (`:...`): which of the path's two ends the blade is heading from.
    pub point: u8,
    pub target: Vec3,
    pub start: Vec3,
    pub direction: Vec3,
    pub direction_valid: bool,
    pub next_pos: Vec3,
    pub fast_move: Vec3,
    pub step: Vec3,
    pub path_length: f32,
    pub wait_timer: i16,
    pub bounce_timer: u16,
    pub bounce_amplitude: f32,
    pub bounce_offset: Vec3,
    pub vibrate_timer: u16,
    pub original_pitch: i16,
    pub mode: u8,
    /// Whether the create-time path placement has run.
    pub placed: bool,
    /// The local hit-once timer standing in for the CcD body.
    pub hit_timer: u16,
}

impl Trap {
    /// `_create`'s parameter decode (`d_a_obj_trap.cpp:83-92`).
    pub fn spawn(parameters: u32) -> Self {
        let speed_type = {
            let raw = ((parameters >> 8) & 0xF) as u8;
            if raw == 0xF { 0 } else { raw }
        };
        let speed_type = usize::from(speed_type).min(SPEED_TABLE.len() - 1);
        Self {
            path_no: parameters as u8,
            speed_type: speed_type as u8,
            move_speed: SPEED_TABLE[speed_type],
            wait_frames: WAIT_TABLE[speed_type],
            point: 0,
            target: Vec3::ZERO,
            start: Vec3::ZERO,
            direction: Vec3::ZERO,
            direction_valid: false,
            next_pos: Vec3::ZERO,
            fast_move: Vec3::ZERO,
            step: Vec3::ZERO,
            path_length: 0.0,
            wait_timer: 0,
            bounce_timer: 0,
            bounce_amplitude: 0.0,
            bounce_offset: Vec3::ZERO,
            vibrate_timer: 0,
            original_pitch: 0,
            mode: MODE_MOVE,
            placed: false,
            hit_timer: 0,
        }
    }

    /// `set_move_info` (`d_a_obj_trap.cpp:200-220`): the segment the blade walks,
    /// between the path's two points at the actor's own height.
    fn set_move_info(&mut self, path: &super::path::Path, actor_y: f32) {
        let from = path
            .points
            .get(usize::from(self.point))
            .copied()
            .unwrap_or_default();
        let to = path
            .points
            .get(usize::from((self.point + 1) & 1))
            .copied()
            .unwrap_or_default();
        self.start = Vec3::new(from.pos.x, actor_y, from.pos.z);
        self.target = Vec3::new(to.pos.x, actor_y, to.pos.z);
        self.direction = self.target - self.start;
        self.direction_valid = self.direction.try_normalize().is_some();
        if self.direction_valid {
            self.direction = self.direction.normalize();
        }
        self.step = Vec3::ZERO;
        self.fast_move = self.direction * 100.0;
    }

    /// `check_arrival` (`:222-227`).
    fn check_arrival(&self) -> bool {
        abs_xz(self.next_pos - self.start) >= abs_xz(self.target - self.start)
    }

    /// `check_wall` (`:229-...`): three rays around the blade, the nearest hit
    /// pulled back by the forward reach.
    fn check_wall(&self, pos: Vec3, solid: Option<&Collision>) -> Vec3 {
        let Some(solid) = solid else {
            return Vec3::ZERO;
        };
        let forward = self.direction * 150.0;
        let height = Vec3::Y * 75.0;
        let mut result = Vec3::ZERO;
        for (angle, trans) in [(0i16, 0.0f32), (0x4000, 145.0), (-0x4000, 145.0)] {
            let offset = rotate_y(self.direction, angle) * trans + height;
            let start = pos + offset;
            let end = start + self.step + forward;
            if let Some(hit) = solid.line_cross(start, end) {
                let hit = hit.point - start;
                if result == Vec3::ZERO || abs_xz(result) > abs_xz(hit) {
                    result = hit + pos - forward;
                }
            }
        }
        result
    }

    /// `circle_search` (`:176-190`): the player close and ahead of the blade.
    fn circle_search(&self, pos: Vec3, player: Vec3) -> bool {
        let delta = player - pos;
        abs_xz(delta) <= SEARCH_RANGE
            && self.direction_valid
            && self.direction.x * delta.x + self.direction.z * delta.z >= 0.0
    }

    /// `set_vib_mode` (`:...-...`): start the shake and the bounce.
    fn set_vib_mode(&mut self, actor: &mut Actor) {
        self.original_pitch = actor.angle[0];
        self.vibrate_timer = VIBRATE_FRAMES;
        self.bounce_amplitude = BOUNCE_AMPLITUDE;
        self.bounce_timer = BOUNCE_FRAMES;
        self.bounce_offset = Vec3::ZERO;
        self.mode = MODE_VIBRATE;
    }

    /// `vibrate` (`:...`): the blade's pitch shakes out.
    fn vibrate(&mut self, actor: &mut Actor) {
        let angle = (self.vibrate_timer as i16).wrapping_mul(0x5555);
        actor.angle[0] = (288.0 * walk::from_s16(angle).sin()) as i16;
    }

    /// `bound` (`:...`): the blade's rebound offset decays.
    fn bound(&mut self) {
        let mut offset = self.direction * -1.0;
        self.next_pos -= self.bounce_offset;
        let angle = (self.bounce_timer as i16).wrapping_mul(0x4000);
        offset *= (self.bounce_amplitude * walk::from_s16(angle).sin()).abs();
        self.next_pos += offset;
        self.bounce_offset = offset;
        walk::add_calc(&mut self.bounce_amplitude, 0.0, 0.17, 35.0, 1.0);
    }
}

fn abs_xz(value: Vec3) -> f32 {
    (value.x * value.x + value.z * value.z).sqrt()
}

fn rotate_y(vector: Vec3, angle: i16) -> Vec3 {
    let (sin, cos) = walk::from_s16(angle).sin_cos();
    Vec3::new(
        vector.x * cos + vector.z * sin,
        vector.y,
        -vector.x * sin + vector.z * cos,
    )
}

/// `cLib_chasePosXZ`: move the x/z toward the target by at most `step`, answering
/// whether the target was reached.
fn chase_pos_xz(pos: &mut Vec3, target: Vec3, step: f32) -> bool {
    let mut reached = true;
    for (value, goal) in [(&mut pos.x, target.x), (&mut pos.z, target.z)] {
        if (*value - goal).abs() <= step {
            *value = goal;
        } else {
            reached = false;
            if *value < goal {
                *value += step;
            } else {
                *value -= step;
            }
        }
    }
    reached
}

pub fn is_trap(name: &str) -> bool {
    TRAP_ACTORS.contains(&name)
}

pub fn control(
    paths: Option<Res<StagePaths>>,
    solid: Option<Res<Collision>>,
    mut events: ResMut<SimEvents>,
    mut health: ResMut<Health>,
    mut traps: Query<(&mut Actor, &mut Trap), Without<Player>>,
    players: Query<&Player>,
) {
    let player = players.iter().next().copied();
    for (mut actor, mut trap) in &mut traps {
        let trap = &mut *trap;
        let actor = &mut *actor;
        let path = paths
            .as_deref()
            .and_then(|paths| paths.get(usize::from(trap.path_no), i32::from(actor.room)));
        if !trap.placed {
            trap.placed = true;
            if let Some(path) = path {
                if let Some(first) = path.points.first() {
                    actor.pos.x = first.pos.x;
                    actor.pos.z = first.pos.z;
                }
                trap.set_move_info(path, actor.pos.y);
                trap.path_length = abs_xz(trap.target - trap.start);
                trap.next_pos = actor.pos;
            }
        }
        trap.next_pos = actor.pos;
        match trap.mode {
            MODE_MOVE => {
                let mut next = trap.next_pos;
                let arrived = chase_pos_xz(&mut next, trap.target, trap.move_speed);
                trap.next_pos = next;
                trap.step = trap.next_pos - actor.pos;
                let wall = trap.check_wall(actor.pos, solid.as_deref());
                if wall != Vec3::ZERO {
                    trap.next_pos = wall;
                    trap.set_vib_mode(actor);
                    events.list.push(SimEvent::Se(SE_STOP));
                } else if arrived {
                    trap.set_vib_mode(actor);
                    events.list.push(SimEvent::Se(SE_STOP));
                } else if player.is_some_and(|player| trap.circle_search(actor.pos, player.pos)) {
                    trap.mode = MODE_FAST;
                } else {
                    events.list.push(SimEvent::Se(SE_MOVE));
                }
            }
            MODE_FAST => {
                let target = trap.fast_move;
                walk::add_calc(
                    &mut trap.step.x,
                    target.x,
                    FAST_CHASE_SCALE,
                    FAST_CHASE_STEP,
                    1.0,
                );
                walk::add_calc(
                    &mut trap.step.z,
                    target.z,
                    FAST_CHASE_SCALE,
                    FAST_CHASE_STEP,
                    1.0,
                );
                trap.next_pos += trap.step;
                let wall = trap.check_wall(actor.pos, solid.as_deref());
                if wall != Vec3::ZERO {
                    trap.next_pos = wall;
                    trap.set_vib_mode(actor);
                    events.list.push(SimEvent::Se(SE_STOP));
                } else if trap.check_arrival() {
                    trap.next_pos = trap.target;
                    trap.set_vib_mode(actor);
                    events.list.push(SimEvent::Se(SE_STOP));
                } else {
                    events.list.push(SimEvent::Se(SE_MOVE));
                }
            }
            MODE_VIBRATE => {
                if trap.vibrate_timer != 0 {
                    trap.vibrate(actor);
                    trap.vibrate_timer -= 1;
                }
                if trap.bounce_timer != 0 {
                    trap.bound();
                    trap.bounce_timer -= 1;
                }
                if trap.vibrate_timer == 0 {
                    actor.angle[0] = trap.original_pitch;
                    if trap.bounce_timer == 0 {
                        trap.wait_timer = trap.wait_frames;
                        trap.mode = MODE_WAIT;
                    }
                }
            }
            MODE_WAIT => {
                if trap.wait_timer > 0 {
                    trap.wait_timer -= 1;
                }
                if trap.wait_timer == 0 {
                    trap.point = (trap.point + 1) & 1;
                    if let Some(path) = path {
                        trap.set_move_info(path, actor.pos.y);
                    }
                    trap.mode = MODE_MOVE;
                }
            }
            _ => {}
        }
        actor.pos = trap.next_pos;
        // The CcD cylinder's reach, on a local hit-once timer (`d_a_obj_trap.cpp:46`).
        if let Some(player) = player {
            let delta = player.pos - actor.pos;
            let dxz = abs_xz(delta);
            let dy = delta.y - CYL_CENTER_Y;
            if trap.hit_timer == 0 && dxz <= CYL_RADIUS && dy.abs() <= CYL_HALF_HEIGHT {
                health.damage(1);
                trap.hit_timer = HIT_WAIT;
            }
        }
        trap.hit_timer = trap.hit_timer.saturating_sub(1);
    }
}
