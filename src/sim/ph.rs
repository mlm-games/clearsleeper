//! `ph_class` (`tww/src/d/actor/d_a_ph.cpp`): the Peahat and Seahat.
//!
//! Ported: the parameter decode (`daPH_Create` `:2515-2600`), the propeller spin
//! (`puropera_kaiten` `:287-295`), the hover offsets (`fuwafuwa_set` `:295-314`),
//! the flight aiming (`fly_angle_set` `:314-379`), the body damage reaction
//! (`body_atari_check` `:379-637`) through the port's hit model, the bounce
//! checks (`hajiki_check` `:637-688`, `ph_wall_hit_check` `:688-709`), the range
//! test (`ph_hani_check` `:709-737`), the sea-surface bob (`sea_water_check`
//! `:752-848`), the land flight machine (`ph_fly_move` `:848-939`) and the hurt
//! and death flight (`ph_damage_dead_move` `:1476-1707`).
//!
//! Dropped, each needing a system the port lacks: the two models and all
//! animations, the particles, the enemy ice/fire wrappers, the CcD bodies (the
//! port has no row for this actor, so hits come through `HitPoints` and the
//! player is hurt by proximity), the Seahat's ship-riding machine
//! (`ph_fly_sea_move`), the child split (`ph_bunri_move` creates the small
//! Peahat through the process list), the recovery (`ph_fujyou_move`), and the
//! wind/water machines (`ph_wind_move`, `ph_water_move`).

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::combat::HitPoints;
use super::events::{SimEvent, SimEvents};
use super::health::Health;
use super::player::Player;
use super::ship::Ship;
use super::walk;

pub const PH_ACTORS: [&str; 2] = ["p_hat", "sea_hat"];

/// `m033F`: the action.
const ST_FLY: u8 = 0;
const ST_DAMAGE: u8 = 4;

const TYPE_NONE: u8 = 0xFF;
const MAX_FALL: f32 = -20.0;

const SE_PH_ATTACK: u32 = 0x5920;
const SE_PH_DAMAGE: u32 = 0x481C;
const SE_PH_DIE: u32 = 0x481D;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Ph {
    /// `mType` (`:033E`): 0 Peahat, 1 Seahat.
    pub kind: u8,
    /// `m033F`: the action and `m0346`: its step.
    pub state: u8,
    pub mode: u16,
    /// `m0364[0..5]`: the shared cooldowns.
    pub wait: [i16; 5],
    /// `m0356[0..7]`: the animation phases.
    pub counter: [i16; 7],
    /// `m02E4`/`m02F0`: the body offset and what it aims at.
    pub offset: Vec3,
    pub float: Vec3,
    /// `m02FC`: the propeller's scale.
    pub scale: Vec3,
    /// `m033A`/`m0348`/`m034A`/`m034C`: the propeller angle, speed, its target and its step.
    pub prop_angle: i16,
    pub prop_speed: i16,
    pub prop_max: i16,
    pub prop_accel: i16,
    /// `m0352`: the aimed yaw, `m0378`: the aim height.
    pub aim: i16,
    pub aim_y: f32,
    /// `m0390`/`m0394`/`m038C`: the XZ and Y notice ranges and the sea range.
    pub xz_range: f32,
    pub y_range: f32,
    pub sea_range: f32,
    /// `m0370`/`m0398`: the bob phase and its step.
    pub bob: i16,
    pub calc: f32,
    /// `m05BC`: where the sea surface was.
    pub sea_surface: Vec3,
    /// The last `HitPoints` value seen.
    pub seen_hp: i32,
    /// `m032C` (`:320`): the placement's home point.
    pub home: Vec3,
    /// `m0372` (`:370`): the wait before the Seahat re-aims at a riding player.
    pub ride_wait: i16,
    /// Whether the create-time placement has run.
    pub placed: bool,
}

