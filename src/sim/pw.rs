//! `pw_class` (`tww/src/d/actor/d_a_pw.cpp`): the Poe.
//!
//! Ported: the parameter decode (`daPW_Create` `:2591-2715`), the body damage
//! reaction (`body_atari_check` `:262-528`) through the port's hit model, the
//! light detection that stuns it (`chk_light` through
//! `taglight::chk_light`), the hover (`fuwafuwa_calc` `:781-818`), the alpha
//! pulse (`alpha_anime` `:767-781`), the line probe (`Line_check` `:744-767`),
//! the notice test (`hani_check` `:888-927`), the move machine
//! (`action_dousa` `:969-1399`) and the hurt and death flight
//! (`action_itai` `:1594-1840`).
//!
//! Dropped, each needing a system the port lacks: the models and all
//! animations, the particles, the enemy ice/fire wrappers, the CcD cylinder
//! (`body_co_cyl_src` `:2593-2620`, whose Tg type is rewritten per state
//! `:933`, `:1669` so it has no static row; hits come through `HitPoints`),
//! the `Kantera` lantern child, the big-Poe
//! merge with `BPW`, the attack and demo actions (`action_kougeki`,
//! `action_demo`, `action_torituku`, `action_big_demo`) and the path walk's
//! details beyond the point index.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::combat::HitPoints;
use super::events::SimEvents;
use super::health::Health;
use super::player::Player;
use super::taglight::{self, TagLight};
use super::walk;

pub const PW_ACTORS: &str = "Pw";

/// `mBehaviorType` (`d_a_pw.h:338`).
pub const BEHAVIOR_VISIBLE: u8 = 0;
pub const BEHAVIOR_INVISIBLE: u8 = 1;
pub const BEHAVIOR_LANTERN_ONLY: u8 = 2;

const TYPE_NONE: u8 = 0xFF;
const ACTION_DOUSA: i16 = 0;
const HOVER_STEP: f32 = 3.0;
const MOVE_SPEED: f32 = 5.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Pw {
    /// `mBehaviorType` (`:338`): how it starts.
    pub behavior: u8,
    /// `mNoticeRangeParam` and `mNoticeRange` (`:33A`, `:3A8`).
    pub notice_param: u8,
    pub notice: f32,
    /// `mColorIndex` (`:33B`).
    pub color: u8,
    /// `mAction` / `mMode` (`:366-368`).
    pub action: i16,
    pub mode: i16,
    /// `mHitByWhat` (`:33C`): what last hit it.
    pub hit_by: u8,
    /// `m33E`: whether the body is solid to hits.
    pub solid: u8,
    /// `m39A`/`m39C`/`m38E`: the alpha and its pulse.
    pub alpha: i16,
    pub alpha_base: i16,
    pub alpha_phase: i16,
    /// `m38C`: the aimed yaw.
    pub aim: i16,
    /// `m390`: the hover phase.
    pub bob: i16,
    /// `m378[0..6]`: the shared timers.
    pub timers: [i16; 6],
    /// The last `HitPoints` value seen.
    pub seen_hp: i32,
    /// `mHitTimer`-like cooldown.
    pub hit_timer: i16,
    /// The port's stand-in for `cM_rnd`.
    pub seed: u32,
    /// Whether the create-time placement has run.
    pub placed: bool,
}

