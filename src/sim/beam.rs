//! `daBeam_c` (`tww/src/d/actor/d_a_beam.cpp`): the searchlight hazard, shared
//! by the statues and the temple light beams.
//!
//! Ported: the parameter decode and process choice
//! (`CreateInit` `:222-325`), the on/off state with its ramp
//! (`beamOn`/`beamOff`/`beamCheck`, `d_a_beam.h:21-77`), the per-frame capsule
//! geometry (`_execute` `:326-428`) including the line probe that finds the
//! beam's end point and its surface normal, the player-relative range test
//! (`checkRange` `:429-451`), and the four search processes (`move_search`
//! `:452-472`, `fix_search` `:473-476`, `timer_change` `:477-490`, `wait_proc`
//! `:491-499`).
//!
//! Dropped, each needing a system the port lacks: the model, its btk animation
//! and shadow; both `dCcD_Cps` bodies and their hit callbacks, so the beam's
//! capsule is exposed as geometry only; the laser particles; the `HFloor`
//! actor the beam lights when it hits a surface (`:398-410`, no `Hot_Floor`
//! process in the port), so only the hit point and normal are kept; the parent
//! child channel (`fopAcM_createChild` `:293-300`), since the port's actor
//! spawn carries no parent id and the statue that creates them is itself
//! parked; and every sound.

use bevy_ecs::prelude::*;
use glam::{Quat, Vec3};

use super::actor::Actor;
use super::collision::Collision;
use super::flags::Switches;
use super::ground;
use super::player::Player;
use super::walk::{add_calc_angle_s, from_s16};

pub const BEAM_ACTOR: &str = "Ylesr00";

const NO_SWITCH: u8 = 0xFF;

const PROC_FIX: u8 = 0;
const PROC_MOVE: u8 = 1;
const PROC_TIMER: u8 = 2;
const PROC_WAIT: u8 = 3;

const DEFAULT_TIMER: i16 = 60;
const TIMER_MIN: i16 = -30;
const CAPSULE_RADIUS: f32 = 25.0;
/// The beam's reach per scaled unit (`:341`, `:356`).
const REACH: f32 = 100.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    pub entered: bool,
    pub on: bool,
    /// `m588`: the lit length in five steps.
    pub m588: f32,
    /// `m5A8`: the off ramp's count.
    pub m5a8: f32,
    /// `m5F6`: the timer process's countdown.
    pub timer: i16,
    /// `m694`: the per-frame length offset the owner sets.
    pub m694: f32,
    pub switch_no: u8,
    /// `m53C`: a hit point was handed in this frame.
    pub hit_set: u8,
    pub hit_pos: Vec3,
    /// `m668`: where the beam ends this frame.
    pub end: Vec3,
    /// `m688`: the end was recomputed.
    pub end_fresh: f32,
    /// `m674`: the surface normal as a rotation.
    pub normal_quat: Quat,
    pub process: u8,
    pub default_process: u8,
    /// The placement angle, `home.angle`.
    pub home_angle: [i16; 3],
}

impl Beam {
    pub fn spawn(parameters: u32, actor: &Actor) -> Self {
        let mut process = PROC_MOVE;
        let mut timer = DEFAULT_TIMER;
        let params1 = (parameters & 0xFF).min(2) as u8;
        // `s8 params2 = (fopAcM_GetParam(this) >> 8) & 0xFF` (`:283`).
        let params2 = ((parameters >> 8) & 0xFF) as u8 as i8;
        match params1 {
            0 => process = PROC_FIX,
            1 => process = PROC_MOVE,
            2 => {
                process = PROC_TIMER;
                timer = i16::from(params2.clamp(-30, 60));
            }
            _ => process = PROC_MOVE,
        }
        Self {
            entered: false,
            on: false,
            m588: 0.0,
            m5a8: 0.0,
            timer,
            m694: 0.0,
            switch_no: ((parameters >> 0x10) & 0xFF) as u8,
            hit_set: 0,
            hit_pos: Vec3::ZERO,
            end: Vec3::ZERO,
            end_fresh: 0.0,
            normal_quat: Quat::IDENTITY,
            process,
            default_process: process,
            home_angle: actor.angle,
        }
    }

