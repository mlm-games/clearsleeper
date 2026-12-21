//! `daNpc_Kk1_c` (`tww/src/d/actor/d_a_npc_kk1.cpp`): Mila, poor.
//!
//! Ported: the create gate on a required path and the switch/path parameter
//! decode (`createInit` `:149-240`), the message choice (`getMsg_KK1_0`
//! `:649-673`) and chain (`next_msgStatus` `:512-648`) with its select rows and
//! the `mLookAngle` counter, the state table (`setStt` `:1463-1491`), the wait
//! state (`wait_1` `:1738-1797`, its path-facing row dead without the `Roten`
//! create count), the second wait (`wait_2` `:1900-1960`), the talk state with
//! its message-end effects (`talk_1` `:2147-2185`), the path walk
//! (`walk_1` `:1798-1900`) and the action entry (`wait_action1` `:2186-2231`).
//!
//! Dropped, each needing a system the port lacks or being motion no subsystem
//! consumes: the model, head and morph animations and the shadow; the joint
//! look-at; the `Tama` projectile (`createTama` `:1492-1517`) and the partner
//! actor; the `DaBg` event table's cuts; the remaining states (5 `cmmt_1`,
//! 6 `wait_3`, 7 `wait_4`) whose bodies are inert without the model; the HIO
//! rows beyond the turn and arrive values; and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::daynight::DayNight;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{StoryBits, Switches};
use super::intent::DoIntent;
use super::path::StagePaths;
use super::player::Player;
use super::stream::add_calc_angle_s2;
use super::walk::{add_calc_angle_s, to_s16};
use crate::assets::MsgArchives;
use crate::text::driver::TextFlags;
use crate::text::msgbox::Msg2Box;
use crate::text::msgbox1::Msg1Box;
use crate::text::msgget::MsgArchive;
use crate::text::msgproc::{
    FPC_M_ERROR_PROCESS_ID, FPC_NM_MSG, FPC_NM_MSG2, MsgGameInfo, MsgProcs, fop_msgm_message_set,
};
use crate::text::{
    STATUS_BOX_CLOSED, STATUS_MSG_CONTINUES, STATUS_MSG_DESTROYED, STATUS_MSG_DISPLAYED,
    STATUS_MSG_ENDS,
};

