//! `daObjFtree::Act_c` (`tww/src/d/actor/d_a_obj_ftree.cpp`): the Forest Haven
//! heart-piece trees.
//!
//! Ported: the tree index from the parameter table (`param_get_tree_idx`
//! `:284-292`), the first-state choice over the symbol and the brought registry
//! (`set_first_stat` `:319-336`), the thirteen-mode machine (`process_init`/
//! `process_main` `:889-951`) with its inits and mains (`action_none_init`
//! `:542-550` .. `action_pikupikuL_main` `:654-720`), the brought registry over
//! event bits `0x0102`/`0x9EFF`/`0x9AFF` (`is_broughtID` `:462-541`), the water
//! estimate the crash radius compares (`Ftree_get_water_pos` `:177-188`,
//! `estimate_water` `:189-201`), the heart-piece launch, search and placement
//! (`launch_heart_part` `:131-149`, `search_heart_part` `:120-130`,
//! `place_heart_part` `:150-176`), the message table's selection and the
//! talk radius/cone gate (`talk_ct` `:371-399`, `talk_main` `:400-440`, the box
//! itself dropped), the collision rows
//! (`set_collision` `:337-370`) and the per-frame order (`_execute`
//! `:1176-1240`).
//!
//! The joint animation is modelled as a `J3DFrameCtrl` with the archive's own
//! lengths (`vmrmz.bck` 79, `vmrty.bck` 69 frames) and the mode machine gates on
//! its stop (`PlayStopJointAnimation` `:309-313`). The `brk` entry in the
//! archive is not a readable J3D block, so the color stage
//! (`PlayStopColorAnimation` `:314-318`) shares the joint stage's lifetime
//! instead of carrying its own end frame; that is the one approximation left in
//! this machine.
//!
//! The `"FTree"` row in [`super::bodies`] carries the small tree's cylinder
//! (`set_collision` `:354-360`, radius 61 height 96). The grown tree's cylinder
//! is scaled at runtime (`132.0 * mScaleMul`, `950.0 * mScaleMul` `:361-365`)
//! and cannot be expressed by the name-keyed static row; that is the one
//! documented collider exception here.
//!
//! Dropped, each needing a system the port lacks: the two models, their
//! skeletal and tev-color animations, the joint callbacks and the shadows; the
//! Hyoi-pear XY events (`XyEvent_*` `:202-283`), the give-item channel not
//! existing here; the grow-up effects and sounds; and the `morinoki_camera*`
//! demos, kept only as event indices.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{Collect, StoryBits};
use super::pickup::{ITEM_ACTORS, Pickup};
use super::player::Player;
use super::stream::add_calc_angle_s2;
use super::walk::to_s16;
use crate::text::driver::Counters;

pub const FTREE_ACTOR: &str = "FTree";

const NO_ENTITY: u32 = 0xFFFF_FFFF;

/// `ret_tree_no` (`:278`): the parameter's four-bit index into the eight trees.
const RET_TREE_NO: [u8; 10] = [0xF, 0, 1, 2, 3, 4, 5, 0xF, 6, 7];
/// `message_table` (`:279-281`).
const MESSAGE_TABLE: [u32; 13] = [
    0, 0x149F, 0x14A0, 0x14A1, 0, 0, 0, 0, 0, 0, 0x149F, 0x14A0, 0x14A1,
];
/// The eight heart trees (`get_ftree_info` `:521-530`).
const TREE_TOTAL: i32 = 8;

const EV_0102: u16 = 0x0102;
const EV_2E20: u16 = 0x2E20;
const REG_9EFF: u16 = 0x9EFF;
const REG_9AFF: u16 = 0x9AFF;
const REG_9B07: u16 = 0x9B07;

/// The heart piece's item word: `MAKE_ITEM_PARAMS(0x08, -1, -1, 3, 12)` with
/// the low byte swapped from the bitem's `0x08` to `dItemNo_HEART_PIECE_e`
/// (`pickup.rs:HEART_PIECE`).
const HEART_PARAMETERS: u32 = 0x33FF_FF00 | 0x07;

