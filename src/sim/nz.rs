//! `nz_class` (`tww/src/d/actor/d_a_nz.cpp`): the Rat.
//!
//! Ported: the parameter decode (`daNZ_Create` `:2259-2283`), the six-probe wall
//! fit and base AI (`nz_move` `:707-1013`), the lunge (`nz2_move` `:1062-1137`),
//! the knock-down (`nz3_move` `:1137-1179`), the hurt and death flight
//! (`nz5_move` `:1472-1633`), the flee loop (`nz6_move`'s wall walk shape,
//! `:1698-1891` through `nezumi_move` `:1654-1698`) and the execute's action
//! dispatch and motion (`:1891-2060`).
//!
//! Dropped, each needing a system the port lacks: the model, tail line matrix,
//! whisker joints and smoke emitters; the enemy ice/fire wrappers; the `NZG`
//! rat-hole child and the carried bomb/item processes (`nz4_move`, `bomb_catch_SUB`,
//! the bomb-carrying `nz6_move` modes); and the CcD cylinder (the port has no row
//! for this actor, so hits come through `HitPoints` and the player is hurt by
//! proximity on a local timer).

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::bomb::Bomb;
use super::collision::Collision;
use super::combat::HitPoints;
use super::events::{SimEvent, SimEvents};
use super::ground;
use super::health::Health;
use super::player::Player;
use super::walk;

pub const NZ_ACTORS: [&str; 1] = ["nezumi"];

const ACTION_NZ_MOVE: u8 = 0;
const ACTION_NZ2_MOVE: u8 = 1;
const ACTION_NZ3_MOVE: u8 = 2;
const ACTION_NZ5_MOVE: u8 = 3;

const MODE_NZ_MOVE_0: u16 = 0;
const MODE_NZ_MOVE_1: u16 = 1;
const MODE_NZ_MOVE_2: u16 = 2;
const MODE_NZ_MOVE_3: u16 = 3;
const MODE_NZ_MOVE_4: u16 = 4;
const MODE_NZ_MOVE_5: u16 = 5;
const MODE_NZ_MOVE_6: u16 = 6;
const MODE_NZ_MOVE_7: u16 = 7;

const MODE_NZ2_MOVE_20: u16 = 20;
const MODE_NZ2_MOVE_21: u16 = 21;
const MODE_NZ2_MOVE_22: u16 = 22;
const MODE_NZ2_MOVE_23: u16 = 23;

const MODE_NZ5_MOVE_50: u16 = 50;
const MODE_NZ5_MOVE_52: u16 = 52;
const MODE_NZ5_MOVE_53: u16 = 53;
const MODE_NZ5_MOVE_54: u16 = 54;
const MODE_NZ5_MOVE_55: u16 = 55;
const MODE_NZ5_MOVE_56: u16 = 56;

const GRAVITY: f32 = -5.0;
/// `JA_SE_CV_NZ_DAMAGE` (`JAZelAudio_SE.h:707`).
const SE_NZ_DAMAGE: u32 = 0x481B;
const MAX_FALL: f32 = -30.0;
const RUN_SPEED: f32 = 20.0;
const ANGLE_STEP: i16 = 0x1000;
const PROBE_STEP: i16 = 0x1000;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Nz {
    /// `m2B4` (`:2265`): the parameter's low byte.
    pub kind: u8,
    /// `m2B5` (`:2266`): the carry variant, `0xFF` folded to 0.
    pub holding: u8,
    /// `m979` (`:2268`): the parameter's top byte, the switch.
    pub switch_no: u8,
    /// `m2BC` and `m2BD`: the action and its step.
    pub action: u8,
    pub mode: u16,
    /// `mTimers[0..5]`.
    pub timers: [i16; 5],
    /// `m580`: the aimed angle.
    pub aim: i16,
    /// `mHeadRot.y` and `m300`: the head turn and its target.
    pub head_rot: i16,
    pub head_target: i16,
    /// `m2CC`: the remaining head sweeps, and `m2D0`: a counter.
    pub count: u8,
    pub mode_a: u8,
    /// `m31C`: the point the head faces after a hit.
    pub last_pos: Vec3,
    /// `m304`: the collider's centre.
    pub body: Vec3,
    /// `mHitTimer` (`:2F4`).
    pub hit_timer: i16,
    /// The last `HitPoints` value seen.
    pub seen_hp: i32,
    /// Wall probe bits of the last tick.
    pub wall_bits: u8,
    /// The port's stand-in for `cM_rnd`.
    pub seed: u32,
    /// The bomb or item the rat holds (`mHeldID`, `:2C4`).
    pub held: Option<Entity>,
    /// Frames left before the held bomb is lit and dropped.
    pub carry_timer: i16,
    /// Whether the create-time placement has run.
    pub placed: bool,
}