pub const KK1_ACTORS: [&str; 1] = ["Kk1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

const ST_WAIT: i8 = 1;
const ST_TALK: i8 = 2;
const ST_WALK: i8 = 3;
const ST_WAIT_2: i8 = 4;

/// The HIO rows this port reads (`:38-48`, header `:241-272`).
const TURN_SCALE: i16 = 4;
const TURN_MAX: i16 = 0x1000;
const ARRIVE_DISTANCE: f32 = 40.0;

const EV_E08: u16 = 0x0E08;
const EV_E10: u16 = 0x0E10;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcKk1 {
    pub entered: bool,
    pub refused: bool,
    /// `mSwNo`: the switch the weather row reads.
    pub switch_no: u8,
    pub path_idx: u8,
    pub path_point: u8,
    pub state: i8,
    pub previous_state: i8,
    pub action_state: i8,
    pub order: i8,
    pub talking: bool,
    pub has_attention: bool,
    pub look_mode: i8,
    pub look_angle: i16,
    /// `m7B6`/`m7B7`: path facing and its result.
    pub path_facing: bool,
    pub path_ready: bool,
    /// `m7A4`: the timer before the path check.
    pub path_timer: i16,
    pub anm_no: i8,
    pub anm_end: bool,
    /// `m7B8`: a message armed the partner event row.
    pub talk_flag: bool,
    /// `m7BA`: the night line shown once.
    pub night_line: bool,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub item_no: u8,
    pub do_held: bool,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
    pub seed: u32,
}

impl NpcKk1 {
    pub fn spawn(parameters: u32, actor: &Actor) -> Self {
        Self {
            entered: false,
            refused: false,
            switch_no: ((parameters >> 8) & 0xFF) as u8,
            path_idx: ((parameters >> 16) & 0xFF) as u8,
            path_point: 0,
            state: ST_WAIT,
            previous_state: ST_WAIT,
            action_state: 0,
            order: 0,
            talking: false,
            has_attention: false,
            look_mode: 0,
            look_angle: 0,
            path_facing: false,
            path_ready: false,
            path_timer: 0,
            anm_no: 0,
            anm_end: false,
            talk_flag: false,
            night_line: false,
            msg_id: NO_MSG_ID,
            curr_msg: 0xFFFF_FFFF,
            msg_bound: false,
            item_no: 0xFF,
            do_held: false,
            initial_angle: actor.angle[1],
            initial_pos: actor.pos,
            eye_pos: actor.pos,
            seed: (actor.pos.x.to_bits() ^ actor.pos.z.to_bits()) | 1,
        }
    }

    fn rnd_range(&mut self, low: i32, high: i32) -> i32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let unit = ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0;
        low + ((high - low) as f32 * unit) as i32
    }

    /// `setStt` (`:1463-1491`).
    fn set_state(&mut self, state: i8) {
        let previous = self.state;
        self.state = state;
        match state {
            ST_WAIT | 4 | 6 | 7 => {
                self.order = 0;
                self.path_timer = 0;
            }
            ST_TALK => {
                self.order = 0;
                self.previous_state = previous;
            }
            ST_WALK => self.order = 0,
            5 => self.order = 0,
            _ => {}
        }
    }

    /// `getMsg_KK1_0` (`:649-673`): night has its own once-only line, day is
    /// the two-bit greeting.
    fn get_msg(&mut self, stories: &StoryBits, day: bool) -> u32 {
        if !day {
            if self.night_line {
                self.night_line = false;
                return 0x1CA1;
            }
            return 0x1C8B;
        }
        if !stories.test(EV_E08) {
            return if stories.test(EV_E10) { 0x1C87 } else { 0x1C88 };
        }
        0x1C85
    }

    /// `next_msgStatus` (`:512-648`), answering true while the chain runs.
    fn next_msg_status(&mut self, select: u8) -> bool {
        match self.curr_msg {
            0x1C85 => self.curr_msg = 0x1C86,
            0x1C86 => self.curr_msg = 0x1CA7,
            0x1CA7 => self.curr_msg = 0x1CA8,
            0x1C88 => self.curr_msg = 0x1C89,
            0x1C89 => self.curr_msg = 0x1C8A,
            0x1C8A => self.curr_msg = 0x1CA9,
            0x1C8B => {
                self.curr_msg = 0x1CAC;
                self.talk_flag = true;
            }
            0x1C8D => self.curr_msg = 0x1C8E,
            0x1C8E => self.curr_msg = 0x1C8F,
            0x1C8F => match select {
                0 => self.curr_msg = 0x1C90,
                1 => {
                    self.curr_msg = 0x1CA5;
                    self.look_angle = self.look_angle.wrapping_add(1);
                }
                _ => return false,
            },
            0x1CA5 => self.curr_msg = 0x1C8F,
            0x1C90 => self.curr_msg = 0x1C91,
            0x1C91 => match select {
                0 => self.curr_msg = 0x1C93,
                1 => {
                    self.curr_msg = 0x1C92;
                    self.look_angle = self.look_angle.wrapping_add(1);
                }
                _ => return false,
            },
            0x1C92 => self.curr_msg = 0x1C91,
            0x1C93 => self.curr_msg = 0x1C94,
            0x1C94 => match select {
                0 => self.curr_msg = 0x1C96,
                1 => {
                    self.curr_msg = 0x1C95;
                    self.look_angle = self.look_angle.wrapping_add(1);
                }
                _ => return false,
            },
            0x1C95 => self.curr_msg = 0x1C96,
            0x1C96 => self.curr_msg = 0x1C97,
            0x1C97 => match select {
                0 => self.curr_msg = 0x1C98,
                1 => {
                    self.curr_msg = if self.look_angle > 1 { 0x1C9A } else { 0x1C9B };
                }
                _ => return false,
            },
            0x1C98 => match select {
                0 => self.curr_msg = 0x1C99,
                _ => return false,
            },
            0x1C99 => match select {
                0 => {
                    self.curr_msg = if self.look_angle > 1 { 0x1C9C } else { 0x1C9D };
                }
                1 => self.curr_msg = 0x1C9A,
                _ => return false,
            },
            0x1C9B => self.curr_msg = 0x1C9D,
            0x1C9D => self.curr_msg = 0x1C9E,
            0x1C9E => self.curr_msg = 0x1CAA,
            0x1CAA => self.curr_msg = 0x1C9F,
            0x1C9F => return false,
            0x1CA1 => self.curr_msg = 0x1CA2,
            0x1CA2 => self.curr_msg = 0x1CA3,
            0x1CA3 => self.curr_msg = 0x1CA4,
            0x1CA4 => self.curr_msg = 0x1CAB,
            _ => return false,
        }
        true
    }
}

pub struct Text<'a> {
    pub procs: &'a mut MsgProcs,
    pub info: &'a mut MsgGameInfo,
    pub clear_count: u8,
    pub one: &'a mut Msg1Box,
    pub two: &'a mut Msg2Box,
    pub archive: Option<&'a dyn MsgArchive>,
}