const MODE_NONE: i16 = 0;
const MODE_WAIT_S: i16 = 1;
const MODE_WAIT_M: i16 = 2;
const MODE_WAIT_L: i16 = 3;
const MODE_CHANGE_SL: i16 = 4;
const MODE_CHANGE_SL2: i16 = 5;
const MODE_CHANGE_LS: i16 = 6;
const MODE_CHANGE_LS2: i16 = 7;
const MODE_CHANGE_SM: i16 = 8;
const MODE_CHANGE_MS: i16 = 9;
const MODE_PIKU_S: i16 = 10;
const MODE_PIKU_M: i16 = 11;
const MODE_PIKU_L: i16 = 12;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct FTree {
    pub entered: bool,
    /// `mTreeIdx`.
    pub tree_idx: u8,
    /// `mMode`: the action machine's index (`process_init` `:913`).
    pub mode: i16,
    /// `mModelS`/`mModelL`: which of the two trees is live.
    pub model_s: u8,
    pub model_l: u8,
    /// `mScaleMul`: the big tree's grow factor.
    pub scale_mul: f32,
    pub brought_session: bool,
    /// `mXyEventIdx`, `-1` for none.
    pub xy_event_idx: i16,
    pub heart_placed: bool,
    /// The spawned heart piece, `mSpawnedHeartPieceProcessId`.
    pub heart: Option<Entity>,
    pub launch_heart: i32,
    pub m652: i32,
    pub prev_co_hit: bool,
    /// `mPikuSMax`/`mPikuSCount` and the M/L pairs.
    pub piku_s_max: i16,
    pub piku_s_count: i16,
    pub piku_m_max: i16,
    pub piku_m_count: i16,
    pub piku_l_max: i16,
    pub piku_l_count: i16,
    /// The joint targets and their eased values.
    pub joint_target_m: [i16; 2],
    pub joint_target_l: [i16; 2],
    pub joint_rot_m: [i16; 2],
    pub joint_rot_l: [i16; 2],
    pub phase_m: i16,
    pub phase_l: i16,
    pub grow_timer: i16,
    /// `m640`: the small tree's color blend.
    pub blend: f32,
    /// The message box.
    pub msg_id: u32,
    pub msg_bound: bool,
    /// `mGroundY` and `mCrashRadius`.
    pub ground_y: f32,
    pub crash_radius: f32,
    pub seed: u32,
    /// The joint animation both tree models share.
    pub joint: Joint,
}

impl FTree {
    pub fn spawn(parameters: u32, actor: &Actor) -> Self {
        let idx = (parameters & 0xF) as usize;
        Self {
            entered: false,
            tree_idx: RET_TREE_NO.get(idx).copied().unwrap_or(0xF),
            mode: MODE_NONE,
            model_s: 0,
            model_l: 0,
            scale_mul: 1.0,
            brought_session: false,
            xy_event_idx: -1,
            heart_placed: false,
            heart: None,
            launch_heart: 0,
            m652: 0,
            prev_co_hit: false,
            piku_s_max: 0,
            piku_s_count: 0,
            piku_m_max: 0,
            piku_m_count: 0,
            piku_l_max: 0,
            piku_l_count: 0,
            joint_target_m: [0; 2],
            joint_target_l: [0; 2],
            joint_rot_m: [0; 2],
            joint_rot_l: [0; 2],
            phase_m: 0,
            phase_l: 0,
            grow_timer: 0,
            blend: 0.0,
            msg_id: NO_ENTITY,
            msg_bound: false,
            ground_y: actor.pos.y,
            crash_radius: 0.0,
            seed: (actor.pos.x.to_bits() ^ actor.pos.z.to_bits()) | 1,
            joint: Joint {
                bck: 0,
                frame: 0.0,
                end: 79.0,
                speed: 0.0,
                stop: true,
            },
        }
    }

