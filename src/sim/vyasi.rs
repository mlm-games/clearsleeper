//! `daObjVyasi::Act_c` (`tww/src/d/actor/d_a_obj_vyasi.cpp`): the Gale Isle
//! palm that bends in the storm.
//!
//! Ported: the first process from the switch (`set_first_process` `:180-190`),
//! the five state inits and mains (`process_sag_init`..`process_normal_main`
//! `:237-329`, `process_init`/`process_main` `:330-357`), the leaf angle step
//! (`calc_dif_angle` `:434-494`) with its own per-joint angle table, the leaf
//! quaternion over the stage wind (`quaternion_main` `:495-532`), the leaf scale
//! (`leaf_scale_main` `:533-546`) and the per-frame order (`_execute`
//! `:547-557`).
//!
//! Dropped, each needing a system the port lacks: the model with its skeletal
//! animation and the joint callback that would read these arrays; the five
//! capsule and eight sphere joint bodies (`set_collision` `:148-180`), which are
//! repositioned every frame from the model's joint positions `m0400` that the
//! port does not track (the trunk cylinder, radius `79.0` height `250.0` at
//! `:143-146`, is registered through `super::bodies`); the hit sound and debris
//! effect; and `fopAcM_rollPlayerCrash`, the player roll only the collision
//! pass makes.

use bevy_ecs::prelude::*;
use glam::{Quat, Vec3};

use super::actor::Actor;
use super::flags::Switches;
use super::jnt_hit::{scos, ssin};
use super::player::Player;
use super::stream::add_calc_angle_s2;
use super::walk;
use super::weather::Weather;

pub const VYASI_ACTOR: &str = "Vyasi";

/// `joint_kind_table` (`:145`): the root pair and the trunk row, the rest leaves.
const JOINT_KIND: [u8; 14] = [2, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0];
/// `angle_table`'s only non-zero rows (`:456-470`).
const ANGLE_Z: [i16; 14] = [0, 0, 0, 0, 0, 0, 0, 0, 5000, 0, 0, -5000, -7000, -2700];

const NONE: u8 = 0;
const SAG: u8 = 1;
const SAG_WIND: u8 = 2;
const TO_NORMAL: u8 = 3;
const NORMAL: u8 = 4;

const RND_MUL: [i32; 3] = [1103515245, 12345, 214013];
const RND_MOD: [i32; 3] = [2147483647, 2147483399, 2147483269];
const RND_SCALE: [f32; 3] = [2147483647.0, 2147483399.0, 2147483269.0];

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Vyasi {
    pub entered: bool,
    /// `PRM_SW` (`set_first_process` `:181`).
    pub switch_no: u8,
    pub state: u8,
    /// `m0504`: the pull factor, `0` at 1000 units from the fan and `1` at 2800.
    pub pull: f32,
    /// `m19CC`/`m19D0`: the to-normal wobble.
    pub wobble: f32,
    pub wobble_angle: i16,
    /// `m19D4`: the wind strength the normal state eases in.
    pub wind_scale: f32,
    pub normal_counter: i16,
    /// `m03AC`/`m0508`/`m0524`/`m0294`/`m02B0`.
    pub leaf_angle: [[i16; 3]; 14],
    pub wave_phase: [i16; 14],
    pub angle_speed: [i16; 14],
    pub quake_phase: [i16; 14],
    pub quake_amp: [i16; 14],
    /// `mJointQuat`.
    pub joint_quat: [Quat; 14],
    /// `m04A8`..`m04B0`.
    pub leaf_scale: Vec3,
    /// `mEkszsPos`/`mEkszsRotY`.
    pub fan_pos: Vec3,
    pub fan_angle: i16,
    /// The per-actor random stream `cM_rndF`/`cM_rndFX` stand on.
    pub seed: [i32; 3],
}

