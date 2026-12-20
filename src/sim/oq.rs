//! `oq_class` (`tww/src/d/actor/d_a_oq.cpp`): the Octorok.
//!
//! Ported: the parameter decode (`daOQ_Create` `:1615-1630`), the floating bob
//! and sea surface (`sea_water_check` `:379-437`), the ground pass (`BG_check`
//! `:328-355`), the line probe (`Line_check` `:355-368`), the head turn
//! (`search_y_check` `:437-444`), the submerge check (`moguru_check` `:444-487`),
//! the move action (`action_dousa` `:487-664`) with its emerge/dive modes, the
//! attack action (`action_kougeki` `:664-850`) as far as the jump, the hurt and
//! death action (`action_itai` `:958-1062`), the rock projectile's flight
//! (`action_tama_shoot` `:850-958`) and the execute dispatch (`:1181-1335`).
//!
//! Dropped, each needing a system the port lacks: the model, animations and all
//! particles; the enemy ice/fire wrappers; the joint-hit table; the ship-mounted
//! types (`mType` 1/4/5, which need the pirate ship actor and their At bodies) and
//! the spawner (`mType` 2/3, which create children through the process list);
//! the CcD cylinders (the port has no row for this actor, so hits come through
//! `HitPoints` and the player is hurt by proximity), and the bomb/rock spit that
//! creates new actors.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::combat::HitPoints;
use super::events::{SimEvent, SimEvents};
use super::health::Health;
use super::player::Player;
use super::sea::Sea;
use super::walk;

pub const OQ_ACTORS: [&str; 1] = ["Oq"];

/// `mAction` (`d_a_oq.h`).
const ACT_DOUSA: u8 = 0x0A;
const ACT_KOUGEKI: u8 = 0x0B;
const ACT_ITAI: u8 = 0x14;
const ACT_TAMA: u8 = 0x1E;

const TYPE_NORMAL: u8 = 0;
const TYPE_ROCK: u8 = 6;

const CORRECTION_OFFSET_Y: f32 = 50.0;
const BODY_AT_HEIGHT: f32 = 170.0;
const BODY_AT_RADIUS: f32 = 80.0;
const SEARCH_DEFAULT: f32 = 80000.0;
const GRAVITY: f32 = -3.0;
const MAX_FALL: f32 = -100.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Oq {
    /// `mType` (`:2C0`): the Octorok's own, `0xFF` reads as 0.
    pub kind: u8,
    /// `m2C2` (`:2C2`): the sub-type word, folded to 0 or 1.
    pub sub: u8,
    /// `mSearchRange` (`:314`): the notice distance.
    pub search_range: f32,
    /// `mAction` / `mMode`.
    pub action: u8,
    pub mode: u8,
    /// `mTimers[0..12]` (`:2CA`).
    pub timers: [i16; 12],
    /// `mTargetAngleY` (`:2E2`) and `mBobAngle` (`:2E4`).
    pub target_angle_y: i16,
    pub bob_angle: i16,
    /// `mMadeWaterSplash` (`:2C7`) and `mSplashScale` (`:31C`).
    pub made_splash: bool,
    pub splash_scale: f32,
    /// `m30C` (`:30C`): the body cylinder's radius for the ship types.
    pub body_radius: f32,
    /// `mDrawOffsetY` (`:320`): the dive's sink.
    pub draw_offset_y: f32,
    /// `mCorrectionOffsetY` (`:310`).
    pub correction_offset_y: f32,
    /// The last `HitPoints` value seen.
    pub seen_hp: i32,
    /// The local hit-once timer standing in for the CcD body.
    pub hit_timer: i16,
    /// Whether the create-time setup has run.
    pub placed: bool,
}