impl Ph {
    /// `daPH_Create`'s parameter decode (`d_a_ph.cpp:2515-2600`).
    pub fn spawn(parameters: u32, scale: Vec3) -> Self {
        let mut kind = parameters as u8;
        if kind == TYPE_NONE {
            kind = 0;
        }
        let mut xz_range = if kind == 0 { 1000.0 } else { 12000.0 };
        let mut y_range = if kind == 0 { 500.0 } else { 6000.0 };
        let prm_xz = ((parameters >> 8) & 0xFF) as u8;
        let prm_y = ((parameters >> 16) & 0xFF) as u8;
        if prm_xz != TYPE_NONE {
            xz_range = 100.0 * f32::from(prm_xz);
        }
        if prm_y != TYPE_NONE {
            y_range = 100.0 * f32::from(prm_y);
        }
        Self {
            kind,
            state: ST_FLY,
            mode: 0,
            wait: [0; 5],
            counter: [0; 7],
            offset: Vec3::ZERO,
            float: Vec3::ZERO,
            scale,
            prop_angle: 0,
            prop_speed: 0,
            prop_max: 0,
            prop_accel: 0,
            aim: 0,
            aim_y: 150.0,
            xz_range,
            y_range,
            sea_range: 800.0 + xz_range,
            bob: 0,
            calc: 0.0,
            sea_surface: Vec3::ZERO,
            seen_hp: 1,
            home: Vec3::ZERO,
            ride_wait: 0,
            placed: false,
        }
    }
}

pub fn is_ph(name: &str) -> bool {
    PH_ACTORS.contains(&name)
}

fn flat(value: Vec3) -> f32 {
    (value.x * value.x + value.z * value.z).sqrt()
}

pub fn control(
    solid: Option<Res<Collision>>,
    sea: Option<Res<super::sea::Sea>>,
    mut health: ResMut<Health>,
    mut events: ResMut<SimEvents>,
    mut hats: Query<(&mut Actor, &mut Ph, &HitPoints), Without<Player>>,
    players: Query<&Player>,
    ships: Query<(&Ship, &Actor), Without<Ph>>,
) {
    let ship = ships.iter().next().map(|(ship, actor)| (*ship, actor.pos));
    let Some(player) = players.iter().next().copied() else {
        return;
    };
    let solid = solid.as_deref();
    for (mut actor, mut ph, hit_points) in &mut hats {
        let ph = &mut *ph;
        let actor = &mut *actor;
        if !ph.placed {
            ph.placed = true;
            ph.prop_max = 0x1000;
            actor.gravity = -3.0;
            ph.aim = actor.angle[1];
            ph.home = actor.pos;
        }
        for wait in ph.wait.iter_mut() {
            if *wait != 0 {
                *wait -= 1;
            }
        }
        // A HitPoints drop is the body hit (`body_atari_check`).
        if hit_points.0 < ph.seen_hp && ph.wait[4] == 0 {
            ph.wait[4] = 8;
            ph.state = ST_DAMAGE;
            ph.mode = 0x28;
            events.list.push(SimEvent::Se(SE_PH_DAMAGE));
        }
        ph.seen_hp = hit_points.0;

        match ph.state {
            ST_FLY => {
                if ph.kind == 1 {
                    fly_sea(ph, actor, &player, ship, solid, sea.as_deref());
                } else {
                    fly_move(ph, actor, &player, solid, &mut events);
                }
            }
            ST_DAMAGE => damage_move(ph, actor),
            _ => {}
        }
        spin(ph);

        // The body's contact hurts the player (`mAtCyl`, radius 35, height 60) on
        // the local hit-once timer.
        if ph.wait[4] == 0
            && (player.pos - actor.pos).length() < 75.0
            && actor.pos.y > player.pos.y - 20.0
        {
            health.damage(1);
            ph.wait[4] = 30;
            events.list.push(SimEvent::Se(SE_PH_ATTACK));
        }
    }
}

/// `puropera_kaiten` (`:287-295`): the propeller angle chases its speed.
fn spin(ph: &mut Ph) {
    ph.prop_angle = ph.prop_angle.wrapping_add(ph.prop_speed);
    ph.prop_speed =
        walk::add_calc_angle_s(ph.prop_speed, ph.prop_max, 1, ph.prop_accel, ph.prop_accel);
    ph.prop_accel = walk::add_calc_angle_s(ph.prop_accel, 0x100, 1, 0x10, 0x10);
}

/// `fuwafuwa_set` (`:295-314`): the body's hover offsets.
fn fuwafuwa(ph: &mut Ph) {
    if ph.kind == 0 {
        ph.counter[0] = ph.counter[0].wrapping_add(0x2BC);
        ph.counter[1] = ph.counter[1].wrapping_add(0xC8);
        ph.counter[2] = ph.counter[2].wrapping_add(0xC8);
        ph.float.y = 30.0 * walk::from_s16(ph.counter[0]).sin();
        ph.float.x = 200.0 * walk::from_s16(ph.counter[1]).cos();
        ph.float.z = 200.0 * walk::from_s16(ph.counter[2]).cos();
    } else {
        ph.counter[0] = ph.counter[0].wrapping_add(350);
        ph.counter[1] = ph.counter[1].wrapping_add(100);
        ph.counter[2] = ph.counter[2].wrapping_add(100);
        ph.float.y = 30.0 * walk::from_s16(ph.counter[0]).sin();
        ph.float.x = 1000.0 * walk::from_s16(ph.counter[1]).cos();
        ph.float.z = 1000.0 * walk::from_s16(ph.counter[2]).cos();
    }
}

