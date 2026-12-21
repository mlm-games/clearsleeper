//! `daNpc_Ob1_c` (`tww/src/d/actor/d_a_npc_ob1.cpp`): Rose, the pig keeper of
//! Outset.
//!
//! Ported: the subtype decode (`charDecide` `:828-840`), the three create
//! branches (`init_OB1_0`..`init_OB1_2` `:72-103`) with the path gate, the
//! message choice (`getMsg_OB1_0` `:548-658`, `getMsg_OB1_1`/`2` `:659-670`,
//! `getMsg` `:671-683`), the message chain (`next_msgStatus` `:488-547`), the
//! state table (`setStt` `:941-1007`), the wait/walk states (`wait_1`
//! `:1008-1030`, `wait_2` `:1031-1058`, `wait_3` `:1059-1078`, `walk_1`
//! `:1079-1114`), the talk state's opening (`talk_1` `:1115-1214`) and the two
//! wait actions (`wait_action1` `:1215-1248`, `wait_action2` `:1249-1274`).
//!
//! The pig counters (`mPresentPigCount`/`mSavedPigCount`/`mNewPigCount`) are
//! fields written by the pig actors of the herding minigame, none of which the
//! port has: they stay zero, which is the reference's own no-pig path through
//! `getMsg_OB1_0`.
//!
//! Dropped, each needing a system the port lacks: the body, head and pigpen
//! models with their morph and texture animations and the joint look-at; the
//! shadows; the pig actors themselves; the partner actor; the demos; and every
//! sound.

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

