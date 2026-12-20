//! `daNpc_Gk1_c` (`tww/src/d/actor/d_a_npc_gk1.cpp`): Mila's father.
//!
//! Ported: the create gate on story bit `0x2D01` (`init_GK1_0` `:102-110`), the
//! message choice (`getMsg_GK1_0` `:364-375`) and chain (`next_msgStatus`
//! `:313-363`) over bits `0xB02`, `0x1680`, `0x1640`, `0xE08` and the clock,
//! the wait and talk actions (`wait_1` `:600-626`, `talk_1` `:627-656`,
//! `wait_action1` `:657-680`), the look modes (`lookBack` `:302-338`) and the
//! event ordering (`eventOrder`/`checkOrder` `:386-430`).
//!
//! Dropped, each needing a system the port lacks: the model, face textures and
//! shadows; the partner actor the look mode 4 tracks (`searchByID` `:288-300`);
//! the demo cut functions; and the present exchange, which spawns an item actor.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::daynight::DayNight;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::StoryBits;
use super::intent::DoIntent;
use super::player::Player;
use super::walk;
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

pub const GK1_ACTORS: [&str; 1] = ["Gk1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
const EVENT_NAME: &str = "gk1_demo";
const EV_2D01: u16 = 0x2D01;
const EV_0B02: u16 = 0x0B02;
const EV_1680: u16 = 0x1680;
const EV_1640: u16 = 0x1640;
const EV_0E08: u16 = 0x0E08;

const ST_WAIT: i8 = 1;
const ST_TALK: i8 = 2;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcGk1 {
    pub entered: bool,
    pub state: i8,
    pub previous_state: i8,
    pub action_status: i8,
    pub order: i8,
    pub event_index: usize,
    pub next_msg: u32,
    pub curr_msg: u32,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub present_item: u8,
    pub talking: bool,
    pub has_attention: bool,
    pub look_mode: u8,
    pub look_angle: i16,
    pub look_pos: Vec3,
    pub no_turn: bool,
    pub return_angle: bool,
    pub turn_speed: i16,
    pub initial_angle: i16,
    pub wait_timer: i16,
    pub eye_pos: Vec3,
    pub do_held: bool,
}

impl NpcGk1 {
    pub fn spawn() -> Self {
        Self {
            entered: false,
            state: ST_WAIT,
            previous_state: ST_WAIT,
            action_status: 0,
            order: 0,
            event_index: 0,
            next_msg: 0,
            curr_msg: 0xFFFF_FFFF,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            present_item: 0xFF,
            talking: false,
            has_attention: false,
            look_mode: 0,
            look_angle: 0,
            look_pos: Vec3::ZERO,
            no_turn: false,
            return_angle: false,
            turn_speed: 0,
            initial_angle: 0,
            wait_timer: 0,
            eye_pos: Vec3::ZERO,
            do_held: false,
        }
    }

    /// `getMsg_GK1_0` (`:364-375`).
    fn get_msg(&self, stories: &StoryBits, day: bool) -> u32 {
        if stories.test(EV_0B02) && !stories.test(EV_1680) {
            return 0x28A1;
        }
        if !day {
            return if stories.test(EV_1640) {
                0x28A7
            } else {
                0x28A6
            };
        }
        if stories.test(EV_0E08) {
            0x28AF
        } else {
            0x28AB
        }
    }

    /// `next_msgStatus` (`:313-363`).
    fn next_msg_status(&mut self, stories: &StoryBits) -> bool {
        match self.curr_msg {
            0x28A1 => self.curr_msg = 0x28A2,
            0x28A2 => self.curr_msg = 0x28A3,
            0x28A3 => self.curr_msg = 0x28A4,
            0x28A4 => self.curr_msg = 0x28A5,
            0x28A6 => self.curr_msg = 0x28A7,
            0x28A7 => self.curr_msg = 0x28A8,
            0x28A8 => {
                if stories.test(EV_1640) {
                    return false;
                }
                self.curr_msg = 0x28A9;
            }
            0x28A9 => self.curr_msg = 0x28AA,
            0x28AB => self.curr_msg = 0x28AC,
            0x28AC => self.curr_msg = 0x28AD,
            0x28AD => self.curr_msg = 0x28AE,
            0x28AF => self.curr_msg = 0x28B0,
            _ => return false,
        }
        true
    }

    fn set_state(&mut self, state: i8) {
        self.previous_state = self.state;
        self.state = state;
        self.order = 0;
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
    pub demo_accept: bool,
    pub day: bool,
    pub stories: &'a mut StoryBits,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub event_index: Option<usize>,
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
    mut npcs: Query<(Entity, &mut Actor, &mut NpcGk1), Without<Player>>,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
    let event_index = list.event_index(EVENT_NAME);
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
            npc.eye_pos = actor.pos;
            npc.look_pos = actor.pos;
            if !world.stories.test(EV_2D01) {
                npc.state = -1;
            }
        }
        if npc.state < 0 {
            continue;
        }
        let pressed = do_intent.0 && !npc.do_held;
        npc.do_held = do_intent.0;
        npc.has_attention = (player.pos - actor.pos).length() < 400.0;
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
            demo_accept,
            day,
            stories: &mut world.stories,
            list: &list,
            active: &mut active,
            event_index,
            text: &mut text,
        };
        if pressed && npc.has_attention && !npc.talking {
            npc.talking = true;
        }
        wait_action(npc, actor, &player, &mut ctx);
        event_order(npc, &mut ctx);
    }
}

fn event_order(npc: &mut NpcGk1, ctx: &mut Ctx<'_>) {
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
    } else if npc.order >= 3 {
        npc.event_index = (npc.order - 3) as usize;
        if let Some(index) = ctx.event_index
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, ctx.entity);
        }
    }
}

fn wait_action(npc: &mut NpcGk1, actor: &mut Actor, player: &Player, ctx: &mut Ctx<'_>) {
    match npc.action_status {
        0 => {
            npc.set_state(ST_WAIT);
            npc.return_angle = true;
            npc.action_status = 1;
        }
        _ => match npc.state {
            ST_WAIT => wait1(npc, actor, player),
            ST_TALK => talk1(npc, ctx),
            _ => {}
        },
    }
}

fn wait1(npc: &mut NpcGk1, actor: &mut Actor, player: &Player) {
    let distance = (actor.pos - player.pos).length();
    npc.return_angle = distance > 300.0;
    if npc.return_angle {
        actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], npc.initial_angle, 4, 0x800, 0x80);
    }
    if npc.talking {
        npc.set_state(ST_TALK);
        npc.look_mode = 1;
        npc.no_turn = false;
        npc.return_angle = false;
        return;
    }
    npc.order = 2;
    npc.no_turn = true;
    npc.look_mode = if npc.has_attention { 1 } else { 0 };
}

fn talk1(npc: &mut NpcGk1, ctx: &mut Ctx<'_>) {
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
            if npc.next_msg_status(ctx.stories) {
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
            match npc.curr_msg {
                0x28A5 => ctx.stories.set(EV_1680),
                0x28AA => ctx.stories.set(EV_1640),
                _ => {}
            }
            npc.present_item = 0xFF;
            npc.msg_id = NO_MSG_ID;
            let previous = npc.previous_state;
            npc.set_state(previous);
            npc.talking = false;
            npc.wait_timer = 15;
        }
        _ => {}
    }
}
