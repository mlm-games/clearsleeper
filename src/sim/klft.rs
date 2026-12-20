//! `klft_class` (`tww/src/d/actor/d_a_klft.cpp`): the Forbidden Woods lift, a
//! wooden platform that slides along a rope.
//!
//! Ported: the parameter decode (`daKlft_Create` `:439-530`), the whole motion
//! (`klft_move` `:133-291`) - wind-driven progress between 20 and 80, the tilt,
//! sway and shake, the sink - and the ride callback's effect on it
//! (`ride_call_back` `:27-70`) through the port's `RideEvents`, with the slab
//! registered as a ground platform for the player.
//!
//! Dropped, each needing a system the port lacks: the models, rope line matrix
//! and pulley animations (`himo_move`, `himo_Draw`), the wind sphere's At body
//! (the wind item's hit is read from the boomerang's position instead), the
//! pulley cylinders' damage, and the tilt's visual application.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::boomerang::Boomerang;
use super::flags::Switches;
use super::movebox::{ExtraPlatforms, Platform, RideEvents};
use super::path::StagePaths;
use super::player::Player;
use super::walk;

pub const KLFT_ACTORS: [&str; 1] = ["Klft"];

const PATH_NONE: u8 = 0xFF;
const SWITCH_NONE: u8 = 0xFF;
const PROGRESS_MIN: f32 = 20.0;
const PROGRESS_MAX: f32 = 80.0;
const WIND_RADIUS: f32 = 250.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Klft {
    /// `mType` (`:513`) and `mSwitch` (`:516`, from the placement's Z angle).
    pub kind: u8,
    pub switch_no: u8,
    /// `mPathNo` (`:512`): where the rope runs.
    pub path_no: u8,
    /// `mCounter` (`:139`).
    pub counter: i16,
    /// `mProgress` (`:3C0`): the platform's place along the rope.
    pub progress: f32,
    /// `mMoveSpeed` / `mMoveSpeedTarget` (`:3C4`, `:3C8`).
    pub move_speed: f32,
    pub move_speed_target: f32,
    /// `mTilt` / `mTiltTarget` (`:2F4`, `:2E8`).
    pub tilt: Vec3,
    pub tilt_target: Vec3,
    /// `mSway` / `mSwayTarget` (`:2D0`, `:2DC`).
    pub sway: Vec3,
    pub sway_target: Vec3,
    /// `mShake` / `mShakeAngle` (`:2C4`, `:300`).
    pub shake: Vec3,
    pub shake_angle: [i16; 3],
    /// `mPlatformAngle` (`:3B0`) and `mWindTimer` (`:3B2`).
    pub platform_angle: i16,
    pub wind_timer: i16,
    /// `mRideTilt` / `mRideAngle` / `mRideTimer` (`:3AC`, `:3AE`, `:9EC`).
    pub ride_tilt: i16,
    pub ride_angle: i16,
    pub ride_timer: i16,
    /// `mSink` / `mSinkTarget` (`:3B8`, `:3BC`).
    pub sink: f32,
    pub sink_target: f32,
    /// `mEnds[2]` and `mPathDelta` (`:37C`, `:394`).
    pub ends: [Vec3; 2],
    pub path_delta: Vec3,
    /// `home.pos`, the platform's place before the shake.
    pub home: Vec3,
    /// The last position, for the ride callback's delta.
    pub prev_pos: Vec3,
    /// Whether the create-time placement has run.
    pub placed: bool,
}

impl Klft {
    /// `daKlft_Create`'s parameter decode (`d_a_klft.cpp:505-530`).
    pub fn spawn(parameters: u32, angle_z: i16) -> Self {
        let mut kind = parameters as u8;
        if kind == 0xFF {
            kind = 0;
        }
        let mut switch_no = angle_z as u8;
        if switch_no == SWITCH_NONE {
            switch_no = 0;
        }
        Self {
            kind,
            switch_no,
            path_no: ((parameters >> 16) & 0xFF) as u8,
            counter: 0,
            progress: PROGRESS_MIN,
            move_speed: 0.0,
            move_speed_target: 0.0,
            tilt: Vec3::ZERO,
            tilt_target: Vec3::ZERO,
            sway: Vec3::ZERO,
            sway_target: Vec3::ZERO,
            shake: Vec3::ZERO,
            shake_angle: [0; 3],
            platform_angle: 0,
            wind_timer: 0,
            ride_tilt: 0,
            ride_angle: 0,
            ride_timer: 0,
            sink: 0.0,
            sink_target: 0.0,
            ends: [Vec3::ZERO; 2],
            path_delta: Vec3::ZERO,
            home: Vec3::ZERO,
            prev_pos: Vec3::ZERO,
            placed: false,
        }
    }
}