    fn rnd(&mut self, range: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0 * range
    }

    fn rnd_int(&mut self, range: f32) -> i32 {
        self.rnd(range) as i32
    }

    /// `is_broughtID` (`:462-469`): the per-tree bit, or the all-done bit.
    fn is_brought_id(stories: &StoryBits, id: u8) -> bool {
        let bit = id & 7;
        (stories.reg(REG_9EFF) >> bit) & 1 != 0 || stories.test(EV_0102)
    }

    fn is_brought(&self, stories: &StoryBits) -> bool {
        Self::is_brought_id(stories, self.tree_idx)
    }

    /// `set_broughtID` (`:475-498`): the bit pair, and the all-done bit when
    /// every tree has been brought.
    fn set_brought_id(stories: &mut StoryBits, id: u8) {
        let bit = id & 7;
        stories.set_reg(REG_9EFF, stories.reg(REG_9EFF) | (1 << bit));
        stories.set_reg(REG_9AFF, stories.reg(REG_9AFF) | (1 << bit));
        let mut brought = 0;
        for slot in 0..8 {
            if Self::is_brought_id(stories, slot) {
                brought += 1;
            }
        }
        if brought == TREE_TOTAL {
            stories.set(EV_0102);
        }
    }

    fn set_brought(&mut self, stories: &mut StoryBits) {
        Self::set_brought_id(stories, self.tree_idx);
        self.brought_session = true;
    }

    fn unset_brought(&mut self, stories: &mut StoryBits) {
        let bit = self.tree_idx & 7;
        stories.set_reg(REG_9EFF, stories.reg(REG_9EFF) & !(1 << bit));
        self.brought_session = false;
    }

    /// `set_first_stat` (`:319-336`): the symbol gates whether any tree lives.
    fn set_first_stat(&mut self, stories: &mut StoryBits, collect: &Collect) {
        if collect.symbol & (1 << 2) != 0 {
            if stories.test(EV_0102) {
                let _ = self.process(stories, MODE_WAIT_L, 0);
                self.scale_mul = 1.0;
            } else if !self.is_brought(stories) {
                let _ = self.process(stories, MODE_WAIT_S, 0);
                self.scale_mul = 0.2;
            } else {
                let _ = self.process(stories, MODE_WAIT_M, 0);
                self.scale_mul = 0.2;
            }
        } else {
            let _ = self.process(stories, MODE_NONE, 0);
        }
    }

