//! `daObjJump::Act_c` (`tww/src/d/actor/d_a_obj_jump.cpp`): the iron-boots
//! springboard.
//!
//! Ported: the attribute tables (`M_attr` `:17-108`), the ride flags
//! (`rideCB` `:248-266`) through the port's `RideEvents`, the whole mode machine
//! (`mode_wait` `:276-330` through `mode_u_w` `:404-410`), the spring's
//! vibration (`calc_vib_pos` `:240-247`), the launch at full extension
//! (`mode_l_u` `:380-390`) and the slab as a player platform from its own DZB.
//!
//! Dropped, each needing a system the port lacks: the model and its spring
//! joint callback, the shadow, and the sounds.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::movebox::{ExtraPlatforms, Platform, RideEvents};
use super::player::Player;

pub const HJUMP_ACTORS: [&str; 2] = ["Hjump2", "Hjump1"];

/// The arch `M_attr` fields the machine reads, per type (`:17-108`).
struct Attr {
    spring_length: f32,
    spring_top: f32,
    vib_scale: f32,
    vib_damp: f32,
    vib_push_ride: f32,
    vib_push_clear: f32,
    target_lower: f32,
    target_extend: f32,
    threshold_close: i16,
    threshold_open: i16,
    upper_frames: i16,
    fast_speed: f32,
}

const ATTR: [Attr; 2] = [
    Attr {
        spring_length: 40.0,
        spring_top: 125.0,
        vib_scale: 0.7,
        vib_damp: 0.4,
        vib_push_ride: -0.15,
        vib_push_clear: -0.02,
        target_lower: 0.1,
        target_extend: 1.2,
        threshold_close: 0x0F,
        threshold_open: 5,
        upper_frames: 5,
        fast_speed: 2.0,
    },
    Attr {
        spring_length: 160.0,
        spring_top: 270.0,
        vib_scale: 0.7,
        vib_damp: 0.4,
        vib_push_ride: -0.15,
        vib_push_clear: -0.02,
        target_lower: 0.1,
        target_extend: 1.2,
        threshold_close: 0x0F,
        threshold_open: 5,
        upper_frames: 5,
        fast_speed: 2.0,
    },
];

/// The speed the launch gives, `daPy_HIO_vomit_c0::m.field_0x1C`
/// (`d_a_player_HIO_data.inc:312`), which `onForceVomitJump` leads the player's
/// vomit process to.
const LAUNCH_SPEED: f32 = 64.5;

const MODE_WAIT: u8 = 0;
const MODE_WAIT_LOWER: u8 = 1;
const MODE_LOWER: u8 = 2;
const MODE_LOWER_UPPER: u8 = 3;
const MODE_UPPER: u8 = 4;
const MODE_UPPER_WAIT: u8 = 5;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Hjump {
    /// `mType` (`:2C2`): 0 spring, 1 spring on a box.
    pub kind: u8,
    /// `field_0x33C` / `field_0x338` / `field_0x340`: the spring position, its
    /// target and its velocity.
    pub spring: f32,
    pub target: f32,
    pub vel: f32,
    /// `field_0x352` and `mTimer`.
    pub delay: i16,
    pub timer: i16,
    /// `field_0x34e` / `:34f` / `:350`: the clear flag and the two counters.
    pub lower_flag: bool,
    pub close_count: i16,
    pub open_count: i16,
    /// The ride flags `rideCB` sets.
    pub ridden: bool,
    pub player_ride: bool,
    pub heavy_ride: bool,
    pub fast: bool,
    /// The slab's top and half extents from its own DZB.
    pub top: f32,
    pub half_x: f32,
    pub half_z: f32,
    pub mode: u8,
    pub placed: bool,
}

impl Hjump {
    pub fn spawn(kind: u8, background: Option<&super::collision::Collision>) -> Self {
        let (top, half_x, half_z) = background
            .and_then(super::collision::Collision::model_bounds)
            .map_or((0.0, 60.0, 60.0), |(min, max)| {
                (max.y, (max.x - min.x) * 0.5, (max.z - min.z) * 0.5)
            });
        Self {
            kind,
            spring: 1.0,
            target: 1.0,
            vel: 0.0,
            delay: 0,
            timer: 0,
            lower_flag: false,
            close_count: 0,
            open_count: 0,
            ridden: false,
            player_ride: false,
            heavy_ride: false,
            fast: false,
            top,
            half_x,
            half_z,
            mode: MODE_WAIT,
            placed: false,
        }
    }
}