    /// `setPosAngle` (`d_a_beam.h:94-97`).
    pub fn set_pos_angle(&mut self, actor: &mut Actor, pos: Vec3, angle: [i16; 3]) {
        actor.pos = pos;
        actor.angle = angle;
    }

    pub fn beam_check(&self) -> bool {
        self.on
    }

    /// `beamOn` (`d_a_beam.h:45-65`): answers once the beam is fully lit.
    pub fn beam_on(&mut self) -> bool {
        if !self.on {
            self.m5a8 = 0.0;
            if self.m588 < 5.0 {
                self.m588 += 1.0;
                return false;
            }
            self.m5a8 = 0.0;
            self.m588 = 5.0;
            self.on = true;
        } else {
            self.m5a8 = 0.0;
            self.m588 = 5.0;
        }
        true
    }

    /// `beamOff` (`d_a_beam.h:27-44`): answers once it has faded.
    pub fn beam_off(&mut self) -> bool {
        if self.on {
            if self.m588 < 5.0 {
                self.m588 += 1.0;
            }
            if self.m5a8 < 4.0 {
                self.m5a8 += 1.0;
                return false;
            }
            self.m5a8 = 0.0;
            self.m588 = 0.0;
            self.on = false;
        } else {
            self.m588 = 0.0;
            self.m5a8 = 0.0;
        }
        true
    }

    /// The beam's tip from the actor's angle and the scaled reach (`:341-345`).
    fn tip(&self, actor: &Actor, reach: f32) -> Vec3 {
        let pitch = from_s16(actor.angle[0]);
        let yaw = from_s16(actor.angle[1]);
        Vec3::new(
            actor.pos.x + reach * pitch.cos() * yaw.sin(),
            actor.pos.y - reach * pitch.sin(),
            actor.pos.z + reach * pitch.cos() * yaw.cos(),
        )
    }

    /// The lit capsule this frame: start, end and radius (`:352-370`).
    pub fn lit_capsule(&self, actor: &Actor) -> Option<(Vec3, Vec3, f32)> {
        if !self.on {
            return None;
        }
        let reach = if self.hit_set == 1 {
            (self.hit_pos - actor.pos).length()
        } else {
            actor.scale.z * REACH
        };
        Some((actor.pos, self.tip(actor, reach), CAPSULE_RADIUS))
    }

    /// The always-registered probe capsule (`:346-350`).
    pub fn probe_capsule(&self, actor: &Actor) -> (Vec3, Vec3, f32) {
        (
            actor.pos,
            self.tip(actor, actor.scale.z * REACH),
            CAPSULE_RADIUS,
        )
    }

    /// `checkRange` (`:429-451`): the player in front of the beam, within the
    /// box, and the two aim angles that follow.
    pub fn check_range(
        &self,
        actor: &Actor,
        player: Vec3,
        player_ground: f32,
    ) -> Option<(i16, i16)> {
        let yaw = actor.angle[1];
        let forward = Vec3::new(from_s16(yaw).sin(), 0.0, from_s16(yaw).cos());
        let right = Vec3::new(from_s16(yaw).cos(), 0.0, -from_s16(yaw).sin());
        let delta = Vec3::new(player.x, player_ground, player.z) - actor.pos;
        let local = Vec3::new(right.dot(delta), -delta.y, forward.dot(delta));
        if local.z < 500.0 && local.z > 0.0 && local.x.abs() < 150.0 && local.y.abs() < 250.0 {
            let x = super::walk::to_s16(local.y.atan2(local.z.max(0.0)));
            let y = super::walk::to_s16(delta.x.atan2(delta.z));
            return Some((x, y));
        }
        None
    }