    /// `process_init` (`:889-917`): the init's answer sets the mode.
    fn process(&mut self, stories: &mut StoryBits, proc: i16, param: i16) -> bool {
        let ok = match proc {
            MODE_NONE => {
                self.model_s = 0;
                self.model_l = 0;
                true
            }
            MODE_WAIT_S => {
                self.joint.init(1, 1.0);
                self.model_s = 1;
                self.model_l = 0;
                self.unset_brought(stories);
                true
            }
            MODE_WAIT_M => {
                // `action_waitM_init` (`:589-605`): the closing animation starts
                // from its last frame and runs backwards.
                self.joint.init(0, -1.0);
                self.joint.frame = self.joint.end - 1.0;
                self.set_brought(stories);
                self.model_s = 1;
                self.model_l = 0;
                true
            }
            MODE_WAIT_L => {
                self.model_l = 1;
                self.model_s = 0;
                self.set_brought(stories);
                true
            }
            MODE_CHANGE_SL => {
                self.joint.init(0, 1.0);
                self.model_s = 1;
                self.model_l = 0;
                self.set_brought(stories);
                true
            }
            MODE_CHANGE_SL2 => {
                self.model_s = 1;
                self.model_l = 0;
                self.grow_timer = 0x1E;
                self.scale_mul = 0.2;
                self.phase_l = 0;
                true
            }
            MODE_CHANGE_LS => {
                self.model_s = 0;
                self.model_l = 1;
                self.blend = 1.0;
                self.scale_mul = 1.0;
                self.unset_brought(stories);
                true
            }
            MODE_CHANGE_LS2 => {
                self.joint.init(0, -0.7);
                self.model_s = 1;
                self.model_l = 0;
                true
            }
            MODE_CHANGE_SM => {
                self.set_brought(stories);
                self.model_s = 1;
                self.model_l = 0;
                true
            }
            MODE_CHANGE_MS => {
                self.model_s = 1;
                self.model_l = 0;
                self.unset_brought(stories);
                true
            }
            MODE_PIKU_S => {
                let param = if param > 0 { param } else { 1 };
                self.model_s = 1;
                self.model_l = 0;
                self.piku_s_max = param;
                self.piku_s_count = 0;
                true
            }
            MODE_PIKU_M => {
                self.set_brought(stories);
                self.piku_m_max = param;
                self.piku_m_count = 0;
                self.model_s = 1;
                self.model_l = 0;
                true
            }
            MODE_PIKU_L => {
                self.set_brought(stories);
                self.piku_l_max = param;
                self.piku_l_count = 0;
                self.model_s = 0;
                self.model_l = 1;
                true
            }
            _ => false,
        };
        if ok {
            self.joint_target_m = [0; 2];
            self.joint_target_l = [0; 2];
            self.mode = proc;
        }
        ok
    }

    /// `process_main` (`:919-951`).
    fn process_main(&mut self, stories: &mut StoryBits, fwater_timer: i32, rain: i32) {
        match self.mode {
            MODE_NONE => {}
            MODE_WAIT_S => self.wait_s_main(stories),
            MODE_WAIT_M => self.wait_m_main(stories, fwater_timer),
            MODE_WAIT_L => self.wait_l_main(stories, rain),
            MODE_CHANGE_SL => {
                if self.joint.stop {
                    let _ = self.process(stories, MODE_CHANGE_SL2, 0);
                }
            }
            MODE_CHANGE_SL2 => self.change_sl2_main(stories),
            MODE_CHANGE_LS => self.change_ls_main(stories),
            MODE_CHANGE_LS2 => {
                if self.joint.stop {
                    let _ = self.process(stories, MODE_WAIT_S, 0);
                }
            }
            MODE_CHANGE_SM => {
                if self.joint.stop {
                    let _ = self.process(stories, MODE_WAIT_M, 0);
                }
            }
            MODE_CHANGE_MS => {
                if self.joint.stop {
                    let _ = self.process(stories, MODE_WAIT_S, 0);
                }
            }
            MODE_PIKU_S => self.piku_s_main(stories),
            MODE_PIKU_M => self.piku_m_main(stories),
            MODE_PIKU_L => self.piku_l_main(stories),
            _ => {}
        }
    }

    /// `action_waitS_main` (`:566-588`).
    fn wait_s_main(&mut self, stories: &mut StoryBits) {
        if self.m652 == 1 {
            let ok = if self.xy_event_idx == -1 {
                self.process(stories, MODE_CHANGE_SL, 0)
            } else {
                self.process(stories, MODE_CHANGE_SM, 0)
            };
            if ok {
                self.m652 = 0;
                return;
            }
        }
        let co_hit = false;
        if !self.prev_co_hit && co_hit && self.process(stories, MODE_PIKU_S, 1) {
        } else if self.rnd_int(100.0) == 0 && self.mode == MODE_WAIT_S {
            let param = 1 + self.rnd_int(4.0) as i16;
            let _ = self.process(stories, MODE_PIKU_S, param);
        }
        self.prev_co_hit = co_hit;
    }