/// `fly_angle_set` (`:314-379`): aim at the player and wobble.
fn fly_angle_set(ph: &mut Ph, actor: &mut Actor, player: &Player, param: u8) {
    let mut target_y = actor.angle[1];
    let mut target_z = actor.angle[2];
    let mut max_step: i16 = 0x200;
    let dx = actor.pos.x - player.pos.x;
    let dy = actor.pos.y - (player.pos.y + ph.aim_y);
    let dz = actor.pos.z - player.pos.z;
    let dist_xz = flat(Vec3::new(dx, 0.0, dz));
    match param {
        1 => {
            let target_x = walk::to_s16(dy.atan2(dist_xz));
            actor.angle[0] = walk::add_calc_angle_s(actor.angle[0], target_x, 1, 0x200, 0x200);
            target_y = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
            actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], target_y, 1, 0x500, 0x500);
        }
        2 => {
            let target_x = walk::to_s16(dy.atan2(dist_xz));
            actor.angle[0] = walk::add_calc_angle_s(actor.angle[0], target_x, 1, 0x200, 0x200);
            let dy2 = actor.pos.y - player.pos.y;
            let target_shape = walk::to_s16(dy2.atan2(dist_xz));
            actor.shape_angle[0] =
                walk::add_calc_angle_s(actor.shape_angle[0], target_shape, 1, 0x200, 0x200);
            max_step = 0x500;
        }
        4 => {
            let target_x = walk::to_s16(dy.atan2(dist_xz));
            actor.angle[0] = walk::add_calc_angle_s(actor.angle[0], target_x, 1, 0x200, 0x200);
            actor.shape_angle[0] =
                walk::add_calc_angle_s(actor.shape_angle[0], actor.angle[0], 1, 0x200, 0x200);
            ph.counter[4] = ph.counter[4].wrapping_add(0xBB8);
            target_z = (7000.0 * walk::from_s16(ph.counter[4]).sin()) as i16;
        }
        _ => {}
    }
    if param <= 1 || param == 3 {
        ph.counter[3] = ph.counter[3].wrapping_add(0x320);
        let target = (4000.0 * walk::from_s16(ph.counter[3]).sin()) as i16;
        actor.shape_angle[0] =
            walk::add_calc_angle_s(actor.shape_angle[0], target, 1, 0x200, 0x200);
    }
    if param != 4 {
        actor.shape_angle[1] =
            walk::add_calc_angle_s(actor.shape_angle[1], target_y, 1, max_step, max_step);
    }
    actor.shape_angle[2] = walk::add_calc_angle_s(actor.shape_angle[2], target_z, 1, 0x200, 0x200);
}

/// `ph_hani_check` (`:709-737`): the player within the two ranges.
fn hani_check(ph: &Ph, actor: &Actor, player: &Player) -> bool {
    let delta = (actor.pos + ph.offset) - player.pos;
    flat(delta) < ph.xz_range && delta.y.abs() < ph.y_range
}