    /// `move_search` (`:452-472`).
    fn move_search(&mut self, actor: &mut Actor, aim: Option<(i16, i16)>) {
        if let Some((x, y)) = aim {
            let step = add_calc_angle_s(actor.angle[0], x, 2, 0x400, 0);
            actor.angle[0] = step;
            let diff = i32::from(x.wrapping_sub(step));
            add_calc_angle_s2_field(&mut actor.angle[1], y, 4, 0x400);
            if diff.abs() < 0x400 && !self.beam_check() {
                let _ = self.beam_on();
            }
        } else {
            if !self.beam_check() || self.m588 <= 0.4 {
                add_calc_angle_s2_field(&mut actor.angle[1], self.home_angle[1], 4, 0x400);
                add_calc_angle_s2_field(&mut actor.angle[0], self.home_angle[0], 4, 0x400);
            }
            let _ = self.beam_off();
        }
    }

    /// `timer_change` (`:477-490`).
    fn timer_change(&mut self) {
        self.timer -= 1;
        if self.timer > 0 {
            let _ = self.beam_on();
        } else {
            let _ = self.beam_off();
            if self.timer < TIMER_MIN {
                self.timer = DEFAULT_TIMER;
            }
        }
    }

    /// `wait_proc` (`:491-499`).
    fn wait_proc(&mut self, actor: &mut Actor) {
        let _ = self.beam_off();
        if !self.beam_check() {
            actor.angle = self.home_angle;
        }
    }
}

fn add_calc_angle_s2_field(value: &mut i16, target: i16, scale: i16, max_step: i16) {
    super::stream::add_calc_angle_s2(value, target, scale, max_step);
}

pub fn is_beam(name: &str) -> bool {
    name == BEAM_ACTOR
}

pub fn control(
    switches: Res<Switches>,
    collision: Option<Res<Collision>>,
    players: Query<&Player>,
    mut beams: Query<(&mut Actor, &mut Beam), Without<Player>>,
) {
    let player = players.iter().next().copied();
    for (mut actor, mut beam) in &mut beams {
        let actor = &mut *actor;
        let beam = &mut *beam;
        if !beam.entered {
            beam.entered = true;
            // `scale.set(2.5f, 2.5f, 20.0f)` (`:315`).
            actor.scale = Vec3::new(2.5, 2.5, 20.0);
            if beam.switch_no != NO_SWITCH && switches.test(beam.switch_no) {
                beam.process = PROC_WAIT;
                beam.default_process = PROC_WAIT;
            }
        }
        match beam.process {
            PROC_MOVE => {
                let aim = player.and_then(|player| {
                    let ground =
                        ground::surface(collision.as_deref(), player.pos).unwrap_or(player.pos.y);
                    beam.check_range(actor, player.pos, ground)
                });
                beam.move_search(actor, aim);
            }
            PROC_TIMER => beam.timer_change(),
            PROC_WAIT => beam.wait_proc(actor),
            _ => {}
        }
        if beam.switch_no != NO_SWITCH {
            if switches.test(beam.switch_no) {
                beam.process = PROC_WAIT;
            } else {
                beam.process = beam.default_process;
            }
        }
        // The line probe that finds the beam's end (`:371-411`).
        if beam.m588 > 0.0 {
            let probe_end = beam.tip(actor, beam.m588 * 20.0 * actor.scale.z);
            if beam.hit_set == 1 {
                beam.end = beam.hit_pos;
                beam.end_fresh = 1.0;
            } else if let Some(hit) = collision
                .as_deref()
                .and_then(|collision| collision.line_cross_front(actor.pos, probe_end))
            {
                beam.end = hit.point;
                beam.normal_quat =
                    Quat::from_rotation_arc(Vec3::Y, hit.normal.normalize_or(Vec3::Y));
                beam.end_fresh = 1.0;
            } else {
                beam.end = probe_end;
                beam.end_fresh = 1.0;
            }
        }
        beam.hit_set = 0;
    }
}