impl Text<'_> {
    fn proc_name(&self) -> Option<u16> {
        if self.procs.search_by_name(FPC_NM_MSG).is_some() {
            Some(FPC_NM_MSG)
        } else if self.procs.search_by_name(FPC_NM_MSG2).is_some() {
            Some(FPC_NM_MSG2)
        } else {
            None
        }
    }

    pub fn status(&self) -> Option<u8> {
        match self.proc_name() {
            Some(FPC_NM_MSG) => Some(self.one.status),
            Some(FPC_NM_MSG2) => Some(self.two.status),
            _ => None,
        }
    }

    pub fn set_status(&mut self, status: u8) {
        match self.proc_name() {
            Some(FPC_NM_MSG) => self.one.status = status,
            Some(FPC_NM_MSG2) => self.two.status = status,
            _ => {}
        }
    }

    pub fn bound(&self) -> bool {
        self.proc_name().is_some()
    }

    pub fn select(&self) -> u8 {
        self.one.select_num
    }

    pub fn message_set(&mut self, msg_no: u32, look_at: Vec3) -> u32 {
        let Some(archive) = self.archive else {
            return FPC_M_ERROR_PROCESS_ID;
        };
        fop_msgm_message_set(
            self.procs,
            self.info,
            archive,
            self.clear_count,
            msg_no,
            None,
            look_at,
        )
    }
}

pub struct Ctx<'a> {
    pub entity: Entity,
    pub player_pos: Vec3,
    pub day: bool,
    pub demo_accept: bool,
    pub stories: &'a mut StoryBits,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub text: &'a mut Text<'a>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub stories: ResMut<'w, StoryBits>,
    pub daynight: Res<'w, DayNight>,
    pub archive: Option<Res<'w, MsgArchives>>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Msg<'w, 's> {
    pub procs: ResMut<'w, MsgProcs>,
    pub info: ResMut<'w, MsgGameInfo>,
    pub one: ResMut<'w, Msg1Box>,
    pub two: ResMut<'w, Msg2Box>,
    pub players: Query<'w, 's, &'static Player>,
}

#[allow(clippy::too_many_arguments)]
pub fn control(
    mut world: Env,
    mut msg: Msg,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    do_intent: Res<DoIntent>,
    paths: Option<Res<StagePaths>>,
    switches: Res<Switches>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcKk1), Without<Player>>,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    let day = world.daynight.is_day();
    let clear_count = world.text_flags.clear_count;
    let archive = world.archive.as_deref().map(|held| held as &dyn MsgArchive);
    for (entity, mut actor, mut npc) in &mut npcs {
        let npc = &mut *npc;
        let actor = &mut *actor;
        if !npc.entered {
            npc.entered = true;
            npc.initial_angle = actor.angle[1];
            npc.initial_pos = actor.pos;
            npc.eye_pos = actor.pos;
            if npc.path_idx == 0xFF
                || paths
                    .as_deref()
                    .and_then(|p| p.get(usize::from(npc.path_idx), i32::from(actor.room)))
                    .is_none()
            {
                npc.refused = true;
            }
        }
        if npc.refused {
            continue;
        }
        let pressed = do_intent.0 && !npc.do_held;
        npc.do_held = do_intent.0;
        npc.has_attention = attention(actor.pos, actor.angle[1], player.pos);
        if pressed && npc.has_attention && !npc.talking {
            npc.talking = true;
        }
        let mut text = Text {
            procs: &mut msg.procs,
            info: &mut msg.info,
            clear_count,
            one: &mut msg.one,
            two: &mut msg.two,
            archive,
        };
        let mut ctx = Ctx {
            entity,
            player_pos: player.pos,
            day,
            demo_accept,
            stories: &mut world.stories,
            list: &list,
            active: &mut active,
            text: &mut text,
        };
        let path_points: Vec<Vec3> = paths
            .as_deref()
            .and_then(|p| p.get(usize::from(npc.path_idx), i32::from(actor.room)))
            .map(|path| path.points.iter().map(|p| p.pos).collect())
            .unwrap_or_default();
        wait_action(npc, actor, &path_points, &switches, &mut ctx);
        event_order(npc, &mut ctx);
    }
}

fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

/// `wait_action1` (`:2186-2231`): night runs the second wait, day the first.
fn wait_action(
    npc: &mut NpcKk1,
    actor: &mut Actor,
    path_points: &[Vec3],
    switches: &Switches,
    ctx: &mut Ctx<'_>,
) {
    if npc.action_state == 0 {
        if ctx.day {
            npc.path_ready = false;
            npc.set_state(ST_WAIT);
        } else {
            npc.set_state(ST_WAIT_2);
        }
        npc.action_state = 1;
        return;
    }
    if npc.action_state == 9 {
        return;
    }
    match npc.state {
        ST_WAIT => wait_1(npc, actor),
        ST_TALK => talk_1(npc, ctx),
        ST_WALK => walk_1(npc, actor, path_points),
        ST_WAIT_2 => wait_2(npc, actor, switches),
        _ => {}
    }
}