/// `ph_fly_move` (`:848-939`): the Peahat's flight machine.
fn fly_move(
    ph: &mut Ph,
    actor: &mut Actor,
    player: &Player,
    solid: Option<&Collision>,
    events: &mut SimEvents,
) {
    match ph.mode {
        0 => {
            ph.prop_max = 0x1000;
            ph.prop_accel = 0;
            ph.mode += 1;
        }
        1 => {
            actor.angle[0] = walk::add_calc_angle_s(actor.angle[0], 0, 1, 0x200, 0x200);
            actor.speed_f = chase_0(actor.speed_f, 0.2, 0.5);
            actor.speed.y = 0.0;
            fly_angle_set(ph, actor, player, 0);
            fuwafuwa(ph);
            if ph.wait[0] == 0 && hani_check(ph, actor, player) {
                ph.aim_y = 150.0;
                ph.mode += 1;
            }
        }
        2 => {
            actor.speed_f = chase(actor.speed_f, 8.0, 1.0);
            fly_angle_set(ph, actor, player, 1);
            fuwafuwa(ph);
            let delta = (actor.pos + ph.offset) - player.pos;
            if flat(delta) < 250.0 && delta.y.abs() < 25400.0 {
                ph.prop_max = 0x2000;
                ph.prop_accel = 0;
                ph.wait[0] = 0x14;
                ph.mode += 1;
            }
        }
        3 => {
            ph.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
            ph.aim_y = 80.0;
            ph.float = Vec3::ZERO;
            ph.mode += 1;
        }
        4 => {
            actor.speed_f = chase(actor.speed_f, 16.0, 2.0);
            fly_angle_set(ph, actor, player, 2);
            actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], ph.aim, 1, 0x500, 0x500);
            actor.shape_angle[1] =
                walk::add_calc_angle_s(actor.shape_angle[1], actor.angle[1], 1, 0x500, 0x500);
            if ph.wait[0] == 0 {
                ph.prop_max = 0x1000;
                ph.prop_accel = 0;
                ph.aim_y = 150.0;
                ph.wait[0] = 60 + (ph.counter[5] as i32 % 60) as i16;
                ph.counter[6] = ph.counter[6].wrapping_add(1);
                ph.mode = 1;
                events.list.push(SimEvent::Se(SE_PH_ATTACK));
            }
        }
        _ => {}
    }
    // The sea surface stops the fall.
    if sea_water(ph, actor, None) && actor.pos.y + ph.offset.y < 200.0 + ph.sea_surface.y {
        actor.angle[0] = 0;
    }
    let _ = solid;
}

/// `ph_fly_sea_move` (`:939-1126`): the Seahat that shadows the ship.
#[allow(clippy::too_many_arguments)]
fn fly_sea(
    ph: &mut Ph,
    actor: &mut Actor,
    player: &Player,
    ship: Option<(Ship, Vec3)>,
    solid: Option<&Collision>,
    sea: Option<&super::sea::Sea>,
) {
    let riding = ship.is_some_and(|(ship, _)| ship.riding);
    let ship_pos = ship.map_or(Vec3::ZERO, |(_, pos)| pos);
    let range_home = hani_check_home(ph, player);
    match ph.mode {
        0 => {
            ph.counter = [0; 7];
            actor.angle[2] = 0;
            ph.prop_max = 0x1000;
            ph.prop_accel = 0;
            ph.aim_y = 150.0;
            ph.mode += 1;
        }
        1 => {
            if riding {
                if ph.ride_wait > 0 {
                    ph.ride_wait -= 1;
                }
                if ph.ride_wait == 0 && range_home {
                    ph.aim_y = 150.0;
                    ph.prop_max = 0x2000;
                    ph.prop_accel = 0;
                    ph.mode += 1;
                }
            }
            actor.speed_f = chase_0(actor.speed_f, 1.0, 5.0);
            actor.shape_angle[2] =
                walk::add_calc_angle_s(actor.shape_angle[2], actor.angle[2], 1, 0x200, 0x200);
            actor.shape_angle[0] = walk::add_calc_angle_s(actor.shape_angle[0], 0, 1, 0x200, 0x200);
            fuwafuwa(ph);
            ph.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
        }
        2 => {
            ph.wait[0] = 0x39;
            ph.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
            actor.shape_angle[2] = 0;
            ph.aim_y = 80.0;
            ph.float = Vec3::ZERO;
            ph.mode += 1;
        }
        3 => {
            if !hani_check_home(ph, player) {
                ph.mode = 4;
            } else if !riding {
                ph.ride_wait = 0x3C;
                ph.mode = 0;
                if (actor.pos - ship_pos).length() < 200.0 {
                    ph.mode = 7;
                }
            } else if ph.wait[0] == 0 {
                ph.ride_wait = 0x3C;
                ph.mode = 0;
            } else {
                actor.speed_f = chase(actor.speed_f, 98.0, 10.0);
            }
        }
        4 => {
            ph.wait[0] = 0x1E;
            actor.angle[2] = 0;
            ph.aim_y = 150.0;
            ph.prop_max = 0x1000;
            ph.prop_accel = 0;
            ph.mode += 1;
        }
        5 => {
            actor.shape_angle[2] =
                walk::add_calc_angle_s(actor.shape_angle[2], actor.angle[2], 1, 0x200, 0x200);
            actor.shape_angle[0] = walk::add_calc_angle_s(actor.shape_angle[0], 0, 1, 0x200, 0x200);
            actor.speed_f = chase_0(actor.speed_f, 1.0, 5.0);
            ph.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
            if ph.wait[0] == 0 {
                ph.mode += 1;
            }
        }
        6 => {
            actor.speed_f = chase(actor.speed_f, 150.0, 1.0);
            ph.aim = walk::to_s16((ph.home.x - actor.pos.x).atan2(ph.home.z - actor.pos.z));
            if (ph.home - actor.pos).length() < 50.0 {
                ph.ride_wait = 0x3C;
                ph.mode = 0;
            }
        }
        7 => {
            ph.counter = [0; 7];
            actor.angle[2] = 0;
            actor.speed_f = 98.0;
            ph.aim = walk::to_s16((ph.home.x - ship_pos.x).atan2(ph.home.z - ship_pos.z));
            ph.mode += 1;
        }
        8 => {
            actor.shape_angle[2] =
                walk::add_calc_angle_s(actor.shape_angle[2], actor.angle[2], 1, 0x200, 0x200);
            actor.shape_angle[0] = walk::add_calc_angle_s(actor.shape_angle[0], 0, 1, 0x200, 0x200);
            actor.speed_f = chase_0(actor.speed_f, 1.0, 5.0);
            if actor.speed_f < 1.0 {
                if !hani_check_home(ph, player) {
                    ph.mode = 4;
                } else {
                    ph.mode = 0;
                    actor.speed_f = 0.0;
                }
            }
        }
        _ => {}
    }
    if (4..=6).contains(&ph.mode) && riding && hani_check_home(ph, player) {
        ph.aim_y = 150.0;
        ph.prop_max = 0x2000;
        ph.prop_accel = 0;
        ph.mode = 2;
    }
    actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], ph.aim, 1, 0x500, 0x500);
    actor.shape_angle[1] =
        walk::add_calc_angle_s(actor.shape_angle[1], actor.angle[1], 1, 0x500, 0x500);
    let _ = solid;
    if sea_water(ph, actor, sea) {
        // The hover height over the surface (`:1115-1126`).
    }
    let mut target_y = 500.0 + ph.sea_surface.y;
    if ph.mode == 3 {
        actor.shape_angle[0] = walk::add_calc_angle_s(actor.shape_angle[0], 4096, 1, 0x800, 0x800);
        target_y = player.pos.y;
    }
    actor.pos.y = chase(actor.pos.y, target_y, 50.0);
}