impl Nz {
    /// `daNZ_Create`'s parameter decode (`:2265-2271`).
    pub fn spawn(parameters: u32) -> Self {
        let mut holding = (parameters >> 8) as u8;
        if holding == 0xFF {
            holding = 0;
        }
        let mut kind = parameters as u8;
        if kind == 0xFF {
            kind = 0;
        }
        Self {
            kind,
            holding,
            switch_no: (parameters >> 24) as u8,
            action: ACTION_NZ_MOVE,
            mode: MODE_NZ_MOVE_0,
            timers: [0; 5],
            aim: 0,
            head_rot: 0,
            head_target: 0,
            count: 0,
            mode_a: 0,
            last_pos: Vec3::ZERO,
            body: Vec3::ZERO,
            hit_timer: 0,
            seen_hp: 1,
            wall_bits: 0,
            seed: 0x0BAD_F00D,
            held: None,
            carry_timer: 0,
            placed: false,
        }
    }

    fn rnd_f(&mut self, range: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let unit = (self.seed >> 8) as f32 / 16777216.0;
        unit * range
    }

    fn rnd_fx(&mut self, range: f32) -> f32 {
        self.rnd_f(2.0) * range - range
    }
}

pub fn is_nz(name: &str) -> bool {
    NZ_ACTORS.contains(&name)
}

fn flat(value: Vec3) -> f32 {
    (value.x * value.x + value.z * value.z).sqrt()
}

fn distance_angle(a: i16, b: i16) -> u16 {
    b.wrapping_sub(a).unsigned_abs()
}

fn chase(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else if value < target {
        value + step
    } else {
        value - step
    }
}

/// The six wall probes of `nz_move` (`:756-800`): offsets around the body, the
/// first four or six cast from a point 50 above the actor.
const CHECK_X: [f32; 6] = [0.0, 0.0, 50.0, -50.0, -1.0, 1.0];
const CHECK_Y: [f32; 6] = [-50.0, -50.0, -150.0, -150.0, 100.0, 100.0];
const CHECK_Z: [f32; 6] = [150.0, -150.0, 0.0, 0.0, 200.0, 200.0];
const CHECK_BIT: [u8; 6] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20];