impl Vyasi {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            entered: false,
            switch_no: (parameters & 0xFF) as u8,
            state: NONE,
            pull: 0.0,
            wobble: 0.0,
            wobble_angle: 0,
            wind_scale: 1.0,
            normal_counter: 0,
            leaf_angle: [[0; 3]; 14],
            wave_phase: [0; 14],
            angle_speed: [0; 14],
            quake_phase: [0; 14],
            quake_amp: [0; 14],
            joint_quat: [Quat::IDENTITY; 14],
            leaf_scale: Vec3::ONE,
            fan_pos: Vec3::ZERO,
            fan_angle: 0,
            seed: [0x1234_5678, 0x0BAD_F00D, 0x1D2E_3F40],
        }
    }

    /// `set_first_process` (`:180-190`): the switch picks the resting state and
    /// the palm turns away from the room.
    fn set_first_process(&mut self, switches: &Switches, actor: &mut Actor) {
        let state = if switches.test(self.switch_no) {
            NORMAL
        } else {
            SAG
        };
        self.state = state;
        self.normal_counter = 0;
        self.wind_scale = 1.0;
        actor.shape_angle[1] = actor.shape_angle[1].wrapping_add(-0x8000);
    }

    fn process_init(&mut self, state: u8) -> bool {
        if !matches!(state, NONE | SAG | SAG_WIND | TO_NORMAL | NORMAL) {
            return false;
        }
        self.state = state;
        true
    }

    /// `process_sagWind_init` (`:281-321`): the pull factor from the fan's
    /// distance and the per-joint sway speed that follows it. The distance is
    /// absolute, so it is taken from the actor position where the actor turns
    /// toward the fan.
    fn sag_wind_start(&mut self, pos: Vec3) {
        let mut distance = self.fan_pos.distance(pos);
        distance = distance.clamp(1000.0, 2800.0);
        self.pull = (distance - 2800.0) / -1800.0;
        let speed = 5000.0 + 7000.0 * self.pull;
        for index in 0..14 {
            if JOINT_KIND[index] == 0 {
                let base = speed + rnd_f(&mut self.seed, 2000.0);
                self.angle_speed[index] = if index % 2 == 0 {
                    base as i16
                } else {
                    -(base as i16)
                };
            } else {
                self.angle_speed[index] = (0.5 * speed) as i16;
            }
        }
    }

    /// `process_main` (`:341-357`).
    fn process_main(&mut self, switches: &Switches, fan: Option<(Vec3, i16)>, pos: Vec3) {
        match self.state {
            SAG => {
                if let Some((fan_pos, fan_angle)) = fan {
                    self.fan_pos = fan_pos;
                    self.fan_angle = fan_angle;
                    self.process_init(SAG_WIND);
                    self.sag_wind_start(pos);
                }
            }
            SAG_WIND => {
                if switches.test(self.switch_no) {
                    self.process_init(TO_NORMAL);
                }
            }
            TO_NORMAL => {
                if self.wobble.abs() <= 0.1 && self.process_init(NORMAL) {
                    self.wobble = 0.0;
                    self.wind_scale = 0.0;
                    self.normal_counter = 2;
                }
                self.wobble *= 0.85;
                self.wobble_angle = self.wobble_angle.wrapping_add(0x3000);
            }
            NORMAL => {
                if self.normal_counter == 0 || self.normal_counter == 1 {
                    self.normal_counter += 1;
                }
                add_calc(&mut self.wind_scale, 1.0, 0.01, 1.0, 0.007);
            }
            _ => {}
        }
    }

    /// `calc_dif_angle` (`:434-494`).
    fn calc_dif_angle(&mut self) {
        for index in 0..14 {
            let mut angle = [0i16; 3];
            let mut rate: i16 = 2;
            match self.state {
                SAG_WIND => match JOINT_KIND[index] {
                    2 => {
                        let sine = self.pull * ssin(self.wave_phase[index]);
                        angle[0] = (20.0 * sine) as i16;
                        angle[1] = (40.0 * sine) as i16;
                        angle[2] = (40.0 * sine) as i16;
                    }
                    1 => {
                        let sine = self.pull * ssin(self.wave_phase[index]);
                        angle[0] = (120.0 * sine) as i16;
                        angle[1] = (180.0 * sine) as i16;
                        angle[2] = (220.0 * sine) as i16;
                        if index == 1 {
                            angle[2] = angle[2].wrapping_add((-3200.0 + 3200.0 * self.pull) as i16);
                        }
                    }
                    _ => {
                        let sine = self.pull * ssin(self.wave_phase[index]);
                        angle[0] = (700.0 * sine) as i16;
                        angle[1] = (1700.0 * sine) as i16;
                        angle[2] = ((1700.0 * sine) as i16).wrapping_add(ANGLE_Z[index]);
                        rate = 1;
                    }
                },
                TO_NORMAL => {
                    if index == 0 || index == 1 || index == 6 {
                        angle[2] = (self.wobble * ssin(self.wobble_angle)) as i16;
                    }
                }
                _ => {}
            }
            add_calc_angle_s2(&mut self.leaf_angle[index][0], angle[0], rate, 0x4000);
            add_calc_angle_s2(&mut self.leaf_angle[index][1], angle[1], rate, 0x4000);
            add_calc_angle_s2(&mut self.leaf_angle[index][2], angle[2], rate, 0x4000);
            if JOINT_KIND[index] == 0 {
                self.wave_phase[index] = self.wave_phase[index]
                    .wrapping_add((1.5 * f32::from(self.angle_speed[index])) as i16);
            } else {
                self.wave_phase[index] =
                    self.wave_phase[index].wrapping_add(self.angle_speed[index]);
            }
        }
    }

    /// `quaternion_main` (`:495-532`): the normal state's wind quaternion per
    /// leaf, the wind turned into the palm's own frame.
    fn quaternion_main(&mut self, weather: &Weather, angle_y: i16) {
        for index in 0..14 {
            let mut target = Quat::IDENTITY;
            if self.state == NORMAL && JOINT_KIND[index] == 0 {
                let wind = y_rotate(weather.wind_vec(), -angle_y);
                let power = weather.wind_pow();
                let axis = Vec3::Y.cross(wind);
                let swing = ssin((1400.0 * power * self.wind_scale) as i16);
                let wind_quat = Quat::from_xyzw(
                    swing * axis.x,
                    swing * axis.y,
                    swing * axis.z,
                    scos((1400.0 * power * self.wind_scale) as i16),
                );
                let amplitude = (360.0 * power * self.wind_scale).min(220.0) as i16;
                let mut amp = self.quake_amp[index];
                add_calc_angle_s2(&mut amp, amplitude, 4, 32);
                self.quake_amp[index] = amp;
                let step =
                    (2048.0 * power * self.wind_scale + rnd_fx(&mut self.seed, 256.0)) as i16;
                self.quake_phase[index] = self.quake_phase[index].wrapping_add(step);
                let wave = ssin(self.quake_amp[index]);
                let wave_quat = Quat::from_xyzw(
                    wave * ssin(self.quake_phase[index]),
                    0.0,
                    wave * ssin(self.quake_phase[index]),
                    scos(self.quake_amp[index]),
                );
                target = wind_quat * wave_quat;
            }
            if self.normal_counter == 1 {
                self.joint_quat[index] = target;
            } else {
                self.joint_quat[index] = self.joint_quat[index].slerp(target, 0.4);
            }
        }
    }

    /// `leaf_scale_main` (`:533-546`).
    fn leaf_scale_main(&mut self) {
        let mut target = Vec3::ONE;
        if self.state == SAG_WIND {
            target.x = 1.0 + 0.35 * self.pull;
            target.y = 1.0 - 0.5 * self.pull;
            target.z = 1.0 - 0.5 * self.pull;
        }
        add_calc2(&mut self.leaf_scale.x, target.x, 0.5, 0.5);
        add_calc2(&mut self.leaf_scale.y, target.y, 0.5, 0.5);
        add_calc2(&mut self.leaf_scale.z, target.z, 0.5, 0.5);
    }
}

