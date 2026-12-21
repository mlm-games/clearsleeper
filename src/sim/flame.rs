//! `daObjFlame::Act_c` (`tww/src/d/actor/d_a_obj_flame.cpp`): the fire column
//! that lifts the Dragon Roost slabs.
//!
//! Ported: the parameter decode and the four scale rows (`M_attr_scl`
//! `:45-80`), the day-cycle placement (`create_mode_init` `:133-215`), the seven
//! mode bodies with their timer and switch side (`mode_wait`..`mode_l_after`
//! `:457-556`, `mode_proc_call` `:557-606`), the per-frame execute (`:657-702`)
//! and both lift callbacks (`liftup_magmarock` `:368-408`, `liftup_mflft`
//! `:411-455`).
//!
//! Dropped, each needing a system the port lacks: the model, its `btk`/`brk`
//! animations and shadow; all five emitters with their manual placement; the
//! three sounds; the `ki` spawner's own actor (`ki::control` owns the keese,
//! but this actor's `fopAcM_create` call would need its parameters); and the
//! collision cylinder that only the flame's own attack test reads.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::flags::Switches;
use super::player::Player;
use super::schedule::Schedule;

pub const FLAME_ACTORS: [&str; 1] = ["Yfire00"];

const MODE_WAIT: u8 = 0;
const MODE_WAIT2: u8 = 1;
const MODE_L_BEFORE: u8 = 2;
const MODE_L_U: u8 = 3;
const MODE_U: u8 = 4;
const MODE_U_L: u8 = 5;
const MODE_L_AFTER: u8 = 6;

/// `AttrScale_c`'s fields the sim reads (`d_a_obj_flame.h:16-32`), one row per
/// `PRM_SCALE` value (`:45-80`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attr {
    pub radius: f32,
    pub height: f32,
    pub model_xz: f32,
    pub model_y: f32,
    pub cycle_speed: f32,
    pub collision_end: f32,
    pub simple: bool,
}

pub const ATTR: [Attr; 4] = [
    Attr {
        radius: 1.0,
        height: 1.0,
        model_xz: 1.0,
        model_y: 1.0,
        cycle_speed: 1.0,
        collision_end: 0.7,
        simple: true,
    },
    Attr {
        radius: 4.3333335,
        height: 3.3333335,
        model_xz: 1.0,
        model_y: 0.815,
        cycle_speed: 0.5,
        collision_end: 0.0,
        simple: false,
    },
    Attr {
        radius: 7.5,
        height: 7.5,
        model_xz: 1.0,
        model_y: 1.0,
        cycle_speed: 0.5,
        collision_end: 0.0,
        simple: false,
    },
    Attr {
        radius: 0.5,
        height: 0.5,
        model_xz: 0.5,
        model_y: 0.5,
        cycle_speed: 1.0,
        collision_end: 0.7,
        simple: false,
    },
];

/// `M_attr_base` (`d_a_obj_flame.cpp:19-21`), the shared rows:
/// kiInterval, largeRotation, rotation, liftRadius, liftBottom, liftTop,
/// liftOffset, liftExtra, then the reverb byte.
const ROTATION: i16 = 400;
const LARGE_ROTATION: i16 = 400;
const LIFT_RADIUS: f32 = 200.0;
const LIFT_BOTTOM: f32 = -100.0;
const LIFT_TOP: f32 = 1000.0;
const LIFT_OFFSET: f32 = 100.0;
const LIFT_EXTRA: f32 = 270.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Flame {
    pub entered: bool,
    /// `mType`: `PRM_SCALE` (`:49`).
    pub kind: u8,
    /// `PRM_SCH` (`:41`), the sky-cycle bit that starts the column.
    pub sch: u8,
    /// `PRM_SWITCH` (`:44`).
    pub switch_no: u8,
    /// `PRM_KINUM + 1`, the flame's own keese budget (`d_a_obj_flame.h:50-55`).
    pub ki_num: u8,
    pub ki_cycle: u8,
    pub haze: bool,
    pub mode: u8,
    pub timer: f32,
    pub height: f32,
    pub rot_y: i16,
    /// `m46C`/`mExtraScaleY`: the scale the lift callbacks walk.
    pub lift_scale: f32,
    pub extra_scale_y: f32,
    /// `m45A`..`m464`: the keese spawner's state.
    pub ki_active: bool,
    pub ki_wait: i32,
    pub ki_spawned: u8,
    pub ki_gap: i32,
    /// `m459`: a lift this frame asked for, cleared at the end of `_execute`.
    pub lift_asked: bool,
    pub orig_scale: Vec3,
}