pub fn control(
    solid: Option<Res<Collision>>,
    mut health: ResMut<Health>,
    mut events: ResMut<SimEvents>,
    mut rats: Query<(Entity, &mut Actor, &mut Nz, &HitPoints), (Without<Player>, Without<Bomb>)>,
    mut bombs: Query<(Entity, &mut Bomb, &mut Actor), (With<Bomb>, Without<Nz>)>,
    players: Query<&Player>,
    mut commands: Commands,
) {
    let Some(player) = players.iter().next().copied() else {
        return;
    };
    let solid = solid.as_deref();
    for (entity, mut actor, mut nz, hit_points) in &mut rats {
        let nz = &mut *nz;
        let actor = &mut *actor;
        if !nz.placed {
            nz.placed = true;
            actor.speed = Vec3::ZERO;
            actor.gravity = -3.0;
            nz.aim = actor.angle[1];
        }
        for timer in nz.timers.iter_mut() {
            if *timer != 0 {
                *timer -= 1;
            }
        }
        if nz.hit_timer != 0 {
            nz.hit_timer -= 1;
        }
        // A HitPoints drop is the body hit (`body_atari_check` `:661-707`).
        if hit_points.0 < nz.seen_hp && nz.hit_timer == 0 {
            nz.hit_timer = 8;
            nz.action = ACTION_NZ5_MOVE;
            nz.mode = MODE_NZ5_MOVE_50;
            events.list.push(SimEvent::Se(SE_NZ_DAMAGE));
        }
        nz.seen_hp = hit_points.0;

        match nz.action {
            ACTION_NZ_MOVE => base_move(nz, actor, &player, solid),
            ACTION_NZ2_MOVE => lunge(nz, actor, &player, solid),
            ACTION_NZ3_MOVE => knocked(nz, actor, solid),
            ACTION_NZ5_MOVE => hurt(nz, actor),
            _ => {}
        }

        // The execute's motion (`:1955-1990`): stick speed along the facing, then
        // gravity for every non-base action.
        let (sin, cos) = walk::from_s16(actor.angle[1]).sin_cos();
        let (sin_x, cos_x) = walk::from_s16(actor.angle[0]).sin_cos();
        let speed = Vec3::new(
            sin * cos_x * actor.speed_f,
            sin_x * actor.speed_f,
            cos * cos_x * actor.speed_f,
        );
        if nz.action == ACTION_NZ_MOVE {
            actor.speed = speed;
        } else {
            actor.speed.x = speed.x;
            actor.speed.z = speed.z;
            actor.gravity = GRAVITY;
            actor.speed.y = (actor.speed.y + actor.gravity).max(MAX_FALL);
        }
        actor.pos += actor.speed;
        if let Some(floor) = solid.and_then(|solid| solid.ground_at(actor.pos.x, actor.pos.z))
            && actor.pos.y < floor
        {
            actor.pos.y = floor;
            actor.speed.y = 0.0;
        }
        // The bomb carries with the rat (`nz4_move`/`nz6_move`): found, held,
        // lit and dropped. The reference walks it back into the rat hole first;
        // the hole actor is not in this sim, so the timer stands for that trip.
        if let Some(held) = nz.held {
            match bombs.get_mut(held) {
                Ok((_, mut bomb, mut bomb_actor)) => {
                    bomb_actor.pos = actor.pos + Vec3::new(0.0, 60.0, 0.0);
                    bomb.carried = true;
                    bomb.no_gravity = true;
                    if nz.carry_timer > 0 {
                        nz.carry_timer -= 1;
                    } else {
                        bomb.fuse();
                        bomb.release();
                        nz.held = None;
                    }
                }
                Err(_) => nz.held = None,
            }
        } else {
            let mut best: Option<(Entity, f32)> = None;
            for (entity, _, bomb_actor) in &mut bombs {
                let distance = (bomb_actor.pos - actor.pos).length();
                if distance < 200.0 && best.is_none_or(|(_, closest)| distance < closest) {
                    best = Some((entity, distance));
                }
            }
            if let Some((entity, _)) = best {
                nz.held = Some(entity);
                nz.carry_timer = 120;
            }
        }
        // The body's contact hurts the player on the local hit-once timer.
        if nz.hit_timer == 0 && (player.pos - actor.pos).length() < 40.0 {
            health.damage(1);
            nz.hit_timer = 40;
        }
        if actor.pos.y < nz.last_pos.y - 1000.0 && nz.last_pos != Vec3::ZERO {
            let _ = commands.entity(entity).despawn();
        }
    }
}