impl Pw {
    /// `daPW_Create`'s parameter decode (`d_a_pw.cpp:2674-2692`).
    pub fn spawn(parameters: u32) -> Self {
        let mut behavior = parameters as u8;
        if behavior == TYPE_NONE {
            behavior = BEHAVIOR_VISIBLE;
        }
        let notice_param = ((parameters >> 8) & 0xFF) as u8;
        let notice = if notice_param == TYPE_NONE {
            1000.0
        } else {
            10.0 * f32::from(notice_param)
        };
        let mut color = ((parameters >> 16) & 0xFF) as u8;
        if color == 0x7F {
            color = 0;
        }
        Self {
            behavior,
            notice_param,
            notice,
            color,
            action: ACTION_DOUSA,
            mode: 0,
            hit_by: 0,
            // The body starts intangible; the reveal makes it hittable
            // (`action_itai` mode 53 sets `m33E = 1`, `:1668`).
            solid: 0,
            alpha: 100,
            alpha_base: 100,
            alpha_phase: 0,
            aim: 0,
            bob: 0,
            timers: [0; 6],
            seen_hp: 4,
            hit_timer: 0,
            seed: 0x00C0_FFEE,
            placed: false,
        }
    }

    fn rnd_f(&mut self, range: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0 * range
    }

    fn rnd_fx(&mut self, range: f32) -> f32 {
        self.rnd_f(2.0) * range - range
    }
}

pub fn is_pw(name: &str) -> bool {
    name == PW_ACTORS
}

/// `fuwafuwa_calc` (`:781-818`): the hover height over the ground or the player.
fn fuwafuwa(pw: &mut Pw, actor: &mut Actor, player: &Player, solid: Option<&Collision>) {
    let mut height = actor.pos.y;
    pw.bob = pw.bob.wrapping_add(0x2BC);
    if let Some(floor) = solid.and_then(|solid| solid.ground_at(actor.pos.x, actor.pos.z)) {
        height = floor;
    }
    if pw.mode == 0x21 || pw.mode == 0x28 {
        height = player.pos.y;
    }
    let target = 30.0 + height + 30.0 * walk::from_s16(pw.bob).sin();
    actor.pos.y = chase(actor.pos.y, target, HOVER_STEP);
}

/// `alpha_anime` (`:767-781`): the visibility pulse.
fn alpha_anime(pw: &mut Pw) {
    if pw.solid == 0 {
        return;
    }
    pw.alpha_phase = pw.alpha_phase.wrapping_add(0x400);
    pw.alpha_base = walk::add_calc_angle_s(pw.alpha_base, 0x64, 1, 0xA, 0xA);
    pw.alpha = pw.alpha_base + (30.0 * walk::from_s16(pw.alpha_phase).sin()) as i16;
}

/// `Line_check` (`:744-767`): the segment from the body to a destination.
fn line_check(actor: &Actor, dest: Vec3, solid: Option<&Collision>) -> bool {
    let start = actor.pos + Vec3::new(0.0, 80.0, 0.0);
    let end = dest + Vec3::new(0.0, 80.0, 0.0);
    solid.is_some_and(|solid| solid.line_cross(start, end).is_some())
}

/// `hani_check` (`:888-927`): the notice distance from the hover point.
fn hani_check(pw: &Pw, actor: &Actor, player: &Player) -> bool {
    let delta = actor.pos - player.pos;
    let dist = (delta.x * delta.x + delta.z * delta.z).sqrt();
    dist > if pw.mode != 0 { 500.0 } else { 1000.0 }
}