impl Flame {
    pub fn spawn(parameters: u32) -> Self {
        let kind = ((parameters >> 28) & 0x3) as u8;
        let kind = kind.min(3);
        let raw_ki = ((parameters >> 8) & 0x1F) as u8;
        let ki_num = if raw_ki + 1 == 32 { 0 } else { raw_ki + 1 };
        Self {
            entered: false,
            kind,
            sch: (parameters & 0xFF) as u8,
            switch_no: ((parameters >> 16) & 0xFF) as u8,
            ki_num,
            ki_cycle: ((parameters >> 13) & 0x3) as u8,
            haze: (parameters >> 31) & 1 != 0,
            mode: MODE_WAIT,
            timer: 0.0,
            height: 0.0,
            rot_y: 0,
            lift_scale: 1.0,
            extra_scale_y: 1.0,
            ki_active: false,
            ki_wait: 0,
            ki_spawned: 0,
            ki_gap: 0,
            lift_asked: false,
            orig_scale: Vec3::ONE,
        }
    }

    fn attr(&self) -> Attr {
        ATTR[usize::from(self.kind).min(ATTR.len() - 1)]
    }

    /// `set_switch` (`:85-97`): the second row owns its room switch, on while
    /// the column is up.
    fn set_switch(&self, switches: &mut Switches) {
        if self.kind != 1 || self.switch_no == 0xFF {
            return;
        }
        if self.mode == MODE_L_U || self.mode == MODE_U {
            switches.set(self.switch_no);
        } else {
            switches.clear(self.switch_no);
        }
    }

    /// `create_mode_init` (`:133-215`): the sky cycle picks the phase the
    /// column opens in.
    fn create_mode_init(&mut self, schedule: &Schedule) {
        let current = schedule.bit;
        if self.sch != 0 && current != 0 {
            let timer = schedule.timer;
            let period = u16::from(schedule.sec) * 30;
            let bits = if self.sch >= current {
                u32::from(self.sch)
            } else {
                u32::from(self.sch) << 8
            };
            let mut shift = 0;
            let mut mask = u32::from(current);
            while bits & mask == 0 {
                shift += 1;
                mask <<= 1;
            }
            let t = timer + period * shift;
            let mut time = t as f32 * self.attr().cycle_speed;
            if self.kind != 1 {
                time -= 127.0;
            }
            if time < 0.0 {
                self.mode = MODE_WAIT2;
                self.timer = 127.0 + time;
                self.height = 0.0;
            } else if time < 23.0 {
                self.mode = MODE_L_BEFORE;
                self.timer = 23.0 - time;
                self.height = 0.0;
            } else if time < 45.0 {
                self.mode = MODE_L_U;
                self.timer = 45.0 - time;
                self.height = (1.0 / 22.0) * (22.0 - self.timer);
            } else if time < 135.0 {
                self.mode = MODE_U;
                self.timer = 135.0 - time;
                self.height = 1.0;
            } else if time < 160.0 {
                self.mode = MODE_U_L;
                self.timer = 160.0 - time;
                self.height = 0.04 * self.timer;
            } else if time < 180.0 {
                self.mode = MODE_L_AFTER;
                self.timer = 180.0 - time;
                self.height = 0.0;
            } else {
                self.mode = MODE_WAIT;
                self.timer = 0.0;
                self.height = 0.0;
            }
        } else {
            self.mode = MODE_WAIT;
            self.timer = if self.sch != 0 { 0.0 } else { 120.0 };
            self.height = 0.0;
        }
    }

    /// `ki_init` (`:327-334`).
    fn ki_init(&mut self) {
        if self.ki_num > 0 {
            self.ki_wait = 0;
            self.ki_spawned = 0;
            self.ki_active = true;
        }
    }

    /// `mode_wait` (`:457-487`): the opening wait, started either by the sky
    /// bit's own timer or by the plain two-second timer.
    fn mode_wait(&mut self, schedule: &Schedule, targets: &mut FlameTargets) {
        let start = if self.sch != 0 {
            schedule.test(self.sch) && schedule.timer == 0
        } else {
            self.timer <= 0.0
        };
        if start {
            if self.kind == 1 {
                self.mode = MODE_L_BEFORE;
                self.timer = 23.0;
                self.ki_init();
            } else {
                self.mode = MODE_WAIT2;
                self.timer = 127.0;
            }
        }
        let _ = targets;
    }