/// `nz_move` (`:707-1013`): the wall fit and the wander/flee cycle.
fn base_move(nz: &mut Nz, actor: &mut Actor, player: &Player, solid: Option<&Collision>) {
    // The wall probe block (`:756-800`).
    let mut bits = 0u8;
    if let Some(solid) = solid {
        let origin = actor.pos + Vec3::new(0.0, 50.0, 0.0);
        let count = if actor.angle[0].abs() < 0x1000 { 6 } else { 4 };
        let (sin_y, cos_y) = walk::from_s16(actor.angle[1]).sin_cos();
        let (sin_x, cos_x) = walk::from_s16(actor.angle[0]).sin_cos();
        let (sin_z, cos_z) = walk::from_s16(actor.angle[2]).sin_cos();
        let mut ends = [Vec3::ZERO; 6];
        for index in 0..6 {
            let local = Vec3::new(CHECK_X[index], CHECK_Y[index], CHECK_Z[index]);
            // Y then X then Z rotation of the local offset.
            let x = local.x * cos_y + local.z * sin_y;
            let z = -local.x * sin_y + local.z * cos_y;
            let y = local.y * cos_x - z * sin_x;
            let z = local.y * sin_x + z * cos_x;
            let x = x * cos_z - y * sin_z;
            let y = x * sin_z + y * cos_z;
            ends[index] = origin + Vec3::new(x, y, z);
        }
        for index in 0..count {
            if solid.line_cross(origin, ends[index]).is_some() {
                bits |= CHECK_BIT[index];
            }
        }
    }
    nz.wall_bits = bits;

    match nz.mode {
        MODE_NZ_MOVE_0 => {
            nz.mode = MODE_NZ_MOVE_1;
            nz.head_target = 0;
            nz.head_rot = 0;
            nz.count = nz.rnd_f(8.0) as u8;
            nz.timers[2] = 15;
            nz.timers[3] = i16::from(nz.count) * 30;
            actor.speed.y = 0.0;
            actor.angle[0] = 0;
        }
        MODE_NZ_MOVE_1 => {
            actor.speed_f = chase(actor.speed_f, 0.0, 10.0);
            nz.head_rot = walk::add_calc_angle_s(nz.head_rot, nz.head_target, 1, 0x2000, 0x2000);
            if nz.timers[2] == 0 {
                if nz.count != 0 {
                    nz.head_target = if nz.count & 1 == 0 { 16000 } else { -16000 };
                    nz.count -= 1;
                } else {
                    nz.head_target = 0;
                }
                nz.timers[2] = 30;
            }
            if nz.timers[3] == 0 {
                nz.aim =
                    walk::to_s16((nz.last_pos.x - actor.pos.x).atan2(nz.last_pos.z - actor.pos.z))
                        .wrapping_add(8000);
                nz.mode = MODE_NZ_MOVE_2;
            }
            if (player.pos - actor.pos).length() < 500.0 {
                let facing =
                    walk::to_s16((actor.pos.x - player.pos.x).atan2(actor.pos.z - player.pos.z));
                let gap = distance_angle(walk::to_s16(player.yaw), facing);
                if gap < 0x2A71 {
                    nz.mode = MODE_NZ_MOVE_6;
                } else {
                    actor.angle[2] = 0;
                    nz.action = ACTION_NZ2_MOVE;
                    nz.mode = MODE_NZ2_MOVE_20;
                }
            }
        }
        MODE_NZ_MOVE_2 => {
            nz.mode += 1;
            nz.head_target = 0;
            nz.head_rot = 0;
            nz.mode_a = 0;
            actor.speed.y = 0.0;
            actor.speed_f = RUN_SPEED;
            nz.timers[0] = nz.rnd_f(30.0) as i16 + 30;
        }
        MODE_NZ_MOVE_3 => {
            if actor.angle[0].unsigned_abs() > 0x7F80 && player.pos.y + 400.0 < actor.pos.y {
                nz.mode_a = nz.mode_a.wrapping_add(1);
                if nz.mode_a & 0x1F == 0 {
                    nz.count = 0;
                }
            }
            if nz.last_pos == Vec3::ZERO {
                nz.last_pos = actor.pos;
            }
            if actor.angle[0] == 0 && actor.angle[2] == 0 {
                if (player.pos - actor.pos).length() < 500.0 {
                    if distance_angle(
                        walk::to_s16(player.yaw),
                        walk::to_s16(
                            (actor.pos.x - player.pos.x).atan2(actor.pos.z - player.pos.z),
                        ),
                    ) < 0x2A71
                    {
                        nz.mode = MODE_NZ_MOVE_6;
                    } else {
                        actor.angle[2] = 0;
                        nz.action = ACTION_NZ2_MOVE;
                        nz.mode = MODE_NZ2_MOVE_20;
                    }
                } else if nz.timers[0] == 0 {
                    nz.mode = MODE_NZ_MOVE_0;
                }
            }
        }
        MODE_NZ_MOVE_4 => {
            nz.timers[0] = nz.rnd_f(10.0) as i16 + 10;
            nz.head_target = 0;
            nz.head_rot = 0;
            nz.mode += 1;
        }
        MODE_NZ_MOVE_5 => {
            actor.speed_f = chase(actor.speed_f, 0.0, 5.0);
            nz.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
            if nz.timers[0] == 0 {
                nz.mode = MODE_NZ_MOVE_6;
            }
        }
        MODE_NZ_MOVE_6 => {
            nz.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z))
                .wrapping_add(-0x8000)
                .wrapping_add(nz.rnd_fx(8000.0) as i16);
            actor.speed_f = RUN_SPEED;
            nz.timers[1] = 30;
            nz.mode_a = 0;
            nz.mode += 1;
        }
        MODE_NZ_MOVE_7 => {
            if actor.angle[0].unsigned_abs() > 0x7F80 && player.pos.y + 400.0 < actor.pos.y {
                nz.mode_a = nz.mode_a.wrapping_add(1);
            }
            if actor.angle[0] == 0 && actor.angle[2] == 0 {
                if nz.timers[1] == 0 {
                    nz.aim = walk::to_s16(
                        (player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z),
                    )
                    .wrapping_add(-0x8000)
                    .wrapping_add(nz.rnd_fx(8000.0) as i16);
                    nz.timers[1] = 30;
                }
                if (player.pos - actor.pos).length() > 1200.0 {
                    nz.mode = MODE_NZ_MOVE_0;
                }
            }
        }
        _ => {}
    }
    // The wall turn (`:800-806`, `:1000-1010`): the aim follows the open side.
    if actor.angle[0] == 0 && actor.angle[2] == 0 && (bits & 0x30) == 0x30 {
        nz.aim = nz.aim.wrapping_add(0x4000);
    }
    actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], nz.aim, 1, ANGLE_STEP, ANGLE_STEP);
    if bits == 0 {
        nz.action = ACTION_NZ3_MOVE;
        nz.mode = 0;
        actor.speed.y = 0.0;
        actor.speed_f = 0.0;
        actor.shape_angle = actor.angle;
    }
}

