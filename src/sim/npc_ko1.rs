//! `daNpc_Ko1_c` (`tww/src/d/actor/d_a_npc_ko1.cpp`): Joel and Zill of Outset,
//! one class serving `Ko1` and `Ko2`.
//!
//! Ported: the character decode (`charDecide` `:1446-1491`), the nine staff
//! inits through `createInit`'s dispatch (`:154-267`, `:269-360`), the message
//! choice per staff (`getMsg_HNA_0`..`getMsg_BOU_2` `:1025-1120`, `getMsg`
//! `:1121-1145`), the message chain with its bit-count branch (`next_msgStatus`
//! `:886-1023`, `bitCount` `:1113-1119`), the state table (`setStt`
//! `:1589-1720`), the wait and talk states (`wait_1` `:1788-1823`, `wait_2`
//! `:1824-1835`, `wait_5` `:1868-1887`, `wait_7` `:1915-1954`, `wait_a`
//! `:1975-2005`, `talk_1` `:2190-2257`) and the four wait actions
//! (`wait_action1`..`wait_action4` `:2546-2699`).
//!
//! Dropped, each needing a system the port lacks or being motion no subsystem
//! here consumes: the two body models, head and balloon, their animations and
//! shadows; the joint look-at; the partner actors (`mPartnerId`) the manzai and
//! the swim share; the walk/run/swim/attack/down/manzai/neru bodies, whose
//! states are still dispatched but inert beyond the target assignment; the
//! path cursor (`dPath_c` has no reference body); the demos; and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::daynight::DayNight;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::StoryBits;
use super::intent::DoIntent;
use super::path::StagePaths;
use super::player::Player;
use super::walk::to_s16;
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