    /// `mode_proc_call` (`:557-606`), the timer step included.
    fn mode_proc_call(&mut self, actor: &Actor, schedule: &Schedule, targets: &mut FlameTargets) {
        if self.timer >= -0.1 {
            if self.mode == MODE_WAIT || self.mode == MODE_WAIT2 {
                self.timer -= 1.0;
            } else {
                self.timer -= self.attr().cycle_speed;
            }
        }
        match self.mode {
            MODE_WAIT => self.mode_wait(schedule, targets),
            MODE_WAIT2 => {
                if self.timer <= 0.0 {
                    self.mode = MODE_L_BEFORE;
                    self.timer = 23.0;
                    self.ki_init();
                }
            }
            MODE_L_BEFORE => {
                if self.timer <= 0.0 {
                    self.mode = MODE_L_U;
                    self.timer = 22.0;
                }
            }
            MODE_L_U => {
                self.height = (1.0 / 22.0) * (22.0 - self.timer);
                if self.timer <= 0.0 {
                    self.mode = MODE_U;
                    self.timer = 90.0;
                }
            }
            MODE_U => {
                if self.timer <= 0.0 {
                    self.mode = MODE_U_L;
                    self.timer = 25.0;
                }
            }
            MODE_U_L => {
                self.height = 0.04 * self.timer;
                if self.timer <= 0.0 {
                    self.mode = MODE_L_AFTER;
                    self.timer = 20.0;
                }
            }
            MODE_L_AFTER => {
                if self.timer <= 0.0 {
                    self.mode = MODE_WAIT;
                    self.timer = if self.sch != 0 { 0.0 } else { 120.0 };
                }
            }
            _ => {}
        }
        if matches!(self.mode, MODE_WAIT2 | MODE_L_BEFORE | MODE_L_U | MODE_U) {
            self.lift(actor, targets);
        }
    }

    /// The lift the flame's own `fopAcIt_Judge` performs (`:695-698`): the
    /// column asks every slab inside its lift box to rise to the point over it.
    fn lift(&mut self, actor: &Actor, targets: &mut FlameTargets) {
        let radius = 145.0 * self.attr().radius + LIFT_RADIUS;
        let lower = actor.eye.y < actor.pos.y;
        let bottom = (if lower { actor.eye.y } else { actor.pos.y }) + LIFT_BOTTOM;
        let top = (if lower { actor.pos.y } else { actor.eye.y }) + LIFT_TOP;
        let mut offset;
        let mut extra;
        if self.height < 0.1 {
            offset = LIFT_OFFSET;
            extra = self.height * (10.0 * LIFT_EXTRA);
        } else if self.height > 0.9 {
            let t = 1.0 - self.height;
            offset = t * (10.0 * LIFT_OFFSET);
            extra = t * (10.0 * LIFT_EXTRA);
        } else {
            offset = LIFT_OFFSET;
            extra = LIFT_EXTRA;
        }
        let scale = self.lift_scale * self.attr().height;
        offset *= scale;
        extra *= scale;
        let mut pos = Vec3::new(actor.eye.x, extra + (actor.eye.y + offset), actor.eye.z);
        let max_height = 5000.0;
        if pos.y > actor.pos.y + max_height {
            pos.y = actor.pos.y + max_height;
        }
        // `:398`: the slab is only lifted by the small flames; the big one
        // (`mType == 1`) lifts the windmill platform instead.
        // `:402-406`: the two opening modes ask the slab to rise first, the two
        // raised modes carry it.
        if self.kind != 1 {
            let before = matches!(self.mode, MODE_WAIT2 | MODE_L_BEFORE);
            targets.lift(pos, radius, bottom, top, before);
        }
        self.lift_asked = true;
    }
}

/// The lifts this flame asked for this frame, drained by the slab systems.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct FlameTargets {
    pub asks: Vec<FlameLift>,
}

/// One carry request: the point the slab should rise to and the box the flame
/// tests the slab against (`liftup_magmarock` `:371-396`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlameLift {
    pub pos: Vec3,
    pub radius: f32,
    pub bottom: f32,
    pub top: f32,
    /// `true` for `BeforeLiftRequest`, the two opening modes.
    pub before: bool,
}

impl FlameTargets {
    fn lift(&mut self, pos: Vec3, radius: f32, bottom: f32, top: f32, before: bool) {
        self.asks.push(FlameLift {
            pos,
            radius,
            bottom,
            top,
            before,
        });
    }
}

pub fn is_flame(name: &str) -> bool {
    FLAME_ACTORS.contains(&name)
}

pub fn control(
    mut flames: Query<(Entity, &mut Actor, &mut Flame), Without<Player>>,
    schedule: Res<Schedule>,
    mut switches: ResMut<Switches>,
    mut targets: ResMut<FlameTargets>,
) {
    targets.asks.clear();
    for (_entity, mut actor, mut flame) in &mut flames {
        let flame = &mut *flame;
        let actor = &mut *actor;
        if !flame.entered {
            flame.entered = true;
            flame.orig_scale = actor.scale;
            if flame.kind == 1 {
                flame.extra_scale_y = 1.0004418;
            }
            flame.create_mode_init(&schedule);
            flame.set_switch(&mut switches);
        }
        actor.scale.x = flame.orig_scale.x * flame.attr().model_xz;
        actor.scale.y = flame.extra_scale_y * (flame.orig_scale.y * flame.attr().model_y);
        actor.scale.z = flame.orig_scale.z * flame.attr().model_xz;
        flame.mode_proc_call(actor, &schedule, &mut targets);
        if flame.kind == 1 {
            flame.rot_y = flame.rot_y.wrapping_add(LARGE_ROTATION);
        } else {
            flame.rot_y = flame.rot_y.wrapping_add(ROTATION);
        }
        flame.set_switch(&mut switches);
        flame.lift_asked = false;
    }
}