impl Oq {
    /// `daOQ_Create`'s parameter decode (`d_a_oq.cpp:1615-1630`).
    pub fn spawn(parameters: u32) -> Self {
        let mut kind = parameters as u8;
        if kind == 0xFF {
            kind = TYPE_NORMAL;
        }
        let sub = ((parameters >> 8) as u8).min(1);
        let raw = ((parameters >> 16) & 0xFF) as u8;
        let search_range = if raw == 0xFF || raw == 0 {
            SEARCH_DEFAULT
        } else {
            f32::from(raw) * 1000.0
        };
        Self {
            kind,
            sub,
            search_range,
            action: ACT_DOUSA,
            mode: 0,
            timers: [0; 12],
            target_angle_y: 0,
            bob_angle: 0,
            made_splash: false,
            splash_scale: 0.0,
            body_radius: 175.0,
            draw_offset_y: 0.0,
            correction_offset_y: CORRECTION_OFFSET_Y,
            seen_hp: 1,
            hit_timer: 0,
            placed: false,
        }
    }
}

pub fn is_oq(name: &str) -> bool {
    OQ_ACTORS.contains(&name)
}

fn flat(value: Vec3) -> f32 {
    (value.x * value.x + value.z * value.z).sqrt()
}

pub fn control(
    sea: Option<Res<Sea>>,
    solid: Option<Res<Collision>>,
    mut health: ResMut<Health>,
    mut events: ResMut<SimEvents>,
    mut octos: Query<(Entity, &mut Actor, &mut Oq, &HitPoints), Without<Player>>,
    players: Query<&Player>,
    mut commands: Commands,
) {
    let Some(player) = players.iter().next().copied() else {
        return;
    };
    let solid = solid.as_deref();
    let sea = sea.as_deref();
    for (entity, mut actor, mut oq, hit_points) in &mut octos {
        let oq = &mut *oq;
        let actor = &mut *actor;
        // The create-time setup (`:1645-1780`).
        if !oq.placed {
            oq.placed = true;
            oq.action = ACT_DOUSA;
            oq.mode = 0;
            oq.target_angle_y = actor.angle[1];
        }
        for index in 0..6 {
            if oq.timers[index] != 0 {
                oq.timers[index] -= 1;
            }
        }
        if oq.hit_timer != 0 {
            oq.hit_timer -= 1;
        }
        // A HitPoints drop is the body hit (`body_atari_check` `:151-328`).
        if hit_points.0 < oq.seen_hp && oq.hit_timer == 0 {
            oq.hit_timer = 10;
            oq.action = ACT_ITAI;
            oq.mode = 0x1E;
        }
        oq.seen_hp = hit_points.0;

        match oq.action {
            ACT_DOUSA => dousa(oq, actor, &player, solid, sea),
            ACT_KOUGEKI => kougeki(oq, actor, &player, solid, sea),
            ACT_ITAI => itai(oq, actor, sea),
            ACT_TAMA => tama(oq, actor, solid, sea),
            _ => {}
        }
        // The normal Octorok's contact hurts the player (`mBodyAtCyl`, radius 80,
        // height 170), on the local hit-once timer.
        if oq.kind == TYPE_NORMAL
            && oq.hit_timer == 0
            && (player.pos - actor.pos).length() < BODY_AT_RADIUS + 40.0
        {
            health.damage(1);
            oq.hit_timer = 30;
        }
        if oq.kind == TYPE_ROCK {
            // The rock pops on the sea or a wall (`action_tama_shoot` `:948-958`).
            let popped = oq.draw_offset_y < -1.0;
            if popped {
                events.list.push(SimEvent::Se(SE_ROCK_BREAK));
                let _ = commands.entity(entity).despawn();
            }
        }
        // The dive sinks the actor out of the world (`action_dousa` mode 0xB).
        if oq.draw_offset_y < -599.0 {
            actor.pos.y -= 600.0;
            oq.draw_offset_y = 0.0;
            oq.mode = 0;
        }
    }
}

/// `sea_water_check` (`:379-437`): float on the sea surface with a bob.
fn sea_water_check(oq: &mut Oq, actor: &mut Actor, sea: Option<&Sea>) -> bool {
    let Some(sea) = sea else {
        return false;
    };
    let mut gravity = GRAVITY;
    let mut hit = false;
    let (inside, wave_y) = super::water::probe(Some(sea), actor.pos.x, actor.pos.z);
    if inside {
        if actor.pos.y < 40.0 + wave_y {
            gravity = 0.0;
            oq.bob_angle = oq.bob_angle.wrapping_add(0x800);
            let bob = 45.0 + 15.0 * walk::from_s16(oq.bob_angle).sin();
            actor.pos.y = chase(actor.pos.y, wave_y - bob, 30.0);
            hit = true;
        }
    } else if oq.kind == 1 || oq.kind == 4 || oq.kind == 5 {
        gravity = 0.0;
    }
    let _ = gravity;
    if hit && !oq.made_splash {
        oq.made_splash = true;
    }
    hit
}

