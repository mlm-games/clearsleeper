//! `daObjTribox::Act_c` (`tww/src/d/actor/d_a_obj_tribox.cpp`): the Hyrule
//! Castle triangle blocks, a rotating-block puzzle.
//!
//! Ported: the state from the type and switch (`set_state` `:79-97`), the
//! controller claim across instances (`controll_set` `:209-237`), the block
//! machine (`mode_block_wait` `:634-669`, `mode_block_walk` `:679-758` with the
//! cosine rotation and the three-corner posts `M_post` `:60-64`,
//! `mode_block_sink` `:790-810`, `mode_block_lower` `:819-843`), the
//! correction machine (`mode_correct_off` `:801-806`, `mode_correct_on`
//! `:816-838`, `mode_correct_demoreq` `:846-861`, `mode_correct_demorun`
//! `:870-897`), the wall and space checks (`chk_wall` `:386-424`,
//! `chk_space` `:425-431`), the push callback (`push_pullCB` `:342-377`) and
//! the per-frame order (`execute_block` `:921-936`, `_execute` `:948-966`).
//!
//! The shared counters (`M_correct_cnt`, `M_correct_flag`, `M_b_cont_cnt`,
//! `M_c_cont_cnt`, `M_sink_start`) are file statics in the reference; the port
//! keeps them in [`TriboxShared`], one resource for the room.
//!
//! Dropped, each needing a system the port lacks: the model and the triforce
//! face with its `brk` animations and shadow; the smoke and flash particles;
//! the vibration; every sound; and the `MtryB_sink` demo's cut data (the event
//! is ordered and its end resumes the machine, as elsewhere).

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::Switches;
use super::player::Player;
use super::pushable::PushPulls;

pub const TRIB_ACTORS: [&str; 2] = ["MtryB", "MtryBCr"];

const EVENT: &str = "MtryB_sink";

// Parameters (`d_a_obj_tribox.h:20-27`).
const PRM_TYPE_SHIFT: u32 = 0x10;
const PRM_SWITCH_SHIFT: u32 = 8;

// States (`:79-97`).
const STATE_BLOCK_BEFORE: u8 = 0;
const STATE_BLOCK_AFTER: u8 = 1;
const STATE_CORRECT_BEFORE: u8 = 2;
const STATE_CORRECT_AFTER: u8 = 3;

// Modes (`:906-919`).
const MODE_BLOCK_WAIT: u8 = 0;
const MODE_BLOCK_WALK: u8 = 1;
const MODE_BLOCK_SINK: u8 = 2;
const MODE_BLOCK_LOWER: u8 = 3;
const MODE_CORRECT_OFF: u8 = 4;
const MODE_CORRECT_ON: u8 = 5;
const MODE_CORRECT_DEMOREQ: u8 = 6;
const MODE_CORRECT_DEMORUN: u8 = 7;
const MODE_CORRECT_END: u8 = 8;

// `L_attr` (`:37-48`).
const SINK_ACC: f32 = -0.8;
const SINK_DEC: f32 = 0.82;
const SINK_MID: f32 = 0.5;
const SINK_T0: i16 = 5;
const SINK_T1: i16 = 12;
const SINK_MID_RATE: f32 = 0.4;
const SINK_T2: i16 = 65;
const SINK_T3: i16 = 74;
const LOWER_TIMER: i16 = 50;

/// The block posts (`:60-64`): `r_in` and `r_out` from `L_r_in`/`L_r_out`
/// (`:53-54`).
fn r_in() -> f32 {
    (125.0 / 3.0) * 3.0_f32.sqrt()
}

fn r_out() -> f32 {
    2.0 * r_in()
}

fn posts() -> [Vec3; 3] {
    [
        Vec3::new(0.0, 0.0, -r_out()),
        Vec3::new(-125.0, 0.0, r_in()),
        Vec3::new(125.0, 0.0, r_in()),
    ]
}