fn y_rotate(value: Vec3, angle: i16) -> Vec3 {
    let (s, c) = walk::from_s16(angle).sin_cos();
    Vec3::new(
        value.x * c + value.z * s,
        value.y,
        value.z * c - value.x * s,
    )
}

fn add_calc(value: &mut f32, target: f32, scale: f32, max_step: f32, min_step: f32) {
    let delta = (target - *value) * scale;
    let step = delta.abs().clamp(min_step, max_step);
    if delta.abs() <= step {
        *value = target;
    } else if delta > 0.0 {
        *value += step;
    } else {
        *value -= step;
    }
}

fn add_calc2(value: &mut f32, target: f32, scale: f32, max_step: f32) {
    let delta = (target - *value) * scale;
    if delta.abs() <= max_step {
        *value = target;
    } else {
        *value += delta.clamp(-max_step, max_step);
    }
}

fn rnd(seed: &mut [i32; 3]) -> f32 {
    for lane in 0..3 {
        seed[lane] = (seed[lane] * RND_MUL[lane]) % RND_MOD[lane];
    }
    let sum = seed[0] as f32 / RND_SCALE[0]
        + seed[1] as f32 / RND_SCALE[1]
        + seed[2] as f32 / RND_SCALE[2];
    sum.fract().abs()
}

fn rnd_f(seed: &mut [i32; 3], limit: f32) -> f32 {
    rnd(seed) * limit
}

fn rnd_fx(seed: &mut [i32; 3], limit: f32) -> f32 {
    (rnd(seed) * 2.0 - 1.0) * limit
}

pub fn is_vyasi(name: &str) -> bool {
    name == VYASI_ACTOR
}

pub fn control(
    mut palms: Query<(Entity, &mut Actor, &mut Vyasi), Without<Player>>,
    switches: Res<Switches>,
    weather: Res<Weather>,
    fan: Query<&Actor, (With<super::obj_ekskz::Ekskz>, Without<Vyasi>)>,
) {
    let fan_actor = fan.iter().next();
    for (_entity, mut actor, mut palm) in &mut palms {
        let palm = &mut *palm;
        let actor = &mut *actor;
        if !palm.entered {
            palm.entered = true;
            palm.set_first_process(&switches, actor);
        }
        if palm.state == NONE {
            continue;
        }
        let fan = fan_actor.map(|fan| (fan.pos, fan.shape_angle[1]));
        palm.process_main(&switches, fan, actor.pos);
        palm.quaternion_main(&weather, actor.angle[1]);
        palm.calc_dif_angle();
        palm.leaf_scale_main();
    }
}