pub fn control(
    solid: Option<Res<Collision>>,
    mut health: ResMut<Health>,
    mut events: ResMut<SimEvents>,
    lights: Query<(&Actor, &TagLight), Without<Pw>>,
    mut poes: Query<(&mut Actor, &mut Pw, &HitPoints), Without<Player>>,
    players: Query<&Player>,
) {
    let Some(player) = players.iter().next().copied() else {
        return;
    };
    let solid = solid.as_deref();
    for (mut actor, mut pw, hit_points) in &mut poes {
        let pw = &mut *pw;
        let actor = &mut *actor;
        if !pw.placed {
            pw.placed = true;
            pw.aim = actor.shape_angle[1];
            actor.angle[1] = pw.aim;
            pw.timers[0] = pw.rnd_f(60.0) as i16 + 60;
        }
        for timer in pw.timers.iter_mut() {
            if *timer != 0 {
                *timer -= 1;
            }
        }
        if pw.hit_timer != 0 {
            pw.hit_timer -= 1;
        }
        // A HitPoints drop is the body's hit (`body_atari_check`).
        if hit_points.0 < pw.seen_hp && pw.hit_timer == 0 {
            pw.hit_timer = 8;
            pw.action = 2;
            pw.mode = 0x36;
        }
        pw.seen_hp = hit_points.0;
        // The lantern light stuns it while it is not already solid
        // (`body_atari_check` `:280-300`): `chk_light` on the body position.
        let lit = taglight::chk_light(
            lights.iter().map(|(actor, light)| (actor, light)),
            actor.pos,
        );
        if lit && pw.solid == 0 && pw.timers[5] == 0 {
            pw.action = 2;
            pw.mode = 0x34;
            pw.hit_by = 9;
        }

        match pw.action {
            0 => dousa(pw, actor, &player, solid, lit),
            2 => itai(pw, actor, &mut events),
            _ => {}
        }
        alpha_anime(pw);
    }
}

/// `action_dousa` (`:969-1399`): reveal, wander, flee.
fn dousa(pw: &mut Pw, actor: &mut Actor, player: &Player, solid: Option<&Collision>, lit: bool) {
    match pw.mode {
        0 => {
            pw.mode += 1;
        }
        1 => {
            if (actor.pos - player.pos).length() < 500.0 {
                pw.aim =
                    walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
                actor.angle[1] = pw.aim;
                actor.shape_angle[1] = pw.aim;
                pw.mode += 1;
            }
        }
        2 => {
            actor.shape_angle[1] = actor.shape_angle[1].wrapping_add(0x1000);
            pw.alpha = (pw.alpha + 7).min(100);
            if pw.alpha >= 100 {
                pw.solid = 1;
                pw.mode = 0x0A;
                pw.timers[0] = pw.rnd_f(60.0) as i16 + 60;
            }
        }
        9 => {
            pw.alpha = 0;
            pw.alpha_base = 0;
            pw.mode += 1;
        }
        10 => {
            // The lantern is created here in the reference; its child actor is
            // not in this sim, so the Poe goes straight to its visible state.
            match pw.behavior {
                BEHAVIOR_INVISIBLE => pw.mode = 0x0B,
                BEHAVIOR_LANTERN_ONLY => pw.mode = 8,
                _ => {
                    pw.mode = 0x0D;
                    pw.timers[5] = 3;
                }
            }
        }
        11 => {
            if pw.timers[5] != 0 {
                pw.timers[5] -= 1;
                return;
            }
            pw.behavior = BEHAVIOR_VISIBLE;
            first_mode_change(pw, actor);
            pw.mode = 0x0D;
        }
        8 => {
            pw.timers[4] = 2;
            pw.timers[5] = 1;
            if (actor.pos - player.pos).length() < 1200.0 {
                pw.mode = 7;
            }
        }
        7 => {
            if (actor.pos - player.pos).length() < pw.notice {
                pw.aim =
                    walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
                actor.angle[1] = pw.aim;
                actor.shape_angle[1] = pw.aim;
                pw.mode = 6;
            }
        }
        6 => {
            pw.alpha = (pw.alpha + 10).min(100);
            if pw.alpha >= 100 {
                pw.behavior = BEHAVIOR_VISIBLE;
                pw.solid = 1;
                pw.timers[5] = 3;
                first_mode_change(pw, actor);
                pw.mode = 0x0D;
            }
        }
        13 => {
            pw.mode += 1;
        }
        14 => {
            actor.speed_f = chase(actor.speed_f, 0.0, 1.0);
            if pw.timers[0] == 0 {
                pw.mode += 1;
            }
        }
        15 => {
            pw.timers[0] = pw.rnd_f(120.0) as i16 + 120;
            pw.aim = pw.aim.wrapping_add(pw.rnd_fx(16384.0) as i16);
            pw.mode = 0x10;
        }
        16 => {
            actor.speed_f = MOVE_SPEED;
            if pw.timers[1] == 0 {
                if line_check(actor, actor.pos + forward(actor, 200.0), solid)
                    || hani_check(pw, actor, player)
                {
                    pw.timers[1] = 10;
                } else if pw.timers[0] == 0 {
                    pw.mode = 0x0F;
                }
            }
        }
        20 => {
            if pw.timers[1] == 0 {
                pw.aim =
                    walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
                pw.timers[1] = 10;
            }
        }
        25 => {
            pw.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
            actor.speed_f = -20.0;
            pw.mode += 1;
        }
        26 => {
            actor.speed_f = chase(actor.speed_f, 0.0, 1.0);
            if actor.speed_f.abs() < 0.2 {
                pw.action = 1;
                pw.mode = 0x25;
            }
        }
        90 => {
            actor.speed_f = 12.0;
            pw.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z))
                .wrapping_add(-0x8000);
            pw.mode += 1;
        }
        91 => {
            if pw.timers[3] == 0 {
                pw.aim = pw.aim.wrapping_add(pw.rnd_fx(16384.0) as i16);
                pw.timers[3] = pw.rnd_f(15.0) as i16 + 15;
            }
            if pw.timers[0] == 0 && !lit {
                pw.mode += 1;
            }
        }
        92 => {
            actor.speed_f = chase(actor.speed_f, 0.0, 1.0);
            pw.alpha = (pw.alpha - 3).max(0);
            if pw.alpha == 0 {
                pw.mode = 0x0D;
            }
        }
        _ => {}
    }
    if pw.mode <= 11 {
        return;
    }
    actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], pw.aim, 1, 0x500, 0x500);
    fuwafuwa(pw, actor, player, solid);
}