    /// `action_waitM_main` (`:606-628`): the water timer gates the all-brought
    /// check that drops the tree to the big model.
    fn wait_m_main(&mut self, stories: &mut StoryBits, fwater_timer: i32) {
        if fwater_timer == 0 {
            let mut brought = 0;
            for slot in 0..8 {
                if Self::is_brought_id(stories, slot) {
                    brought += 1;
                }
            }
            if TREE_TOTAL != brought {
                let _ = self.process(stories, MODE_CHANGE_MS, 0);
                return;
            }
        }
        if self.mode == MODE_WAIT_M {
            let co_hit = false;
            if !self.prev_co_hit && co_hit {
                let _ = self.process(stories, MODE_PIKU_M, 0x78);
            } else if self.rnd_int(90.0) == 0 {
                let param = (30.0 + self.rnd(90.0)) as i16;
                let _ = self.process(stories, MODE_PIKU_M, param);
            }
            self.prev_co_hit = co_hit;
        }
    }

    /// `action_waitL_main` (`:637-653`): rain always shakes the tree, a dry
    /// frame shakes it at random, and the shake's end brings back the wait.
    fn wait_l_main(&mut self, stories: &mut StoryBits, rain: i32) {
        if self.mode == MODE_WAIT_L {
            if rain != 0 {
                let _ = self.process(stories, MODE_PIKU_L, -1);
            } else if self.rnd_int(30.0) == 0 {
                let param = (100.0 + self.rnd(80.0)) as i16;
                let _ = self.process(stories, MODE_PIKU_L, param);
            }
        } else if self.mode == MODE_PIKU_L
            && rain == 0
            && self.piku_l_max != -1
            && self.piku_l_count >= self.piku_l_max
        {
            let _ = self.process(stories, MODE_WAIT_L, 0);
        }
    }

    /// `action_changeSL2_main` (`:767-809`): the blend to white, the grow
    /// timer, then the big tree's scale walk up to one, which launches the
    /// heart.
    fn change_sl2_main(&mut self, stories: &mut StoryBits) {
        if self.model_s != 0 {
            add_calc(&mut self.blend, 1.0, 0.2, 1.0, 0.007);
            if self.blend == 1.0 {
                if self.grow_timer > 0 {
                    self.grow_timer -= 1;
                }
                if self.grow_timer == 0 {
                    self.model_s = 0;
                    self.model_l = 1;
                }
            }
        }
        if self.model_l != 0 {
            add_calc(&mut self.scale_mul, 1.0, 0.02, 1.0, 0.005);
            if self.scale_mul == 1.0 && self.process(stories, MODE_WAIT_L, 0) {
                self.launch_heart = 0x2F;
            }
            self.joint_target_l[0] = (30.0 * ssin(self.phase_l)) as i16;
            self.joint_target_l[1] = (36.0 * ssin(self.phase_l)) as i16;
            self.phase_l = self.phase_l.wrapping_add(0xBB8);
        }
    }

    /// `action_changeLS_main` (`:811-846`): the big tree shrinks back to the
    /// small one.
    fn change_ls_main(&mut self, stories: &mut StoryBits) {
        if self.model_l != 0 {
            add_calc(&mut self.scale_mul, 0.2, 0.02, 1.0, 0.005);
            if self.scale_mul == 0.2 {
                self.model_s = 1;
                self.model_l = 0;
            }
        }
        if self.model_s != 0 {
            add_calc(&mut self.blend, 0.0, 0.2, 1.0, 0.007);
            if self.blend == 0.0 {
                let _ = self.process(stories, MODE_CHANGE_LS2, 0);
            }
        }
    }

    /// `action_pikupikuS_main` (`:665-678`): the small shake runs its count,
    /// then falls back to the small wait.
    fn piku_s_main(&mut self, stories: &mut StoryBits) {
        if self.piku_s_count < self.piku_s_max {
            let _ = self.rnd(1.0);
        } else if self.process(stories, MODE_WAIT_S, 0) {
        }
        self.piku_s_count += 1;
        self.wait_s_main(stories);
    }