/// The file statics the puzzle shares between its blocks (`:68-75`).
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct TriboxShared {
    pub correct_cnt: i32,
    pub correct_flag: bool,
    pub b_cont_cnt: i32,
    pub c_cont_cnt: i32,
    pub sink_start: bool,
}

impl Default for TriboxShared {
    fn default() -> Self {
        Self {
            correct_cnt: 0,
            correct_flag: false,
            b_cont_cnt: 0,
            c_cont_cnt: 0,
            sink_start: false,
        }
    }
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Tribox {
    pub entered: bool,
    /// `prm_get_type`: `0` is a block, `1` the correction controller.
    pub kind: u8,
    pub switch_no: u8,
    pub state: u8,
    pub mode: u8,
    /// The push label's record, `mPPActive`/`mFace`/`mSide`/`mPushPull` and
    /// their previous values.
    pub pp_active: bool,
    pub face: i8,
    pub side: i8,
    pub push_pull: i8,
    pub pp_active_prev: bool,
    pub face_prev: i8,
    pub side_prev: i8,
    pub push_pull_prev: i8,
    pub push_count: i32,
    pub sign: i8,
    pub dir: i8,
    pub walk_rot: i8,
    pub walk_pos: Vec3,
    pub timer: i16,
    pub sink_vel: f32,
    pub flash_timer: i16,
    pub light_state: u8,
    pub controll: bool,
    pub demo_accept: bool,
    pub event_index: Option<usize>,
    pub home_angle_y: i16,
    pub home_pos: Vec3,
    /// The background slot was claimed.
    pub claimed: bool,
}

impl Tribox {
    pub fn spawn(parameters: u32, actor: &Actor) -> Self {
        let kind = ((parameters >> PRM_TYPE_SHIFT) & 1) as u8;
        let switch_no = ((parameters >> PRM_SWITCH_SHIFT) & 0xFF) as u8;
        Self {
            entered: false,
            kind,
            switch_no,
            state: STATE_BLOCK_BEFORE,
            mode: MODE_BLOCK_WAIT,
            pp_active: false,
            face: 0,
            side: 0,
            push_pull: 0,
            pp_active_prev: false,
            face_prev: 0,
            side_prev: 0,
            push_pull_prev: 0,
            push_count: 0,
            sign: 1,
            dir: 0,
            walk_rot: 0,
            walk_pos: actor.pos,
            timer: 0,
            sink_vel: 0.0,
            flash_timer: 0,
            light_state: 0,
            controll: false,
            demo_accept: false,
            event_index: None,
            home_angle_y: actor.shape_angle[1],
            home_pos: actor.pos,
            claimed: false,
        }
    }

    /// `set_state` (`:79-97`).
    fn set_state(&mut self, switches: &Switches) {
        let on = self.switch_no != 0xFF && switches.test(self.switch_no);
        self.state = if self.kind == 0 {
            if on {
                STATE_BLOCK_AFTER
            } else {
                STATE_BLOCK_BEFORE
            }
        } else if on {
            STATE_CORRECT_AFTER
        } else {
            STATE_CORRECT_BEFORE
        };
    }

    /// `push_pullCB` (`:342-377`): the label picks the push face and side,
    /// and the walk starts once the same label repeats.
    pub fn push_pull(&mut self, angle: i16, label: u32) {
        const PPLABEL_PUSH: u32 = 0x1;
        const PPLABEL_PULL: u32 = 0x2;
        let pp_label = label & (PPLABEL_PUSH | PPLABEL_PULL);
        if pp_label == 0 {
            return;
        }
        if pp_label & PPLABEL_PUSH != 0 {
            self.push_pull = 0;
        } else {
            self.push_pull = 1;
        }
        // `(s16)(angle - 0x8000)`: `0x8000` as an `s16` is `i16::MIN`, so the
        // subtraction wraps by that value.
        let diff = angle.wrapping_sub(i16::MIN).wrapping_sub(self.home_angle_y);
        if (-0x2AAA..0x2AAA).contains(&diff) {
            self.face = 0;
        } else if diff >= 0x2AAA {
            self.face = 1;
        } else {
            self.face = 2;
        }
        let face_offset = [0i16, 0x5555, 0xAAAB_u16 as i16];
        let face_ang = self
            .home_angle_y
            .wrapping_add(face_offset[usize::try_from(self.face).unwrap_or(0).min(2)]);
        let search = angle;
        self.side = if face_ang.wrapping_sub(search) >= 0 {
            0
        } else {
            1
        };
        self.pp_active = true;
    }