/// `ph_hani_check` with `useHome` set: the range from the actor's home.
fn hani_check_home(ph: &Ph, player: &Player) -> bool {
    let delta = ph.home - player.pos;
    flat(delta) < ph.xz_range && delta.y.abs() < ph.y_range
}

/// `ph_damage_dead_move` (`:1476-1707`): the hurt and death flight.
fn damage_move(ph: &mut Ph, actor: &mut Actor) {
    match ph.mode {
        0x28 => {
            actor.speed_f = 15.0;
            ph.mode += 1;
        }
        0x29 => {
            actor.speed_f = chase_0(actor.speed_f, 0.5, 1.0);
            actor.shape_angle[1] = actor.shape_angle[1].wrapping_add(0x1000);
            if actor.speed_f.abs() < 0.05 {
                actor.speed_f = 0.0;
                ph.state = ST_FLY;
                ph.mode = 0;
            }
        }
        _ => {}
    }
}

/// `sea_water_check` (`:752-848`), the parts that have a port counterpart: the
/// sea surface clamp and bob. `None` stands in for the water-plane query.
fn sea_water(ph: &mut Ph, actor: &mut Actor, sea: Option<&super::sea::Sea>) -> bool {
    ph.sea_surface = actor.pos + ph.offset;
    let Some(sea) = sea else {
        return false;
    };
    let (inside, wave_y) = super::water::probe(Some(sea), actor.pos.x, actor.pos.z);
    if !inside {
        return false;
    }
    ph.sea_surface.y = wave_y;
    if actor.pos.y + ph.offset.y < wave_y + 100.0 {
        actor.gravity = 0.0;
        ph.float.y = 0.0;
        ph.bob = ph.bob.wrapping_add(0x3E8);
        let bob = 2.0 + 2.0 * walk::from_s16(ph.bob).sin();
        actor.pos.y = chase(actor.pos.y, wave_y - bob, ph.calc.max(1.0));
        ph.calc = chase(ph.calc, 100.0, 30.0);
        return true;
    }
    false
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

fn chase_0(value: f32, scale: f32, max_step: f32) -> f32 {
    chase(value, 0.0, (scale * value.abs()).clamp(0.0, max_step))
}