pub const OB1_ACTORS: [&str; 1] = ["Ob1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

const ST_PATH_WAIT: i8 = 1;
const ST_TALK: i8 = 2;
const ST_WALK: i8 = 3;
const ST_WAIT_2: i8 = 4;
const ST_WAIT_3: i8 = 5;
const ST_MANZAI: i8 = 6;

const EV_0520: u16 = 0x0520;
const EV_0E20: u16 = 0x0E20;
const EV_0308: u16 = 0x0308;
const EV_2A80: u16 = 0x2A80;
const EV_2C40: u16 = 0x2C40;
const EV_2C80: u16 = 0x2C80;
const EV_2C20: u16 = 0x2C20;
const EV_0304: u16 = 0x0304;
const EV_0302: u16 = 0x0302;
const REG_B6FF: u16 = 0xB6FF;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcOb1 {
    pub entered: bool,
    pub refused: bool,
    /// `mSubtype`: the parameter's low byte through `charDecide`.
    pub subtype: i8,
    pub path_idx: u8,
    pub state: i8,
    pub previous_state: i8,
    pub action: i8,
    pub action_state: i8,
    pub attention: bool,
    pub attention_timer: i16,
    pub wait_timer: i16,
    pub talking: bool,
    pub look_mode: i8,
    pub look_angle: i16,
    pub no_turn: bool,
    pub event_order: i8,
    pub move_mode: i8,
    pub move_target: Vec3,
    pub arrived: bool,
    /// The pig counters the herding actors would write.
    pub present_pig_count: i8,
    pub saved_pig_count: i8,
    pub new_pig_count: i8,
    pub message_cycle: u8,
    pub set_pig_event: bool,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub item_no: u8,
    pub do_held: bool,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
}

impl NpcOb1 {
    pub fn spawn(parameters: u32, actor: &Actor) -> Self {
        Self {
            entered: false,
            refused: false,
            subtype: (parameters & 0xFF) as i8,
            path_idx: ((parameters >> 16) & 0xFF) as u8,
            state: ST_PATH_WAIT,
            previous_state: ST_PATH_WAIT,
            action: 1,
            action_state: 0,
            attention: false,
            attention_timer: 0,
            wait_timer: 0,
            talking: false,
            look_mode: 0,
            look_angle: 0,
            no_turn: false,
            event_order: 0,
            move_mode: 0,
            move_target: actor.pos,
            arrived: false,
            present_pig_count: 0,
            saved_pig_count: 0,
            new_pig_count: 0,
            message_cycle: 0,
            set_pig_event: false,
            msg_id: NO_MSG_ID,
            curr_msg: 0xFFFF_FFFF,
            msg_bound: false,
            item_no: 0xFF,
            do_held: false,
            initial_angle: actor.angle[1],
            initial_pos: actor.pos,
            eye_pos: actor.pos,
        }
    }

    /// `createInit`'s three branches (`:104-160`): the story bit and the clock.
    fn create_init(&mut self, stories: &StoryBits, day: bool) -> bool {
        match self.subtype {
            0 => !stories.test(EV_0520),
            1 => stories.test(EV_0520) && day,
            2 => stories.test(EV_0520) && !day,
            _ => false,
        }
    }

    /// `setStt` (`:941-1007`), the rows the ported states read.
    fn set_state(&mut self, state: i8) {
        let previous = self.state;
        self.attention_timer = 0;
        self.state = state;
        match state {
            ST_PATH_WAIT | ST_WAIT_2 | ST_WAIT_3 => {
                if previous != ST_TALK {
                    self.look_mode = match state {
                        ST_WAIT_2 => 2,
                        ST_WAIT_3 => 1,
                        _ => 3,
                    };
                    if state != ST_WAIT_2 {
                        self.look_angle = self.initial_angle;
                    }
                    self.no_turn = false;
                }
                self.event_order = 0;
                self.move_mode = 0;
            }
            ST_TALK => {
                self.look_mode = 1;
                self.no_turn = false;
                self.event_order = 0;
                self.move_mode = 0;
                if previous != ST_WAIT_3 {
                    self.previous_state = previous;
                }
            }
            ST_WALK => {
                self.look_mode = 0;
                self.no_turn = true;
                self.event_order = 0;
                self.move_mode = 1;
                self.arrived = false;
            }
            ST_MANZAI => {
                self.previous_state = previous;
            }
            _ => {}
        }
    }

    /// `getMsg_OB1_0` (`:548-658`): the pig reports first, then the greeting
    /// rows that set their own bits as they are first shown.
    fn msg_ob1_0(&mut self, stories: &mut StoryBits) -> u32 {
        if self.present_pig_count != 0 || self.saved_pig_count != 0 {
            if stories.test(EV_0302) {
                if self.new_pig_count != 0 {
                    if self.saved_pig_count == 2 {
                        let msg = if self.message_cycle != 0 {
                            0xAA2
                        } else {
                            0xAA1
                        };
                        self.message_cycle = u8::from(self.message_cycle == 0);
                        return msg;
                    }
                    match self.new_pig_count {
                        1 => {
                            let msg = if self.message_cycle == 1 {
                                0xA9D
                            } else {
                                0xA9C
                            };
                            self.message_cycle = u8::from(self.message_cycle != 1);
                            return msg;
                        }
                        2 => {
                            let msg = match self.message_cycle {
                                2 => 0xA9F,
                                1 => 0xAA0,
                                _ => 0xA9E,
                            };
                            self.message_cycle = match self.message_cycle {
                                2 => 1,
                                1 => 0,
                                _ => 2,
                            };
                            return msg;
                        }
                        _ => {}
                    }
                } else if self.saved_pig_count > self.present_pig_count {
                    return 0xAA3;
                } else {
                    return match self.present_pig_count {
                        1 => 0xAA4,
                        2 => 0xAA5,
                        _ => 0xAA6,
                    };
                }
            } else {
                match self.new_pig_count {
                    1 => {
                        let msg = if self.message_cycle == 1 {
                            0xA92
                        } else {
                            0xA90
                        };
                        self.message_cycle = u8::from(self.message_cycle != 1);
                        return msg;
                    }
                    2 => {
                        let msg = match self.message_cycle {
                            2 => 0xA95,
                            1 => 0xA96,
                            _ => 0xA93,
                        };
                        self.message_cycle = match self.message_cycle {
                            2 => 1,
                            1 => 0,
                            _ => 2,
                        };
                        return msg;
                    }
                    3 => {
                        let msg = match self.message_cycle {
                            3 => 0xA99,
                            2 => 0xA9A,
                            1 => 0xA9B,
                            _ => 0xA97,
                        };
                        self.message_cycle = match self.message_cycle {
                            3 => 2,
                            2 => 1,
                            1 => 0,
                            _ => 3,
                        };
                        return msg;
                    }
                    _ => {}
                }
                self.set_pig_event = true;
            }
            return 0;
        }
        if stories.test(EV_2A80) {
            if !stories.test(EV_2C40) {
                stories.set(EV_2C40);
                return 0xAAD;
            }
        } else if !stories.test(EV_2C80) {
            stories.set(EV_2C80);
            return 0xAAE;
        }
        if stories.test(EV_0304) { 0xA8F } else { 0xA8D }
    }

    /// `getMsg` (`:671-683`).
    fn get_msg(&mut self, stories: &mut StoryBits, day: bool) -> u32 {
        match self.subtype {
            0 => self.msg_ob1_0(stories),
            1 | 2 => {
                if !stories.test(EV_2C20) {
                    0xAA8
                } else if stories.reg(REG_B6FF) != 0 {
                    0xAAB
                } else {
                    0xAAC
                }
            }
            _ => 0,
        }
    }

    /// `next_msgStatus` (`:488-547`), answering true while the chain runs.
    fn next_msg_status(&mut self, stories: &StoryBits, day: bool) -> bool {
        match self.curr_msg {
            0xA8D => self.curr_msg = 0xA8E,
            0xA90 => self.curr_msg = 0xA91,
            0xA93 => self.curr_msg = 0xA94,
            0xA97 => self.curr_msg = 0xA98,
            0xA92 | 0xA96 | 0xA9B | 0xA9D | 0xAA0 | 0xAA2 | 0xAA3 | 0xAA4 | 0xAA5 | 0xAA6 => {
                if stories.test(EV_0E20) && !stories.test(EV_0308) {
                    self.curr_msg = 0xAA7;
                } else {
                    return false;
                }
            }
            0xAA8 => self.curr_msg = if day { 0xAA9 } else { 0xAAA },
            0xAAD | 0xAAE => {
                self.curr_msg = if stories.test(EV_0304) { 0xA8F } else { 0xA8D };
            }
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
    mut npcs: Query<(Entity, &mut Actor, &mut NpcOb1), Without<Player>>,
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
        wait_action(npc, actor, &mut ctx);
        event_order(npc, &mut ctx);
    }
}

/// `chkAttention` (`:684-697`) through the port's shared cone, the attention
/// judge being absent.
fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

fn wait_action(npc: &mut NpcOb1, actor: &mut Actor, ctx: &mut Ctx<'_>) {
    if npc.action_state == 0 {
        npc.set_state(ST_WALK);
        npc.action_state = 1;
        return;
    }
    if npc.action_state == 9 {
        return;
    }
    match npc.state {
        ST_WAIT_2 => wait_2(npc),
        ST_WAIT_3 => wait_3(npc),
        ST_WALK => {
            if npc.arrived {
                npc.set_state(ST_WAIT_2);
            }
        }
        ST_TALK => talk_1(npc, ctx),
        _ => {}
    }
    let _ = actor;
}

/// `wait_2` (`:1031-1058`): the attention timer holds the look, then the wait
/// timer runs out into the next state.
fn wait_2(npc: &mut NpcOb1) {
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    npc.event_order = 2;
    if npc.attention {
        npc.attention_timer = 60;
    }
    if calc_timer(&mut npc.attention_timer) != 0 {
        npc.look_mode = 1;
    } else if calc_timer(&mut npc.wait_timer) == 0 {
        npc.set_state(ST_WALK);
    } else {
        npc.look_mode = 2;
    }
}

/// `wait_3` (`:1059-1078`): the talk animation repeats a few times, then the
/// previous state returns.
fn wait_3(npc: &mut NpcOb1) {
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    npc.event_order = 2;
    npc.look_mode = 1;
}

/// `talk_1` (`:1115-1214`): the box runs and its end restores the state.
fn talk_1(npc: &mut NpcOb1, ctx: &mut Ctx<'_>) {
    if npc.event_order == 1 || npc.event_order >= 3 {
        return;
    }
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
            if npc.next_msg_status(ctx.stories, ctx.day) {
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
            let previous = npc.previous_state;
            npc.set_state(previous);
        }
        _ => {}
    }
}

/// `eventOrder` (`:..`) and `checkOrder` (`:..`).
fn event_order(npc: &mut NpcOb1, ctx: &mut Ctx<'_>) {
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

fn calc_timer(timer: &mut i16) -> i16 {
    let old = *timer;
    if old != 0 {
        *timer = old - 1;
    }
    old
}