pub const KO1_ACTORS: [&str; 2] = ["Ko1", "Ko2"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

const ST_WAIT1: i8 = 1;
const ST_WAIT2: i8 = 2;
const ST_TALK: i8 = 3;
const ST_WALK_PATH: i8 = 4;
const ST_RUN_PLAYER: i8 = 13;
const ST_SWIM_PLAYER: i8 = 7;
const ST_MANZAI: i8 = 0x14;
const ST_TALK2: i8 = 0x15;
const ST_NERU: i8 = 0x1B;

const EV_0520: u16 = 0x0520;
const EV_0E20: u16 = 0x0E20;
const EV_0104: u16 = 0x0104;
const EV_0210: u16 = 0x0210;
const EV_0220: u16 = 0x0220;
const EV_0240: u16 = 0x0240;
const EV_0208: u16 = 0x0208;
const EV_3101: u16 = 0x3101;
const EV_2C04: u16 = 0x2C04;
const EV_3340: u16 = 0x3340;
const EV_3801: u16 = 0x3801;
const REG_BFFF: u16 = 0xBFFF;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcKo1 {
    pub entered: bool,
    pub refused: bool,
    /// `mType`: `0` for `Ko1`, `1` for `Ko2`.
    pub kind: i8,
    /// `mStaff`, the row into the nine inits.
    pub staff: i8,
    pub path_idx: u8,
    pub state: i8,
    /// `m8A4`: the state the talk returns to.
    pub return_state: i8,
    pub action: i8,
    pub action_state: i8,
    pub event_order: i8,
    pub attention: bool,
    pub talking: bool,
    pub look_mode: i8,
    pub look_angle: i16,
    pub no_turn: bool,
    pub anm_index: i8,
    pub anm_ended: bool,
    pub wait_timer: i16,
    pub neru_timer: f32,
    pub m84e: i16,
    pub home_angle: i16,
    pub home_pos: Vec3,
    pub target_pos: Vec3,
    pub look_pos: Vec3,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub manzai_msg_status: u8,
    pub do_held: bool,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
    pub seed: u32,
}

impl NpcKo1 {
    pub fn spawn(name: &str, parameters: u32, actor: &Actor) -> Self {
        let param = (parameters & 0xFF) as i32;
        let (kind, staff) = match name {
            "Ko1" => (
                0,
                match param {
                    0 => 0,
                    1 => 1,
                    2 => 2,
                    3 => 3,
                    4 => 4,
                    _ => -1,
                },
            ),
            "Ko2" => (
                1,
                match param {
                    0 => 5,
                    1 => 6,
                    2 => 7,
                    3 => 8,
                    _ => -1,
                },
            ),
            _ => (-1, -1),
        };
        Self {
            entered: false,
            refused: staff == -1,
            kind,
            staff,
            path_idx: ((parameters >> 16) & 0xFF) as u8,
            state: ST_WAIT1,
            return_state: ST_WAIT1,
            action: 1,
            action_state: 0,
            event_order: 0,
            attention: false,
            talking: false,
            look_mode: 0,
            look_angle: 0,
            no_turn: false,
            anm_index: 0xE,
            anm_ended: false,
            wait_timer: 0,
            neru_timer: 0.0,
            m84e: 0,
            home_angle: actor.angle[1],
            home_pos: actor.pos,
            target_pos: actor.pos,
            look_pos: actor.pos,
            msg_id: NO_MSG_ID,
            curr_msg: 0xFFFF_FFFF,
            msg_bound: false,
            manzai_msg_status: 0,
            do_held: false,
            initial_angle: actor.angle[1],
            initial_pos: actor.pos,
            eye_pos: actor.pos,
            seed: (actor.pos.x.to_bits() ^ actor.pos.z.to_bits()) | 1,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0
    }

    fn rnd_range(&mut self, low: i16, high: i16) -> i16 {
        let unit = self.rnd();
        low + ((high - low) as f32 * unit) as i16
    }

    /// `createInit`'s staff dispatch (`:301-345`), answering false when the row
    /// refuses.
    fn create_init(&mut self, stories: &StoryBits, day: bool) -> bool {
        match self.staff {
            0 => !stories.test(EV_0520),
            1 => !stories.test(EV_0520),
            2 => !stories.test(EV_0520),
            3 => !stories.test(EV_0520),
            4 => stories.test(EV_0520) && day,
            5 => !stories.test(EV_0E20),
            6 => stories.test(EV_0E20),
            7 => stories.test(EV_0520) && day,
            8 => stories.test(EV_0520) && !day,
            _ => false,
        }
    }

    /// `setStt` (`:1589-1720`): the shared rows for the wait states and the
    /// talk state's return pointer.
    fn set_state(&mut self, state: i8) {
        let previous = self.state;
        self.m84e = 0;
        self.state = state;
        match state {
            ST_WAIT1 | ST_WAIT2 | 12 | 22 | 29 => {
                match state {
                    ST_WAIT1 => self.neru_timer = 90.0 + self.rnd() * 90.0,
                    ST_WAIT2 => self.wait_timer = (self.seed & 3) as i16 + 1,
                    _ => {}
                }
                if previous != ST_TALK {
                    self.look_mode = 3;
                    self.look_angle = self.home_angle;
                    self.no_turn = false;
                }
                self.event_order = 0;
            }
            ST_TALK => {
                self.look_mode = 1;
                self.no_turn = false;
                self.event_order = 0;
            }
            _ => {}
        }
    }

    /// `getMsg` (`:1121-1145`), the six live rows.
    fn get_msg(&mut self, stories: &StoryBits) -> u32 {
        match self.staff {
            0 => 0xB55 + u32::from(stories.test(EV_0220)),
            1 => 0xAF4 + u32::from(stories.test(EV_0240)),
            2 => 0xB62 + u32::from(stories.test(EV_3101)),
            3 => {
                if stories.test(EV_2C04) {
                    if self.anm_index == 6 { 0xB5E } else { 0xB5A }
                } else {
                    0xB59
                }
            }
            5 => {
                if stories.test(EV_0104) {
                    0xAF3
                } else {
                    0xAF1 + u32::from(stories.test(EV_0210))
                }
            }
            6 => 0xAF4 + u32::from(stories.test(EV_0208)),
            7 => {
                if stories.test(EV_3801) {
                    if stories.test(EV_3340) {
                        0xB08
                    } else if bit_count(stories.reg(REG_BFFF)) >= 2 {
                        0xB07
                    } else {
                        0xB00
                    }
                } else {
                    0xAF6
                }
            }
            _ => 0,
        }
    }

    /// `next_msgStatus` (`:886-1023`), answering true while the chain runs.
    fn next_msg_status(&mut self) -> bool {
        match self.curr_msg {
            0xAF4 => self.curr_msg = 0xB57,
            0xAF5 => self.curr_msg = 0xB58,
            0xB59 => self.curr_msg = 0xB5A,
            0xB5A => self.curr_msg = 0xB5B,
            0xB5B => self.curr_msg = 0xB5C,
            0xB5C => self.curr_msg = 0xB5D,
            0xB5D => self.curr_msg = 0xB64,
            0xB5E => self.curr_msg = 0xB5F,
            0xB5F => self.curr_msg = 0xB60,
            0xB60 => self.curr_msg = 0xB61,
            0xB61 => self.curr_msg = 0xB65,
            0xAF6 => self.curr_msg = 0xAF7,
            0xAF7 => self.curr_msg = 0xAF8,
            0xAF8 => self.curr_msg = 0xAF9,
            0xAF9 => self.curr_msg = 0xAFA,
            0xAFA => self.curr_msg = 0xAFB,
            0xAFB => self.curr_msg = 0xAFD,
            0xAFC | 0xAFD => self.curr_msg = 0xAFE,
            0xAFE => self.curr_msg = 0xAFF,
            0xB00 | 0xB07 => self.curr_msg = 0xB01,
            0xB01 => self.curr_msg = 0xB02,
            0xB02 => self.curr_msg = 0xB03,
            0xB03 => self.curr_msg = 0xB04,
            0xB04 => self.curr_msg = 0xB05,
            0xB05 => self.curr_msg = 0xB06,
            0xB08 => self.curr_msg = 0xB09,
            0xB09 => self.curr_msg = 0xB0A,
            0xB0A => self.curr_msg = 0xB0B,
            0xB0B => self.curr_msg = 0xB0C,
            0xB0C => self.curr_msg = 0xB0D,
            _ => return false,
        }
        true
    }

    /// `talk_1`'s per-message event bits (`:2211-2237`).
    fn message_end(&mut self, stories: &mut StoryBits) {
        match self.curr_msg {
            0xAF1 => stories.set(EV_0210),
            0xAFF => stories.set(EV_3801),
            0xB06 => stories.set(EV_3340),
            0xB55 => stories.set(EV_0220),
            0xB57 => {
                stories.set(EV_0208);
                stories.set(EV_0240);
            }
            0xB62 => stories.set(EV_3101),
            0xB64 => {
                stories.set(EV_2C04);
                self.anm_index = 6;
            }
            _ => {}
        }
    }
}

fn bit_count(bits: u8) -> i8 {
    bits.count_ones() as i8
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
    pub daynight: Res<'w, DayNight>,
    pub stories: ResMut<'w, StoryBits>,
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

pub fn control(
    mut world: Env,
    mut msg: Msg,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    do_intent: Res<DoIntent>,
    paths: Option<Res<StagePaths>>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcKo1), Without<Player>>,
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
            npc.eye_pos = actor.pos;
            npc.home_pos = actor.pos;
            npc.target_pos = actor.pos;
            npc.look_pos = actor.pos;
            let path_ok = npc.path_idx == 0xFF
                || paths
                    .as_deref()
                    .and_then(|p| p.get(usize::from(npc.path_idx), i32::from(actor.room)))
                    .is_some();
            if !path_ok || !npc.create_init(&world.stories, day) {
                npc.refused = true;
            }
        }
        if npc.refused {
            continue;
        }
        let pressed = do_intent.0 && !npc.do_held;
        npc.do_held = do_intent.0;
        npc.attention = attention(actor.pos, actor.angle[1], player.pos);
        if pressed && npc.attention && !npc.talking {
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
        wait_action(npc, &mut ctx);
        event_order(npc, &mut ctx);
    }
}

fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

fn wait_action(npc: &mut NpcKo1, ctx: &mut Ctx<'_>) {
    if npc.action_state == 0 {
        let state = match npc.action {
            1 => ST_WAIT1,
            2 => 12,
            3 => 0x1D,
            4 => ST_NERU,
            _ => ST_WAIT1,
        };
        npc.set_state(state);
        npc.action_state = 1;
        return;
    }
    if npc.action_state == 9 {
        return;
    }
    match npc.state {
        ST_WAIT1 => wait_1(npc),
        ST_WAIT2 => wait_2(npc),
        12 | 22 => wait_5(npc, 13),
        ST_TALK | ST_TALK2 => talk_1(npc, ctx),
        ST_WALK_PATH | ST_RUN_PLAYER | ST_SWIM_PLAYER => {}
        ST_MANZAI => {
            if let Some(status) = ctx.text.status() {
                npc.manzai_msg_status = status;
            } else {
                npc.manzai_msg_status = 0;
            }
        }
        ST_NERU => {}
        _ => {}
    }
}

/// `wait_1` (`:1788-1823`).
fn wait_1(npc: &mut NpcKo1) {
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    npc.event_order = 2;
    npc.look_mode = 3;
    npc.look_angle = npc.home_angle;
    if npc.anm_index == 6 {
        if npc.anm_ended {
            calc_timer_i16(&mut npc.wait_timer);
        }
        if npc.wait_timer == 0 || npc.attention {
            npc.wait_timer = (npc.seed & 3) as i16 + 1;
            npc.neru_timer = 90.0 + npc.rnd() * 90.0;
            npc.anm_index = 0;
        }
        return;
    }
    if npc.attention {
        npc.m84e = 0x3C;
    }
    if calc_timer_i16(&mut npc.m84e) != 0 {
        npc.look_mode = 1;
        return;
    }
    if npc.neru_timer <= 0.0 {
        npc.anm_index = 6;
    } else {
        npc.neru_timer -= 1.0;
    }
}

/// `wait_2` (`:1824-1835`).
fn wait_2(npc: &mut NpcKo1) {
    if npc.anm_ended {
        calc_timer_i16(&mut npc.wait_timer);
        if npc.wait_timer == 0 || npc.attention || npc.talking {
            npc.set_state(ST_WAIT1);
        }
    }
}

/// `wait_5` (`:1868-1887`): closes the gap to the target point before moving on.
fn wait_5(npc: &mut NpcKo1, next: i8) {
    if (npc.target_pos - npc.home_pos).length() < 200.0 {
        npc.set_state(next);
    }
}

/// `talk_1` (`:2190-2257`): the box runs, then the message's bits and the
/// staff-dependent exit.
fn talk_1(npc: &mut NpcKo1, ctx: &mut Ctx<'_>) {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(ctx.stories);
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
            if npc.next_msg_status() {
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
            npc.message_end(ctx.stories);
            npc.talking = false;
            match npc.staff {
                1 | 3 | 6 | 7 => npc.set_state(ST_TALK2),
                _ => {
                    let back = npc.return_state;
                    npc.set_state(back);
                    npc.m84e = 0x3C;
                }
            }
        }
        _ => {}
    }
}

/// `eventOrder`/`checkOrder` (`:...`), the demo rows through the event list.
fn event_order(npc: &mut NpcKo1, ctx: &mut Ctx<'_>) {
    if npc.event_order == 1 || npc.event_order == 2 {
        if npc.event_order == 1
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
    if npc.talking && (npc.event_order == 1 || npc.event_order == 2) {
        npc.event_order = 0;
    }
}

/// `cLib_calcTimer` for `s16` fields.
fn calc_timer_i16(timer: &mut i16) -> i16 {
    let old = *timer;
    if old != 0 {
        *timer = old - 1;
    }
    old
}