fn first_mode_change(pw: &mut Pw, actor: &mut Actor) {
    pw.alpha = 0x64;
    pw.alpha_base = 0x64;
    pw.aim = actor.shape_angle[1];
    actor.angle[1] = pw.aim;
}

fn forward(actor: &Actor, distance: f32) -> Vec3 {
    let (sin, cos) = walk::from_s16(actor.angle[1]).sin_cos();
    Vec3::new(sin * distance, 0.0, cos * distance)
}

/// `action_itai` (`:1594-1840`): the hurt and death flight.
fn itai(pw: &mut Pw, actor: &mut Actor, events: &mut SimEvents) {
    match pw.mode {
        0x32 | 0x34 | 0x36 => {
            pw.action = 2;
            pw.mode = 0x35;
        }
        0x35 => {
            actor.speed_f = chase(actor.speed_f, 0.0, 1.0);
            if actor.speed_f.abs() < 0.2 {
                pw.action = 0;
                pw.mode = 0x5A;
            }
        }
        0x37 | 0x38 => {
            actor.gravity = -3.0;
            pw.mode = 0x35;
        }
        0x3A => {
            actor.speed_f = chase(actor.speed_f, 0.0, 1.0);
            pw.mode = 0x5A;
        }
        0x3B => {
            events.list.push(super::events::SimEvent::Se(SE_PW_DAMAGE));
            pw.mode = 0x3C;
        }
        0x3C => {
            actor.speed_f = chase(actor.speed_f, 0.0, 1.0);
            pw.action = 0;
            pw.mode = 0x5A;
        }
        0x3D => {
            actor.speed_f = -24.0;
            pw.mode += 1;
        }
        0x3E => {
            actor.gravity = -3.0;
            actor.speed_f = chase(actor.speed_f, 0.0, 1.0);
            pw.mode = 0x36;
        }
        0x5A => {
            pw.mode += 1;
        }
        _ => {}
    }
    actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], pw.aim, 1, 0x500, 0x500);
}

const SE_PW_DAMAGE: u32 = 0x4820;

fn chase(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else if value < target {
        value + step
    } else {
        value - step
    }
}