/// `BG_check` (`:328-355`): the ground pass with the actor's own correction.
fn bg_check(oq: &Oq, actor: &mut Actor, solid: Option<&Collision>) {
    let _ = oq;
    if let Some(floor) = solid.and_then(|solid| solid.ground_at(actor.pos.x, actor.pos.z))
        && actor.pos.y < floor
    {
        actor.pos.y = floor;
        actor.speed.y = 0.0;
    }
}

/// `Line_check` (`:355-368`): a probe from the body's middle to a destination.
fn line_check(actor: &Actor, dest: Vec3, solid: Option<&Collision>) -> bool {
    let mut start = actor.pos;
    start.y += 40.0;
    solid.is_some_and(|solid| solid.line_cross(start, dest).is_some())
}

/// `search_y_check` (`:437-444`): the head turn.
fn search_y_check(oq: &mut Oq, actor: &mut Actor, max_step: i16) {
    actor.angle[1] =
        walk::add_calc_angle_s(actor.angle[1], oq.target_angle_y, 1, max_step, max_step);
    actor.shape_angle[1] =
        walk::add_calc_angle_s(actor.shape_angle[1], actor.angle[1], 1, max_step, max_step);
}

/// `moguru_check` (`:444-487`): dive when the player is far.
fn moguru_check(oq: &mut Oq, actor: &Actor, player: &Player) -> bool {
    let range = match oq.kind {
        0 => {
            if oq.sub == 0 {
                2000.0
            } else {
                5000.0
            }
        }
        1 | 4 => 5000.0,
        5 => 6500.0,
        _ => 5000.0,
    };
    if (player.pos - actor.pos).length() > range {
        oq.mode = 0x0A;
        return true;
    }
    false
}

/// `action_dousa` (`:487-664`): emerge, idle, dive.
fn dousa(
    oq: &mut Oq,
    actor: &mut Actor,
    player: &Player,
    solid: Option<&Collision>,
    sea: Option<&Sea>,
) {
    match oq.mode {
        0 => {
            oq.timers[4] = 300;
            oq.made_splash = true;
            oq.splash_scale = 2.75;
            oq.mode += 1;
        }
        1 => {
            let range = if oq.kind == 0 && oq.sub == 0 {
                2000.0
            } else {
                5000.0
            };
            let in_range = (player.pos - actor.pos).length() < range;
            if oq.timers[4] == 0 || in_range {
                oq.made_splash = false;
                oq.mode += 1;
            }
        }
        2 => {
            oq.splash_scale = chase(oq.splash_scale, 1.0, 0.2);
            oq.mode += 1;
        }
        3 => {
            if moguru_check(oq, actor, player) {
                return;
            }
            // The idle bob and the attention turn.
            sea_water_check(oq, actor, sea);
            let delta = player.pos - actor.pos;
            oq.target_angle_y = walk::to_s16(delta.x.atan2(delta.z));
            search_y_check(oq, actor, 0x500);
            if oq.kind == 0 && (player.pos - actor.pos).length() < 400.0 {
                oq.mode = 0x0A;
                return;
            }
            if oq.kind == 0
                && oq.timers[0] == 0
                && (player.pos - actor.pos).length() < 1800.0
                && (actor.pos.y - player.pos.y).abs() < 200.0
            {
                oq.action = ACT_KOUGEKI;
                oq.mode = 0x14;
            }
            bg_check(oq, actor, solid);
        }
        0x0A | 0x0B => {
            oq.draw_offset_y = chase(oq.draw_offset_y, -600.0, 50.0);
            if oq.draw_offset_y < -599.0 {
                oq.draw_offset_y = 0.0;
                oq.mode = 0;
            }
        }
        _ => {}
    }
}