/// `wait_1` (`:1738-1797`): the path-facing row first, then the idle turn.
fn wait_1(npc: &mut NpcKk1, actor: &mut Actor) {
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    npc.order = 2;
    if npc.path_facing {
        // The path point's angle, turned to with the HIO scale and step.
        let target = npc.initial_angle;
        add_calc_angle_s2(&mut actor.angle[1], target, TURN_SCALE, TURN_MAX);
        if actor.angle[1].wrapping_sub(target).unsigned_abs() < 0x1800 {
            npc.set_state(ST_WALK);
            npc.path_ready = false;
        }
        return;
    }
    // The idle turn toward `initial_angle + 0x8000`-ish offset point
    // (`-100` along the initial facing).
    let offset = Vec3::new(-100.0, 0.0, 0.0);
    let pos = actor.pos + yrot_m(offset, npc.initial_angle);
    let target = to_s16((pos.x - actor.pos.x).atan2(pos.z - actor.pos.z));
    add_calc_angle_s2(&mut actor.angle[1], target, TURN_SCALE, TURN_MAX);
    if !npc.path_ready && actor.angle[1] == target {
        npc.anm_no = 0xB;
    }
    if calc_timer(&mut npc.path_timer) == 0 {
        npc.path_ready = false;
    }
}

/// `wait_2` (`:1900-1960`): turns back to the initial facing, then the partner
/// event row the switch arms. The partner actor lookup is dropped, so the row
/// sets the order without the facing split.
fn wait_2(npc: &mut NpcKk1, actor: &mut Actor, switches: &Switches) {
    actor.angle[1] = add_calc_angle_s(actor.angle[1], npc.initial_angle, 4, 0x800, 0x80);
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    if npc.order == 3 || npc.order == 4 {
        return;
    }
    if npc.talk_flag && npc.switch_no != 0xFF && switches.test(npc.switch_no) {
        npc.order = 3;
        return;
    }
    npc.order = 2;
}

/// `walk_1` (`:1798-1900`): the path point walk, the arrival distance from
/// the HIO row.
fn walk_1(npc: &mut NpcKk1, actor: &mut Actor, points: &[Vec3]) {
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    npc.order = 2;
    if points.is_empty() {
        return;
    }
    let point = points[usize::from(npc.path_point).min(points.len() - 1)];
    if Vec3::new(actor.pos.x - point.x, 0.0, actor.pos.z - point.z).length() < ARRIVE_DISTANCE {
        npc.path_point = (npc.path_point + 1) % points.len() as u8;
        npc.set_state(ST_WAIT_2);
    }
}

/// `talk_1` (`:2147-2185`): the box runs; its end writes the message's bits.
fn talk_1(npc: &mut NpcKk1, ctx: &mut Ctx<'_>) {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(ctx.stories, ctx.day);
        npc.curr_msg = msg;
        npc.msg_id = ctx.text.message_set(msg, npc.eye_pos);
        npc.msg_bound = false;
        return;
    }
    if !npc.msg_bound {
        npc.msg_bound = ctx.text.bound();
        return;
    }
    match ctx.text.status() {
        Some(STATUS_MSG_DISPLAYED) => {
            let select = ctx.text.select();
            if npc.next_msg_status(select) {
                ctx.text.set_status(STATUS_MSG_CONTINUES);
                let msg = npc.curr_msg;
                npc.msg_id = ctx.text.message_set(msg, npc.eye_pos);
                npc.msg_bound = false;
            } else {
                ctx.text.set_status(STATUS_MSG_ENDS);
            }
        }
        Some(STATUS_BOX_CLOSED) => {
            ctx.text.set_status(STATUS_MSG_DESTROYED);
            npc.msg_id = NO_MSG_ID;
            npc.item_no = 0xFF;
            npc.talking = false;
            match npc.curr_msg {
                0x1CA9 => ctx.stories.set(EV_E10),
                _ => {}
            }
            let previous = npc.previous_state;
            npc.set_state(previous);
        }
        _ => {}
    }
}

fn event_order(npc: &mut NpcKk1, ctx: &mut Ctx<'_>) {
    if npc.order == 1 || npc.order == 2 {
        if npc.order == 1
            && let Some(index) = ctx
                .list
                .events
                .iter()
                .position(|event| event.name.starts_with("TALK"))
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, ctx.entity);
        }
    }
    if ctx.demo_accept {
        return;
    }
    if npc.talking && (npc.order == 1 || npc.order == 2) {
        npc.order = 0;
    }
}

fn yrot_m(v: Vec3, yaw: i16) -> Vec3 {
    let (s, c) = super::walk::from_s16(yaw).sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}

fn calc_timer(timer: &mut i16) -> i16 {
    let old = *timer;
    if old != 0 {
        *timer = old - 1;
    }
    old
}