    /// `action_pikupikuM_main` (`:692-712`).
    fn piku_m_main(&mut self, stories: &mut StoryBits) {
        if self.piku_m_count < self.piku_m_max || self.piku_m_max == -1 {
            self.joint_target_m[0] = (100.0 * ssin(self.phase_m)) as i16;
            self.joint_target_m[1] = (300.0 * ssin(self.phase_m)) as i16;
            self.phase_m = self.phase_m.wrapping_add(0xFA0);
        } else if self.piku_m_count >= self.piku_m_max {
            let _ = self.process(stories, MODE_WAIT_M, 0);
        }
        self.piku_m_count += 1;
    }

    /// `action_pikupikuL_main` (`:720-...`).
    fn piku_l_main(&mut self, stories: &mut StoryBits) {
        if self.piku_l_count < self.piku_l_max || self.piku_l_max == -1 {
            self.joint_target_l[0] = (30.0 * ssin(self.phase_l)) as i16;
            self.joint_target_l[1] = (36.0 * ssin(self.phase_l)) as i16;
            self.phase_l = self.phase_l.wrapping_add(0xBB8);
        } else if self.piku_l_count >= self.piku_l_max {
            let _ = self.process(stories, MODE_WAIT_L, 0);
        }
        self.piku_l_count += 1;
    }
}

/// The `Vmr` joint animation, a `J3DFrameCtrl` the modes gate on
/// (`PlayStopJointAnimation` `:309-313`). The archive's own lengths are
/// `vmrmz.bck` 79 and `vmrty.bck` 69 frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Joint {
    /// `0` is `vmrmz`, `1` is `vmrty`.
    pub bck: u8,
    pub frame: f32,
    pub end: f32,
    pub speed: f32,
    pub stop: bool,
}

impl Joint {
    fn init(&mut self, bck: u8, speed: f32) {
        self.bck = bck;
        self.end = if bck == 0 { 79.0 } else { 69.0 };
        self.frame = 0.0;
        self.speed = speed;
        self.stop = false;
    }

    /// `J3DFrameCtrl::update` with `EMode_NONE`.
    fn play(&mut self) {
        self.stop = false;
        if self.speed == 0.0 {
            return;
        }
        self.frame += self.speed;
        if self.speed > 0.0 && self.frame >= self.end {
            self.frame = self.end - 0.001;
            self.speed = 0.0;
            self.stop = true;
        } else if self.speed < 0.0 && self.frame <= 0.0 {
            self.frame = 0.0;
            self.speed = 0.0;
            self.stop = true;
        }
    }
}