/// `nz2_move` (`:1062-1137`): the lunge at the player.
fn lunge(nz: &mut Nz, actor: &mut Actor, player: &Player, solid: Option<&Collision>) {
    match nz.mode {
        MODE_NZ2_MOVE_20 => {
            nz.mode += 1;
            actor.angle[0] = 0;
            actor.angle[2] = 0;
            actor.speed.y = 35.0;
            actor.speed_f = 40.0;
            actor.angle[1] =
                walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
        }
        MODE_NZ2_MOVE_21 => {
            actor.shape_angle[1] = actor.angle[1];
            actor.shape_angle[0] = actor.shape_angle[0].wrapping_add(0x1200);
            actor.shape_angle[2] = actor.angle[2];
            if nz.timers[4] == 0 && (player.pos - actor.pos).length() < 60.0 {
                nz.timers[4] = 60;
            }
            if ground::grounded(solid, actor.pos) {
                actor.shape_angle = actor.angle;
                nz.mode += 1;
            }
        }
        MODE_NZ2_MOVE_22 => {
            actor.speed_f *= 0.5;
            actor.speed.y = 20.0;
            actor.shape_angle = actor.angle;
            nz.mode += 1;
        }
        MODE_NZ2_MOVE_23 => {
            actor.shape_angle = actor.angle;
            actor.speed_f = chase(actor.speed_f, 0.0, 5.0);
            if actor.speed_f.abs() < 0.05 {
                actor.speed.y = 0.0;
                nz.timers[0] = nz.rnd_f(60.0) as i16 + 60;
                actor.angle[0] = 0;
                actor.angle[2] = 0;
                nz.action = ACTION_NZ_MOVE;
                nz.mode = MODE_NZ_MOVE_6;
            }
        }
        _ => {}
    }
}