    /// `chk_wall` (`:386-424`): the line probes straight out from the post
    /// chosen by the direction and sign.
    fn chk_wall(&self, num: i32, pos: Vec3, collision: Option<&Collision>) -> bool {
        let idx = if self.sign >= 0 {
            (i32::from(self.dir) + 1).rem_euclid(3)
        } else {
            (i32::from(self.dir) + 2).rem_euclid(3)
        } as usize;
        let post = posts()[idx];
        let mut dir = yrot_m(post, self.home_angle_y);
        let start = Vec3::new(pos.x, 5.0 + pos.y, pos.z);
        let mut end = start - dir * 0.99;
        if line_cross(collision, start, end) {
            return true;
        }
        if num == 2 {
            let start2 = start - dir;
            let rot = if self.sign >= 0 { 0x2AAA } else { -0x2AAA };
            dir = yrot_m(post, self.home_angle_y.wrapping_add(rot));
            end = start2 - dir * 0.49;
            if line_cross(collision, start2, end) {
                return true;
            }
            let start3 = start2 + Vec3::Y * 30.0;
            end = start3 - dir * 0.99;
            if line_cross(collision, start3, end) {
                return true;
            }
        }
        false
    }

    /// `chk_space` (`:425-431`).
    fn chk_space(&self, pos: Vec3, collision: Option<&Collision>) -> bool {
        let n = if self.push_pull == 1 { 1 } else { 0 };
        !self.chk_wall(n + 1, pos, collision)
    }
}

/// `line_cross` (`:378-385`) against the room geometry; the actor-pid
/// exclusion has no port counterpart and the block's own background is not in
/// the room set.
fn line_cross(collision: Option<&Collision>, from: Vec3, to: Vec3) -> bool {
    collision
        .and_then(|collision| collision.line_cross_front(from, to))
        .is_some()
}

/// `cMtx_YrotM` + `MtxPosition` / `multVecSR`.
fn yrot_m(v: Vec3, yaw: i16) -> Vec3 {
    let (s, c) = super::walk::from_s16(yaw).sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}

/// The radian Y rotation `MTXRotRad('Y', rad)` + `multVecSR`.
fn yrot_rad(v: Vec3, rad: f32) -> Vec3 {
    let (s, c) = rad.sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}

pub fn is_tribox(name: &str) -> bool {
    TRIB_ACTORS.contains(&name)
}

/// The per-frame entry (`_execute` `:948-966`).
#[allow(clippy::too_many_arguments)]
pub fn control(
    collision: Option<Res<Collision>>,
    switches: Res<Switches>,
    mut shared: ResMut<TriboxShared>,
    mut polys: Option<ResMut<PushPulls>>,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    mut blocks: Query<(Entity, &mut Actor, &mut Tribox), Without<Player>>,
) {
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    // The other blocks each mode's proximity test reads.
    let all: Vec<(Entity, Vec3, u8, Vec3)> = blocks
        .iter()
        .map(|(e, a, b)| (e, a.pos, b.kind, a.pos))
        .collect();
    for (entity, mut actor, mut block) in &mut blocks {
        let block = &mut *block;
        let actor = &mut *actor;
        if !block.entered {
            block.entered = true;
            block.event_index = list.event_index(EVENT);
            block.set_state(&switches);
            // `controll_set` (`:209-237`): the first of each kind drives.
            if block.kind == 1 {
                if shared.c_cont_cnt == 0 {
                    block.controll = true;
                    shared.sink_start = false;
                    shared.correct_flag = false;
                    shared.correct_cnt = 0;
                }
                shared.c_cont_cnt += 1;
            } else {
                block.controll = shared.b_cont_cnt == 0;
                shared.b_cont_cnt += 1;
            }
        }
        // `block_init` (`:150-178`) registers the background; the table is the
        // movebox world's, which some rooms never build.
        if !block.claimed
            && let Some(polys) = polys.as_deref_mut()
        {
            polys.claim(entity, None, true, false);
            block.claimed = true;
        }
        match block.state {
            STATE_BLOCK_BEFORE => {
                // `execute_block` (`:921-936`) with the mode machine.
                let pos = actor.pos;
                let others = all
                    .iter()
                    .filter(|(e, _, kind, _)| *e != entity && *kind == 0)
                    .map(|(_, p, _, _)| *p)
                    .collect::<Vec<_>>();
                block.block_step(
                    actor,
                    collision.as_deref(),
                    &mut shared,
                    &others,
                    pos,
                    demo_accept,
                    &list,
                    &mut active,
                    entity,
                );
                block.pp_active_prev = block.pp_active;
                block.face_prev = block.face;
                block.side_prev = block.side;
                block.push_pull_prev = block.push_pull;
                block.pp_active = false;
            }
            STATE_CORRECT_BEFORE => {
                // `execute_correct` (`:937-940`) with the correction machine.
                let others: Vec<Vec3> = all
                    .iter()
                    .filter(|(e, _, kind, _)| *e != entity && *kind == 0)
                    .map(|(_, p, _, _)| *p)
                    .collect();
                block.correct_step(
                    actor,
                    &mut shared,
                    &others,
                    demo_accept,
                    &list,
                    &mut active,
                    entity,
                );
            }
            _ => {}
        }
    }
}

impl Tribox {
    #[allow(clippy::too_many_arguments)]
    fn block_step(
        &mut self,
        actor: &mut Actor,
        collision: Option<&Collision>,
        shared: &mut TriboxShared,
        others: &[Vec3],
        pos: Vec3,
        _demo_accept: bool,
        _list: &EventList,
        _active: &mut ActiveEvent,
        _entity: Entity,
    ) {
        let _ = others;
        match self.mode {
            MODE_BLOCK_WAIT => {
                if shared.correct_flag {
                    self.push_count = 0;
                    self.mode = MODE_BLOCK_SINK;
                    self.sink_vel = 0.0;
                    self.timer = 0;
                    return;
                }
                if self.pp_active
                    && self.face == self.face_prev
                    && self.side == self.side_prev
                    && self.push_pull == self.push_pull_prev
                {
                    self.push_count += 1;
                } else {
                    self.push_count = 0;
                }
                if self.push_count >= 4 {
                    if (self.side == 0 && self.push_pull == 1)
                        || (self.side == 1 && self.push_pull == 0)
                    {
                        self.sign = 1;
                    } else {
                        self.sign = -1;
                    }
                    if self.side == 0 {
                        self.dir = ((self.face + 2) % 3) as i8;
                    } else {
                        self.dir = ((self.face + 1) % 3) as i8;
                    }
                    if self.chk_space(pos, collision) {
                        self.mode = MODE_BLOCK_WALK;
                        self.timer = 0x14;
                        self.walk_pos = pos;
                    }
                }
            }
            MODE_BLOCK_WALK => {
                self.timer -= 1;
                let done = self.timer <= 0;
                let c = (0.157_079_64 * f32::from(self.timer)).cos();
                let s = f32::from(self.sign) * (0.5 * (1.0 + c));
                let rot0 = (f32::from(self.home_angle_y) * core::f32::consts::PI / 32768.0)
                    + 1.047_197_6 * f32::from(self.walk_rot);
                let rot1 = 1.047_197_6 * s;
                let post = posts()[usize::try_from(self.dir).unwrap_or(0).min(2)];
                let v0 = yrot_rad(post, rot0);
                let v1 = yrot_rad(post, rot0 + rot1);
                actor.pos = self.walk_pos + v0 - v1;
                actor.shape_angle[1] = (0.5 + 10430.378 * (rot0 + rot1)) as i16;
                if done {
                    self.walk_rot = (self.walk_rot + self.sign).rem_euclid(6);
                    self.mode = MODE_BLOCK_WAIT;
                    self.push_count = 0;
                }
            }
            MODE_BLOCK_SINK => {
                if shared.sink_start {
                    let dest_y = -245.0 + self.home_pos.y;
                    self.sink_vel += SINK_ACC;
                    let t = self.timer;
                    if t >= SINK_T0 && t < SINK_T1 {
                        self.sink_vel *= SINK_MID;
                    } else if t >= SINK_T2 && t < SINK_T3 {
                        self.sink_vel *= SINK_MID_RATE;
                    } else {
                        self.sink_vel *= SINK_DEC;
                    }
                    actor.pos.y += self.sink_vel;
                    if actor.pos.y < dest_y {
                        actor.pos.y = dest_y;
                        self.mode = MODE_BLOCK_LOWER;
                        self.timer = LOWER_TIMER;
                        self.flash_timer = 0x5E;
                    } else {
                        self.timer += 1;
                    }
                } else {
                    self.sink_vel = 0.0;
                    self.timer = 0;
                }
            }
            MODE_BLOCK_LOWER => {
                if self.timer > 0 {
                    self.timer -= 1;
                    if self.timer == 0 {
                        self.light_state = 1;
                    }
                }
                if self.timer == 0 {
                    if self.flash_timer > 0 {
                        self.flash_timer -= 1;
                    }
                } else {
                    self.flash_timer = 0x5E;
                }
            }
            _ => {}
        }
    }