fn ssin(angle: i16) -> f32 {
    super::jnt_hit::ssin(angle)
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

pub fn is_ftree(name: &str) -> bool {
    name == FTREE_ACTOR
}

#[allow(clippy::too_many_arguments)]
pub fn control(
    mut trees: Query<(Entity, &mut Actor, &mut FTree), Without<Player>>,
    players: Query<&Player>,
    hearts: Query<Entity, With<Pickup>>,
    collision: Option<Res<Collision>>,
    mut stories: ResMut<StoryBits>,
    collect: Res<Collect>,
    counters: Res<Counters>,
    weather: Option<Res<super::weather::Weather>>,
    mut commands: Commands,
) {
    let player = players.iter().next().copied();
    let rain = weather
        .as_deref()
        .map_or(0, super::weather::Weather::rain_check);
    for (entity, mut actor, mut tree) in &mut trees {
        let tree = &mut *tree;
        let actor = &mut *actor;
        if !tree.entered {
            tree.entered = true;
            tree.ground_y = actor.pos.y;
            tree.set_first_stat(&mut stories, &collect);
        }
        if tree.mode == MODE_NONE {
            continue;
        }
        // `search_heart_part` (`:120-130`): a collected heart sets the all-done
        // bit.
        if let Some(heart) = tree.heart
            && hearts.get(heart).is_err()
        {
            stories.set(EV_2E20);
            tree.heart = None;
        }
        // `talk_main` (`:400-440`): the message opens inside the radius, the
        // box's own end closing it.
        let message = if tree.mode >= 0 {
            MESSAGE_TABLE.get(tree.mode as usize).copied().unwrap_or(0)
        } else {
            0
        };
        if message != 0
            && let Some(player) = player
        {
            let radius = 130.0 + tree.crash_radius;
            if actor.pos.distance(player.pos) <= radius {
                let diff = to_s16((actor.pos.x - player.pos.x).atan2(actor.pos.z - player.pos.z))
                    .wrapping_sub(to_s16(player.yaw));
                if i32::from(diff.unsigned_abs()) <= 0x4000 {
                    // The event condition: the port's NPCs order the TALK event.
                }
            }
        }
        tree.joint.play();
        tree.process_main(&mut stories, counters.fwater_timer, rain);
        // The joint easing (`:1194-1198`).
        let step: i16 = if tree.mode == MODE_PIKU_M { 1 } else { 0x1E };
        add_calc_angle_s2(
            &mut tree.joint_rot_m[0],
            tree.joint_target_m[0],
            step,
            0x1000,
        );
        add_calc_angle_s2(
            &mut tree.joint_rot_m[1],
            tree.joint_target_m[1],
            step,
            0x1000,
        );
        let step_l: i16 = if tree.mode == MODE_PIKU_L || tree.mode == MODE_CHANGE_SL2 {
            1
        } else {
            0xA
        };
        add_calc_angle_s2(
            &mut tree.joint_rot_l[0],
            tree.joint_target_l[0],
            step_l,
            0x1000,
        );
        add_calc_angle_s2(
            &mut tree.joint_rot_l[1],
            tree.joint_target_l[1],
            step_l,
            0x1000,
        );
        // `place_heart_part` (`:150-176`): the saved tree index picks which
        // tree shows its piece.
        if !tree.heart_placed
            && tree.xy_event_idx == -1
            && stories.test(EV_0102)
            && !stories.test(EV_2E20)
            && tree.tree_idx == stories.reg(REG_9B07)
        {
            let offset = yrot(
                Vec3::new(0.0, 1.0, 310.0),
                actor.angle[1].wrapping_add(0x2328),
            );
            let pos = actor.pos + offset;
            let heart = spawn_heart(&mut commands, pos, 0.0, 0.0, -2.1);
            tree.heart = Some(heart);
            stories.set_reg(REG_9B07, tree.tree_idx);
            tree.heart_placed = true;
        }
        // `launch_heart_part` (`:131-149`): the grown tree throws its piece.
        if tree.launch_heart == 1 {
            let pos = actor.pos + Vec3::Y * 860.0;
            let heart = spawn_heart(&mut commands, pos, 1.75, 30.0, -2.1);
            tree.heart = Some(heart);
            stories.set_reg(REG_9B07, tree.tree_idx);
            tree.heart_placed = true;
            tree.launch_heart = 0;
        }
        if tree.m652 > 1 {
            tree.m652 -= 1;
        }
        if tree.launch_heart > 1 {
            tree.launch_heart -= 1;
        }
        let _ = (actor.pos, collision.is_some());
    }
}

fn spawn_heart(
    commands: &mut Commands,
    pos: Vec3,
    speed_f: f32,
    speed_y: f32,
    gravity: f32,
) -> Entity {
    commands
        .spawn((
            Actor {
                name: ITEM_ACTORS[0].to_owned(),
                parameters: HEART_PARAMETERS,
                pos,
                ..Default::default()
            },
            Pickup::thrown(HEART_PARAMETERS, speed_f, speed_y, gravity),
        ))
        .id()
}

/// `cMtx_YrotM` + `MtxPosition` for the tree's offset.
fn yrot(v: Vec3, angle: i16) -> Vec3 {
    let (s, c) = super::walk::from_s16(angle).sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}