/// `nz3_move` (`:1137-1179`): the fall after a hit.
fn knocked(nz: &mut Nz, actor: &mut Actor, solid: Option<&Collision>) {
    match nz.mode {
        0 => {
            nz.mode += 1;
            actor.angle[1] = actor.angle[1].wrapping_add(-0x8000);
            nz.aim = actor.angle[1];
            actor.angle[0] = 0;
            actor.angle[2] = 0;
            actor.gravity = -3.0;
            nz.timers[0] = 10;
        }
        1 => {
            actor.shape_angle[1] = actor.angle[1];
            actor.shape_angle[0] = actor.shape_angle[0].wrapping_add(0x2500);
            actor.shape_angle[2] = actor.angle[2];
            if ground::grounded(solid, actor.pos) {
                actor.shape_angle = actor.angle;
                actor.shape_angle[0] = 0;
                actor.angle[0] = 0;
                actor.shape_angle[2] = 0;
                actor.angle[2] = 0;
                actor.speed.y = 0.0;
                nz.mode += 1;
            }
        }
        2 => {
            nz.timers[0] = nz.rnd_f(60.0) as i16 + 60;
            nz.action = ACTION_NZ_MOVE;
            nz.mode = MODE_NZ_MOVE_0;
        }
        _ => {}
    }
}

/// `nz5_move` (`:1472-1633`): the hurt reaction and death flight.
fn hurt(nz: &mut Nz, actor: &mut Actor) {
    match nz.mode {
        MODE_NZ5_MOVE_50 => {
            actor.scale = Vec3::ONE;
            nz.mode = MODE_NZ5_MOVE_52;
        }
        MODE_NZ5_MOVE_52 => {
            actor.angle[1] =
                walk::to_s16((nz.last_pos.x - actor.pos.x).atan2(nz.last_pos.z - actor.pos.z))
                    .wrapping_add(-0x8000);
            actor.speed_f = 0.0;
            nz.mode += 1;
        }
        MODE_NZ5_MOVE_53 => {
            actor.speed_f = 10.0;
            actor.speed.y = 45.0;
            actor.gravity = -3.0;
            nz.mode += 1;
        }
        MODE_NZ5_MOVE_54 => {
            if actor.speed_f == 0.0 && actor.speed.y <= 0.0 {
                nz.mode += 1;
            }
        }
        MODE_NZ5_MOVE_55 => {
            actor.speed_f = 7.0;
            actor.speed.y = 30.0;
            actor.gravity = -3.0;
            nz.mode += 1;
        }
        MODE_NZ5_MOVE_56 => {
            nz.mode += 1;
        }
        _ => {}
    }
    actor.scale.x = chase(actor.scale.x, 0.0, 0.01);
    actor.scale.z = actor.scale.x;
    actor.scale.y = actor.scale.x;
}