pub fn is_klft(name: &str) -> bool {
    KLFT_ACTORS.contains(&name)
}

fn chase(value: f32, target: f32, scale: f32, max_step: f32) -> f32 {
    let step = (scale * (target - value)).clamp(-max_step, max_step);
    value + step
}

pub fn control(
    switches: Res<Switches>,
    paths: Option<Res<StagePaths>>,
    rides: Res<RideEvents>,
    mut lifts: Query<(Entity, &mut Actor, &mut Klft), Without<Player>>,
    boomerangs: Query<&Boomerang>,
    mut extra: ResMut<ExtraPlatforms>,
) {
    for (entity, mut actor, mut lift) in &mut lifts {
        let lift = &mut *lift;
        let actor = &mut *actor;
        if !lift.placed {
            lift.placed = true;
            if let Some(path) = paths
                .as_deref()
                .and_then(|paths| paths.get(usize::from(lift.path_no), i32::from(actor.room)))
            {
                if let (Some(first), Some(second)) = (path.points.first(), path.points.get(1)) {
                    lift.ends = [first.pos, second.pos];
                    lift.path_delta = lift.ends[1] - lift.ends[0];
                }
            }
            lift.home = lift.ends[0] + lift.path_delta * lift.progress * 0.01;
            actor.pos = lift.home;
            if lift.switch_no != 0 {
                lift.progress = if switches.test(lift.switch_no) {
                    PROGRESS_MAX
                } else {
                    PROGRESS_MIN
                };
            }
            lift.prev_pos = actor.pos;
        }
        lift.counter = lift.counter.wrapping_add(1);
        if lift.ride_timer != 0 {
            lift.ride_timer -= 1;
        }
        if lift.wind_timer != 0 {
            lift.wind_timer -= 1;
        }
        // The ride callback (`:27-70`) through the platform dispatch.
        for (source, rider) in &rides.0 {
            if *source != entity {
                continue;
            }
            lift.ride_timer = 10;
            lift.sink_target = -50.0;
            let delta = *rider - actor.pos;
            let distance = (delta.x * delta.x + delta.z * delta.z).sqrt();
            lift.ride_tilt =
                walk::add_calc_angle_s(lift.ride_tilt, (distance * 30.0) as i16, 10, 0x800, 0x800);
            let target = walk::to_s16(delta.x.atan2(delta.z));
            lift.ride_angle = walk::add_calc_angle_s(lift.ride_angle, target, 2, 0x2000, 0x2000);
        }
        let power = if lift.ride_timer != 0 { 1.0 } else { 0.5 };
        // The wind sphere answers a wind item; the boomerang's position stands
        // in for the At body the port has no row for.
        let wind_hit = boomerangs
            .iter()
            .any(|bolt| (bolt.pos - actor.pos).length() < WIND_RADIUS);
        let mut accel = 0.01;
        if wind_hit {
            let delta = actor.angle[1].wrapping_neg();
            let (sin, cos) = walk::from_s16(delta).sin_cos();
            let speed = 0.5 * power;
            lift.move_speed_target = speed * cos;
            lift.tilt_target = Vec3::new(500.0 * power * cos, 0.0, -500.0 * power * sin);
            lift.sway_target = Vec3::new(20.0 * power * sin, 0.0, 20.0 * power * cos);
            lift.wind_timer = 60;
            accel = 0.1;
        }
        if lift.wind_timer == 40 {
            // The swing sound (`:190-192`) is the SE the port starts.
        }
        lift.move_speed = chase(lift.move_speed, lift.move_speed_target, 1.0, accel);
        lift.move_speed_target = chase(lift.move_speed_target, 0.0, 1.0, 0.001);
        lift.progress += lift.move_speed;
        if lift.progress > PROGRESS_MAX {
            lift.progress = PROGRESS_MAX;
            lift.move_speed = 0.0;
        } else if lift.progress < PROGRESS_MIN {
            lift.progress = PROGRESS_MIN;
            lift.move_speed = 0.0;
        }
        lift.platform_angle = lift
            .platform_angle
            .wrapping_add((-2500.0 * lift.move_speed) as i16);
        lift.ride_tilt = walk::add_calc_angle_s(lift.ride_tilt, 0, 10, 0x200, 0x200);
        actor.angle[0] = walk::add_calc_angle_s(actor.angle[0], 0, 10, 0x200, 0x200);
        actor.angle[2] = walk::add_calc_angle_s(actor.angle[2], 0, 10, 0x200, 0x200);
        lift.shake_angle[0] =
            (lift.tilt.x * walk::from_s16(lift.counter.wrapping_mul(1500)).sin()) as i16;
        lift.shake_angle[2] =
            (lift.tilt.z * walk::from_s16(lift.counter.wrapping_mul(1300)).sin()) as i16;
        let tilt_step = if lift.wind_timer != 0 {
            10.0
        } else if lift.tilt_target.x.abs() > 100.0 {
            10.0
        } else {
            2.0
        };
        lift.tilt.x = chase(lift.tilt.x, lift.tilt_target.x, 1.0, tilt_step);
        let tilt_step = if lift.wind_timer != 0 {
            40.0
        } else if lift.tilt_target.z.abs() > 100.0 {
            10.0
        } else {
            2.0
        };
        lift.tilt.z = chase(lift.tilt.z, lift.tilt_target.z, 1.0, tilt_step);
        if lift.wind_timer == 0 {
            lift.tilt_target = Vec3::ZERO;
        }
        let sine = (std::f32::consts::PI * (0.01 * lift.progress)).sin();
        lift.shake.x = sine * lift.sway.x * walk::from_s16(lift.counter.wrapping_mul(750)).sin();
        lift.shake.z = sine * lift.sway.z * walk::from_s16(lift.counter.wrapping_mul(900)).sin();
        lift.shake.y = sine
            * (lift.sway.x + lift.sway.z)
            * walk::from_s16(lift.counter.wrapping_mul(1500)).sin();
        let sway_step = if lift.wind_timer != 0 {
            10.0
        } else if lift.sway_target.x.abs() > 10.0 {
            1.2
        } else {
            0.25
        };
        lift.sway.x = chase(lift.sway.x, lift.sway_target.x, 1.0, sway_step);
        let sway_step = if lift.wind_timer != 0 {
            10.0
        } else if lift.sway_target.z.abs() > 10.0 {
            1.2
        } else {
            0.25
        };
        lift.sway.z = chase(lift.sway.z, lift.sway_target.z, 1.0, sway_step);
        if lift.wind_timer == 0 {
            lift.sway_target = Vec3::ZERO;
        }
        actor.shape_angle = [
            actor.angle[0].wrapping_add(lift.shake_angle[0]),
            actor.angle[1].wrapping_add(lift.shake_angle[1]),
            actor.angle[2].wrapping_add(lift.shake_angle[2]),
        ];
        lift.home = lift.ends[0] + lift.path_delta * lift.progress * 0.01;
        lift.home.y += -100.0 + sine * (-100.0 + lift.sink);
        lift.sink = chase(lift.sink, lift.sink_target, 0.1, 5.0);
        lift.sink_target = 0.0;
        actor.pos = lift.home + lift.shake;
        lift.prev_pos = actor.pos;
        // The platform the player rides.
        extra.0.retain(|platform| platform.source != Some(entity));
        extra.0.push(Platform {
            pos: actor.pos,
            afloat: true,
            sink: 0.0,
            drive_x: 0.0,
            drive_z: 0.0,
            source: Some(entity),
            half_x: 150.0,
            half_z: 150.0,
        });
    }
}