pub fn is_hjump(name: &str) -> bool {
    HJUMP_ACTORS.contains(&name)
}

pub fn control(
    rides: Res<RideEvents>,
    mut springs: Query<(Entity, &mut Actor, &mut Hjump), Without<Player>>,
    mut players: Query<&mut Player>,
    mut extra: ResMut<ExtraPlatforms>,
) {
    let mut player = players.iter_mut().next();
    for (entity, mut actor, mut spring) in &mut springs {
        let spring = &mut *spring;
        let actor = &mut *actor;
        let attr = &ATTR[usize::from(spring.kind).min(ATTR.len() - 1)];
        if !spring.placed {
            spring.placed = true;
            spring.spring = 1.0;
        }
        // `rideCB` (`:248-266`).
        spring.ridden = false;
        spring.player_ride = false;
        for (source, _rider) in &rides.0 {
            if *source != entity {
                continue;
            }
            spring.ridden = true;
            spring.player_ride = true;
            if actor.speed_f > attr.fast_speed {
                spring.fast = true;
            }
        }
        match spring.mode {
            MODE_WAIT => {
                if spring.delay <= 0 && (spring.ridden || spring.fast) {
                    spring.vel += attr.vib_push_ride;
                    spring.delay = 1;
                } else if spring.delay > 0 {
                    spring.delay -= 1;
                }
                if spring.close_count > attr.threshold_close {
                    spring.mode = MODE_WAIT_LOWER;
                }
            }
            MODE_WAIT_LOWER => {
                spring.target = attr.target_lower;
                if spring.spring <= spring.target {
                    spring.mode = MODE_LOWER;
                    spring.delay = 0;
                }
            }
            MODE_LOWER => {
                if spring.delay <= 0 && spring.lower_flag {
                    spring.vel += attr.vib_push_ride;
                    spring.delay = 1;
                } else if spring.delay > 0 {
                    spring.delay -= 1;
                }
                if spring.open_count > attr.threshold_open {
                    spring.mode = MODE_LOWER_UPPER;
                    spring.target = attr.target_extend;
                }
            }
            MODE_LOWER_UPPER => {
                if spring.spring >= spring.target {
                    spring.spring = spring.target;
                    spring.vel = 0.0;
                    if spring.player_ride
                        && let Some(player) = player.as_mut()
                    {
                        player.speed_y = LAUNCH_SPEED;
                    }
                    spring.mode = MODE_UPPER;
                    spring.timer = attr.upper_frames;
                }
            }
            MODE_UPPER => {
                spring.timer -= 1;
                if spring.timer <= 0 {
                    spring.mode = MODE_UPPER_WAIT;
                    spring.target = 1.0;
                }
            }
            MODE_UPPER_WAIT => {
                if spring.spring <= spring.target {
                    spring.mode = MODE_WAIT;
                }
            }
            _ => {}
        }
        // `calc_vib_pos` (`:240-247`).
        let gap = spring.spring - spring.target;
        spring.vel -= gap * attr.vib_scale;
        spring.vel -= spring.vel * attr.vib_damp;
        spring.spring += spring.vel;
        // `Execute` (`:420-450`): the extra shake while waiting or lowering.
        if (spring.mode == MODE_WAIT || spring.mode == MODE_LOWER) && spring.fast {
            spring.vel += attr.vib_push_clear;
        }
        if spring.spring <= 0.0 {
            spring.spring = 0.0;
        }
        // The slab the player stands on, its top at the actor's own height.
        extra.0.retain(|platform| platform.source != Some(entity));
        extra.0.push(Platform {
            pos: actor.pos + Vec3::Y * spring.top,
            afloat: true,
            sink: 0.0,
            drive_x: 0.0,
            drive_z: 0.0,
            source: Some(entity),
            half_x: spring.half_x,
            half_z: spring.half_z,
        });
        let _ = attr.spring_length;
        let _ = attr.spring_top;
    }
}