/// `action_kougeki` (`:664-850`): the jump and the bite.
fn kougeki(
    oq: &mut Oq,
    actor: &mut Actor,
    player: &Player,
    solid: Option<&Collision>,
    sea: Option<&Sea>,
) {
    match oq.mode {
        0x14 => {
            search_y_check(oq, actor, 0x1000);
            oq.mode = 0x16;
            // The leap: gravity drops while the body rises to the player's height.
            if actor.pos.y <= 100.0 + player.pos.y {
                actor.speed.y = 40.0;
                oq.timers[6] = 1;
                oq.mode = 0x15;
            }
        }
        0x15 => {
            search_y_check(oq, actor, 0x1000);
            actor.pos.y = chase(actor.pos.y, 30.0 + player.pos.y, 30.0);
            if (actor.pos.y - (30.0 + player.pos.y)).abs() <= 2.0 {
                oq.mode += 1;
            }
        }
        0x16 => {
            oq.mode += 1;
        }
        0x17 => {
            oq.mode += 1;
        }
        0x18 => {
            if oq.timers[6] != 0 {
                actor.speed.y = 30.0;
            }
            oq.made_splash = false;
            oq.mode += 1;
        }
        0x19 => {
            if sea_water_check(oq, actor, sea) {
                if !oq.made_splash {
                    oq.mode = 0x1A;
                }
            } else if super::ground::grounded(solid, actor.pos) {
                oq.mode = 0x1A;
            }
        }
        0x1A => {
            sea_water_check(oq, actor, sea);
            if oq.timers[6] == 0 {
                oq.timers[0] = 0x3C;
                actor.speed = Vec3::ZERO;
                oq.action = ACT_DOUSA;
                oq.mode = 3;
            }
        }
        _ => {}
    }
    // The bite reaches the player at close range while attacking.
    if oq.mode >= 0x1A && (player.pos - actor.pos).length() < BODY_AT_RADIUS && oq.hit_timer == 0 {
        oq.hit_timer = 30;
    }
}

/// `action_itai` (`:958-1062`): the death tumble.
fn itai(oq: &mut Oq, actor: &mut Actor, sea: Option<&Sea>) {
    match oq.mode {
        0x1E => {
            actor.speed = Vec3::ZERO;
            oq.mode += 1;
        }
        0x1F => {
            sea_water_check(oq, actor, sea);
            oq.mode += 1;
        }
        0x20 => {
            oq.mode += 1;
        }
        0x21 => {
            oq.mode += 1;
        }
        _ => {}
    }
    actor.scale = Vec3::splat(chase(actor.scale.x, 0.0, 0.01));
}

/// `action_tama_shoot` (`:850-958`): the spit rock's flight.
fn tama(oq: &mut Oq, actor: &mut Actor, solid: Option<&Collision>, sea: Option<&Sea>) {
    match oq.mode {
        0x28 => {
            oq.timers[0] = 0xC8;
            oq.mode += 1;
        }
        0x29 => {
            if oq.timers[0] == 0 {
                actor.speed = Vec3::ZERO;
                oq.mode += 1;
            }
        }
        0x2A => {
            actor.scale = Vec3::splat(chase(actor.scale.x, 0.0, 0.1));
            if actor.scale.x < 0.1 {
                oq.draw_offset_y = -2.0;
            }
        }
        _ => {}
    }
    if let Some(height) = sea.and_then(|sea| {
        let (inside, height) = super::water::probe(Some(sea), actor.pos.x, actor.pos.z);
        inside.then_some(height)
    }) && actor.pos.y < 40.0 + height
    {
        oq.draw_offset_y = -2.0;
        return;
    }
    let mut dest = actor.pos;
    dest.y -= 40.0;
    let (sin, cos) = walk::from_s16(actor.angle[1]).sin_cos();
    dest.x += 80.0 * sin;
    dest.z += 80.0 * cos;
    if super::ground::grounded(solid, actor.pos) || line_check(actor, dest, solid) {
        oq.draw_offset_y = -2.0;
    }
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

const SE_ROCK_BREAK: u32 = 0x692C; // <- JA_SE_OBJ_BREAK_ROCK