    fn correct_step(
        &mut self,
        _actor: &mut Actor,
        shared: &mut TriboxShared,
        others: &[Vec3],
        demo_accept: bool,
        list: &EventList,
        active: &mut ActiveEvent,
        entity: Entity,
    ) {
        // `search_block` (`:556-569`): another block of type 0 within 15
        // units (`225` is the squared distance).
        let near = |pos: Vec3| {
            others
                .iter()
                .any(|other| other.distance_squared(pos) < 225.0)
        };
        match self.mode {
            MODE_CORRECT_OFF => {
                if near(self.home_pos) {
                    shared.correct_cnt += 1;
                    self.mode = MODE_CORRECT_ON;
                }
            }
            MODE_CORRECT_ON => {
                if near(self.home_pos) {
                    if self.controll && shared.correct_cnt >= 3 {
                        shared.correct_flag = true;
                    }
                    if shared.correct_flag {
                        if self.controll {
                            self.mode = MODE_CORRECT_DEMOREQ;
                            self.timer = 0xA;
                        } else {
                            self.mode = MODE_CORRECT_END;
                        }
                    }
                } else {
                    shared.correct_cnt -= 1;
                    self.mode = MODE_CORRECT_OFF;
                }
            }
            MODE_CORRECT_DEMOREQ => {
                if self.timer > 0 {
                    self.timer -= 1;
                }
                if self.timer == 0 {
                    if let Some(index) = self.event_index {
                        if demo_accept {
                            self.mode = MODE_CORRECT_DEMORUN;
                            self.timer = 0x32;
                        } else if active.stage_of(index).is_none() {
                            active.order(list, index, entity);
                        }
                    } else {
                        self.mode = MODE_CORRECT_DEMORUN;
                        self.timer = 0x32;
                    }
                }
            }
            MODE_CORRECT_DEMORUN => {
                if self.timer > 0 {
                    self.timer -= 1;
                    if self.timer == 0 {
                        shared.sink_start = true;
                    }
                } else if let Some(index) = self.event_index {
                    if demo_accept {
                        if active.end_check(index) {
                            active.end(index);
                            self.demo_accept = false;
                        }
                    } else {
                        self.mode = MODE_CORRECT_END;
                    }
                } else {
                    self.mode = MODE_CORRECT_END;
                }
            }
            _ => {}
        }
    }
}
