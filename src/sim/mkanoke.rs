//! `daObjKanoke_c` (`tww/src/d/actor/d_a_obj_kanoke.cpp`): the Earth Temple
//! coffin.
//!
//! Ported: the parameter decode (`daObjKanoke_c` ctor `:94-122`), the open
//! conditions of `executeNormal` (`:292-349`) - the switch, the light detect and
//! the player's hit, or the player's own proximity on `mSearch` - the lid shake
//! and open sequences for the side lid (`executeYureYoko` `:349-367`,
//! `executeOpenYoko` `:367-405`, `executeEffectYoko` `:405-420`) and the top lid
//! (`executeYureTate` `:422-450`, `executeOpenTate` `:450-500`), and the switch
//! the open sets.
//!
//! Dropped, each needing a system the port lacks: the body and lid models and
//! their `dBgW`s (the lid's moving background follows an arbitrary pivot matrix,
//! which `MovingBg` cannot express), the smoke emitters, the light/dark effect
//! and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::combat::Combat;
use super::flags::Switches;
use super::player::Player;
use super::taglight::{self, TagLight};

pub const KANOKE_ACTORS: [&str; 1] = ["Mkanoke"];

const SWITCH_NONE: u8 = 0xFF;
const LIGHT_FRAMES: i32 = 20;
/// The body capsule (`_execute` `:268-291`): radius 140 around a 200-long axis.
const BODY_RADIUS: f32 = 140.0;
const YOKO_OPEN_ANGLE: i16 = -5600;
const TATE_OPEN_ANGLE: i16 = 0x4000;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Kanoke {
    /// `mType` (`:2C2` of the header's enum word): 0 side lid, 1 top lid.
    pub kind: u8,
    /// `mSearch` (`:30C`): the player range in hundreds.
    pub search: u8,
    /// `getPrmYure`: shake before opening.
    pub yure: bool,
    /// `mSwitch` / `mSwitch2` (`:31C`): the open bit and a second one.
    pub switch_no: u8,
    pub switch2: u8,
    /// The mode index into `moveProc`.
    pub mode: usize,
    pub timer: i32,
    pub light_timer: i32,
    /// `mShakeAmplitude` and `mAngularSpeed`.
    pub shake: i16,
    pub angular: i16,
    /// `mLidAngle` (`:854-860`) and `mPivot.x`.
    pub lid_angle: [i16; 3],
    pub pivot_x: f32,
    /// `mLidOffset`.
    pub lid_offset: Vec3,
    /// `mHideFlags & 2`: the top lid gone.
    pub hide_lid: bool,
    pub placed: bool,
}

impl Kanoke {
    /// The header's `Prm_e` decode (`d_a_obj_kanoke.h:10-16`).
    pub fn spawn(parameters: u32) -> Self {
        Self {
            kind: (parameters & 1) as u8,
            search: ((parameters >> 1) & 0x1F) as u8,
            yure: (parameters >> 6) & 1 != 0,
            switch_no: ((parameters >> 8) & 0xFF) as u8,
            switch2: ((parameters >> 16) & 0xFF) as u8,
            mode: 0,
            timer: 0,
            light_timer: 0,
            shake: 0,
            angular: 0,
            lid_angle: [0; 3],
            pivot_x: 0.0,
            lid_offset: Vec3::new(0.0, 75.0, 0.0),
            hide_lid: false,
            placed: false,
        }
    }
}

pub fn is_kanoke(name: &str) -> bool {
    KANOKE_ACTORS.contains(&name)
}

