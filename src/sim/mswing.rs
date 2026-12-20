//! `msw_class` (`tww/src/d/actor/d_a_msw.cpp`): the swaying chain platform.
//!
//! Ported: the sway (`msw_move` `:106-136`), the ride reaction (`ride_call_back`
//! `:15-55`) through the port's `RideEvents`, and the slab as a player platform.
//!
//! Dropped, each needing a system the port lacks: the models, the four chain
//! segments and their line matrix (`chain_Draw` `:57-90`), the chain cylinders,
//! the shadows and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::movebox::{ExtraPlatforms, Platform, RideEvents};
use super::player::Player;
use super::walk;

pub const MSW_ACTORS: [&str; 1] = ["Mswing"];

const RIDE_SCALE: f32 = 20.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Mswing {
    /// `m298` (`:298`): the animation counter.
    pub counter: i16,
    /// `m2A4` (`:2A4`): the platform's offset from home.
    pub offset: Vec3,
    /// `m2B0` (`:2B0`): the sway amplitude.
    pub sway: Vec3,
    /// `m2BC` (`:2BC`): the shake amplitude.
    pub shake_amp: Vec3,
    /// `m2C8` (`:2C8`): the shake angle added to the shape.
    pub shake: [i16; 3],
    /// `home.pos`: the anchor.
    pub home: Vec3,
    /// The rider's last position, for the ride callback's delta.
    pub prev_rider: Vec3,
}

impl Mswing {
    pub fn spawn(actor: &Actor) -> Self {
        Self {
            counter: 0,
            offset: Vec3::ZERO,
            sway: Vec3::ZERO,
            shake_amp: Vec3::ZERO,
            shake: [0; 3],
            home: actor.pos,
            prev_rider: Vec3::ZERO,
        }
    }
}

pub fn is_msw(name: &str) -> bool {
    MSW_ACTORS.contains(&name)
}

fn rotate_y(vector: Vec3, angle: i16) -> Vec3 {
    let (sin, cos) = walk::from_s16(angle).sin_cos();
    Vec3::new(
        vector.x * cos + vector.z * sin,
        vector.y,
        -vector.x * sin + vector.z * cos,
    )
}

pub fn control(
    rides: Res<RideEvents>,
    mut lifts: Query<(Entity, &mut Actor, &mut Mswing), Without<Player>>,
    mut extra: ResMut<ExtraPlatforms>,
) {
    for (entity, mut actor, mut swing) in &mut lifts {
        let swing = &mut *swing;
        let actor = &mut *actor;
        // `ride_call_back` (`:15-55`).
        for (source, rider) in &rides.0 {
            if *source != entity {
                continue;
            }
            let local = rotate_y(*rider - actor.pos, actor.angle[1].wrapping_neg());
            let old = rotate_y(swing.prev_rider - actor.pos, actor.angle[1].wrapping_neg());
            swing.prev_rider = *rider;
            actor.angle[0] = walk::add_calc_angle_s(
                actor.angle[0],
                (local.z * (RIDE_SCALE / actor.scale.z)) as i16,
                10,
                0x800,
                0x800,
            );
            actor.angle[2] = walk::add_calc_angle_s(
                actor.angle[2],
                (-local.x * (RIDE_SCALE / actor.scale.x)) as i16,
                10,
                0x800,
                0x800,
            );
            let push = 50.0 * (local.z - old.z).abs();
            if swing.shake_amp.x < push {
                swing.shake_amp.x = push;
            }
            let push = 50.0 * (local.x - old.x).abs();
            if swing.shake_amp.z < push {
                swing.shake_amp.z = push;
            }
            let sway = 5.0 * (local.x - old.x).abs();
            if sway > 10.0 && swing.sway.x < sway {
                swing.sway.x = sway;
            }
            let sway = 5.0 * (local.z - old.z).abs();
            if sway > 10.0 && swing.sway.z < sway {
                swing.sway.z = sway;
            }
        }
        // `msw_move` (`:106-136`).
        swing.counter = swing.counter.wrapping_add(1);
        actor.angle[0] = walk::add_calc_angle_s(actor.angle[0], 0, 10, 0x200, 0x200);
        actor.angle[2] = walk::add_calc_angle_s(actor.angle[2], 0, 10, 0x200, 0x200);
        swing.shake[0] =
            (swing.shake_amp.x * walk::from_s16(swing.counter.wrapping_mul(1500)).sin()) as i16;
        swing.shake[2] =
            (swing.shake_amp.z * walk::from_s16(swing.counter.wrapping_mul(1300)).sin()) as i16;
        swing.shake_amp.x = chase(swing.shake_amp.x, 0.0, 20.0);
        swing.shake_amp.z = chase(swing.shake_amp.z, 0.0, 20.0);
        swing.offset.x = swing.sway.x * walk::from_s16(swing.counter.wrapping_mul(750)).sin();
        swing.offset.z = swing.sway.z * walk::from_s16(swing.counter.wrapping_mul(900)).sin();
        swing.sway.x = chase(swing.sway.x, 0.0, 0.25);
        swing.sway.z = chase(swing.sway.z, 0.0, 0.25);
        actor.shape_angle = [
            actor.angle[0].wrapping_add(swing.shake[0]),
            actor.angle[1].wrapping_add(swing.shake[1]),
            actor.angle[2].wrapping_add(swing.shake[2]),
        ];
        actor.pos = swing.home + swing.offset;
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

fn chase(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else if value < target {
        value + step
    } else {
        value - step
    }
}
