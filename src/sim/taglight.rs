use bevy_ecs::prelude::*;

use super::flags::Switches;
use super::schedule::Schedule;
use super::walk;
use glam::Vec3;

pub const TAG_LIGHT_ACTORS: [&str; 3] = ["LTag0", "LTag1", "LTagR0"];

pub const NO_SWITCH: u8 = 0xFF;

pub const TYPE_SPOT: u8 = 1;
pub const TYPE_SENSOR: u8 = 2;

pub const OFF_LEVEL: f32 = 0.0;
pub const ON_LEVEL: f32 = 1.0;

pub const FADE_SPEED: [f32; 4] = [0.06666667, 0.033333335, 0.016666668, 1.0];

pub const CULL_HALF: f32 = 51.0;
pub const CULL_TOP: f32 = 101.0;

/// The light volume's constants (`d_com_static.cpp:359-367`).
const BOX_HALF: f32 = 50.0;
const BOX_TOP: f32 = 100.0;
const CONE_TOP: f32 = 100.0;
const CONE_RADIUS: f32 = 50.0;

/// `dDetect_c::chk_light` (`tww/src/d/d_detect.cpp`): the point lies inside any lit
/// light's volume.
pub fn chk_light<'a>(
    lights: impl IntoIterator<Item = (&'a super::actor::Actor, &'a TagLight)>,
    pos: Vec3,
) -> bool {
    lights
        .into_iter()
        .any(|(actor, light)| light.chk_inside(actor, pos))
}

/// The inverse of `Ry·Rx·Rz` (`ZXYrotM`) scaled into the light's own space.
fn inside_space(delta: Vec3, angle: [i16; 3], scale: Vec3) -> Vec3 {
    let vector = yaw(delta, angle[1].wrapping_neg());
    let vector = pitch(vector, angle[0].wrapping_neg());
    let vector = roll(vector, angle[2].wrapping_neg());
    Vec3::new(
        vector.x / scale.x.max(f32::EPSILON),
        vector.y / scale.y.max(f32::EPSILON),
        vector.z / scale.z.max(f32::EPSILON),
    )
}

fn yaw(vector: Vec3, angle: i16) -> Vec3 {
    let (sin, cos) = walk::from_s16(angle).sin_cos();
    Vec3::new(
        vector.x * cos + vector.z * sin,
        vector.y,
        -vector.x * sin + vector.z * cos,
    )
}

fn pitch(vector: Vec3, angle: i16) -> Vec3 {
    let (sin, cos) = walk::from_s16(angle).sin_cos();
    Vec3::new(
        vector.x,
        vector.y * cos - vector.z * sin,
        vector.y * sin + vector.z * cos,
    )
}

fn roll(vector: Vec3, angle: i16) -> Vec3 {
    let (sin, cos) = walk::from_s16(angle).sin_cos();
    Vec3::new(
        vector.x * cos - vector.y * sin,
        vector.x * sin + vector.y * cos,
        vector.z,
    )
}

const TYPE_SHIFT: u32 = 0;
const TYPE_MASK: u32 = 0x3;
const SWITCH2_SHIFT: u32 = 2;
const FADE_SHIFT: u32 = 14;
const FADE_MASK: u32 = 0x3;
const CONE_SHIFT: u32 = 10;
const CONE_MASK: u32 = 0xF;
const SWITCH_SHIFT: u32 = 16;
const SCHEDULE_SHIFT: u32 = 24;
const FIELD_MASK: u32 = 0xFF;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct TagLight {
    pub kind: u8,
    pub switch_no: u8,
    pub switch2_no: u8,
    pub mask: u8,
    pub fade: u8,
    /// `prm_get_coneRatio` (`d_a_tag_light.h:69`): parameter bits 10-13.
    pub cone_ratio: u8,
    pub lit: bool,
    pub level: f32,
    pub started: bool,
}

impl TagLight {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            kind: ((parameters >> TYPE_SHIFT) & TYPE_MASK) as u8,
            switch_no: ((parameters >> SWITCH_SHIFT) & FIELD_MASK) as u8,
            switch2_no: ((parameters >> SWITCH2_SHIFT) & FIELD_MASK) as u8,
            mask: ((parameters >> SCHEDULE_SHIFT) & FIELD_MASK) as u8,
            fade: ((parameters >> FADE_SHIFT) & FADE_MASK) as u8,
            cone_ratio: ((parameters >> CONE_SHIFT) & CONE_MASK) as u8,
            lit: false,
            level: OFF_LEVEL,
            started: false,
        }
    }

    pub fn sensor(&self) -> bool {
        self.kind == TYPE_SENSOR
    }

    pub fn fade_speed(&self) -> f32 {
        FADE_SPEED[usize::from(self.fade) % FADE_SPEED.len()]
    }

    pub fn blocked(&self, switches: &Switches) -> bool {
        self.switch2_no != NO_SWITCH && switches.test(self.switch2_no)
    }

    pub fn switched(&self, switches: &Switches) -> bool {
        (self.switch_no == NO_SWITCH || switches.test(self.switch_no)) && !self.blocked(switches)
    }

    pub fn scheduled(&self, schedule: &Schedule) -> bool {
        (self.mask & schedule.bit) != 0 || self.mask == 0
    }

    /// `daTagLight::Act_c::chk_inside` (`tww/include/d/actor/d_a_tag_light.h:39-67`):
    /// a point inside the light's box (`kind` 0) or cone (`kind` 1) while it is lit.
    pub fn chk_inside(&self, actor: &super::actor::Actor, pos: Vec3) -> bool {
        if !self.lit {
            return false;
        }
        let scale = match self.kind {
            1 => Vec3::new(actor.scale.x, actor.scale.y * 2.0, actor.scale.z),
            0 => actor.scale * 2.0,
            _ => actor.scale,
        };
        let local = inside_space(pos - actor.pos, actor.angle, scale);
        if self.kind == 0 {
            return local.x >= -BOX_HALF
                && local.x <= BOX_HALF
                && local.y >= 0.0
                && local.y <= BOX_TOP
                && local.z >= -BOX_HALF
                && local.z <= BOX_HALF;
        }
        if self.kind == 1 && local.y >= 0.0 && local.y <= CONE_TOP {
            let radial = (local.x * local.x + local.z * local.z).sqrt();
            let t = local.y * (1.0 / CONE_TOP);
            let ratio = f32::from(self.cone_ratio) * 0.066_666_67;
            return radial <= ((1.0 - t) + t * ratio) * CONE_RADIUS;
        }
        false
    }

    pub fn step(&mut self, switches: &Switches, schedule: &Schedule) {
        self.lit = self.switched(switches) && self.scheduled(schedule);
        if !self.started {
            self.started = true;
            self.level = if self.lit { ON_LEVEL } else { OFF_LEVEL };
        }
        let target = if self.lit { ON_LEVEL } else { OFF_LEVEL };
        let rate = self.fade_speed();
        walk::chase_f(&mut self.level, target, rate);
    }

    pub fn drawn(&self) -> bool {
        self.kind == TYPE_SPOT && self.level > OFF_LEVEL
    }

    pub fn cull(&self) -> (f32, f32) {
        (CULL_HALF, CULL_TOP)
    }
}

pub fn is_tag_light(name: &str) -> bool {
    TAG_LIGHT_ACTORS.contains(&name)
}

pub fn control(switches: Res<Switches>, schedule: Res<Schedule>, mut lights: Query<&mut TagLight>) {
    for mut light in &mut lights {
        if light.sensor() {
            continue;
        }
        light.step(&switches, &schedule);
    }
}