pub fn control(
    mut switches: ResMut<Switches>,
    lights: Query<(&Actor, &TagLight), Without<Kanoke>>,
    combat: Res<Combat>,
    mut coffins: Query<(&mut Actor, &mut Kanoke), Without<Player>>,
    players: Query<&Player>,
) {
    let Some(player) = players.iter().next().copied() else {
        return;
    };
    for (mut actor, mut coffin) in &mut coffins {
        let coffin = &mut *coffin;
        let actor = &mut *actor;
        if !coffin.placed {
            coffin.placed = true;
            // `createInit` (`:179-226`): a coffin whose switch is already on
            // starts opened.
            if coffin.switch_no != SWITCH_NONE && switches.test(coffin.switch_no) {
                coffin.mode = 7;
                coffin.lid_angle[2] = YOKO_OPEN_ANGLE;
            }
        }
        let mut open = false;
        match coffin.mode {
            0 => {
                // `executeNormal` (`:292-349`).
                if coffin.switch_no != SWITCH_NONE && switches.test(coffin.switch_no) {
                    open = true;
                } else if taglight::chk_light(
                    lights.iter().map(|(actor, light)| (actor, light)),
                    actor.pos,
                ) || (combat.active
                    && (player.pos - actor.pos).length() < BODY_RADIUS + 60.0)
                {
                    coffin.light_timer += 1;
                    if coffin.light_timer > LIGHT_FRAMES {
                        open = true;
                    }
                } else {
                    coffin.light_timer = 0;
                    if coffin.search != 0
                        && (actor.pos - player.pos).length() < 100.0 * f32::from(coffin.search)
                    {
                        open = true;
                    }
                }
                if open {
                    if coffin.switch_no != SWITCH_NONE {
                        switches.set(coffin.switch_no);
                    }
                    coffin.angular = 0;
                    if coffin.yure {
                        coffin.timer = 0;
                        if coffin.kind == 0 {
                            coffin.mode = 1;
                            coffin.lid_angle[2] = 0;
                            coffin.shake = 0x100;
                        } else {
                            coffin.mode = 4;
                            coffin.lid_angle[1] = 0;
                            coffin.shake = 0x400;
                        }
                    } else if coffin.kind == 0 {
                        coffin.mode = 2;
                        coffin.lid_angle[2] = 0;
                    } else {
                        coffin.mode = 5;
                        coffin.lid_angle[0] = 0;
                    }
                }
            }
            1 => {
                // `executeYureYoko` (`:349-367`).
                coffin.timer = coffin.timer.wrapping_add(0x2000);
                coffin.shake -= 8;
                coffin.lid_angle[2] = (f32::from(coffin.shake)
                    * super::walk::from_s16(coffin.timer as i16).sin())
                    as i16;
                coffin.pivot_x = if coffin.lid_angle[2] < 0 {
                    100.0
                } else {
                    -100.0
                };
                if coffin.shake <= 0 {
                    coffin.mode = 2;
                    coffin.lid_angle[2] = 0;
                    coffin.pivot_x = 0.0;
                }
            }
            2 => {
                // `executeOpenYoko` (`:367-405`).
                coffin.lid_offset.x += 4.0;
                coffin.pivot_x = 100.0 - coffin.lid_offset.x;
                if coffin.lid_offset.x > 100.0 {
                    coffin.lid_angle[2] += coffin.angular;
                    coffin.angular -= 100;
                    if coffin.lid_angle[2] <= YOKO_OPEN_ANGLE {
                        coffin.lid_angle[2] = YOKO_OPEN_ANGLE;
                        coffin.mode = 3;
                        coffin.timer = 60;
                    }
                }
            }
            3 => {
                // `executeEffectYoko` (`:405-420`).
                coffin.timer -= 1;
                if coffin.timer == 0 {
                    coffin.mode = 7;
                }
            }
            4 => {
                // `executeYureTate` (`:422-450`).
                coffin.timer = coffin.timer.wrapping_add(0x2000);
                coffin.shake -= 32;
                coffin.lid_angle[1] = (f32::from(coffin.shake)
                    * super::walk::from_s16(coffin.timer as i16).sin())
                    as i16;
                coffin.pivot_x = if coffin.lid_angle[1] < 0 {
                    100.0
                } else {
                    -100.0
                };
                if coffin.shake <= 0 {
                    coffin.mode = 5;
                    coffin.lid_angle[0] = 0;
                    coffin.lid_angle[1] = 0;
                    coffin.pivot_x = 0.0;
                }
            }
            5 => {
                // `executeOpenTate` (`:450-500`): the lid flips back and vanishes.
                coffin.lid_angle[0] += coffin.angular;
                coffin.angular += 100;
                if coffin.lid_angle[0] >= TATE_OPEN_ANGLE {
                    coffin.lid_angle[0] = TATE_OPEN_ANGLE;
                    coffin.mode = 6;
                    coffin.hide_lid = true;
                    coffin.timer = 60;
                }
            }
            6 => {
                coffin.timer -= 1;
                if coffin.timer == 0 {
                    coffin.mode = 7;
                }
            }
            _ => {}
        }
        let _ = actor;
    }
}
