//! `daNpc_Kp1_c` (`tww/src/d/actor/d_a_npc_kp1.cpp`): Maggie.
//!
//! Ported: the create gate (`createInit` `:56-77`: only with story bit `0x2D01`),
//! the message chain (`getMsg` `:360-400`, `next_msgStatus` `:300-360`) over the
//! present flags, the letter and heart reserves and the `0xCCFF` event register,
//! the attention and look modes (`chkAttention` `:480-490`, `lookBack`
//! `:440-478`), the wait and talk actions (`wait01` `:600-625`, `talk01`
//! `:626-660`, `wait_action1` `:661-680`) and the two demo orderings
//! (`eventOrder`/`checkOrder` `:402-430`, `event_proc` `:570-590`).
//!
//! Dropped, each needing a system the port lacks: the model, head textures,
//! letter models and shadows; the `Kp` private cut (`privateCut`, which spawns
//! present actors through the event item partner); and the reserve-item save
//! record the two reserve checks read.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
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

pub const KP1_ACTORS: [&str; 1] = ["Kp1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
const EVENT_LETTER: &str = "GET_MAGYS_LTTR";
const EVENT_HEART: &str = "GET_KAKERA_HRT";

const EV_2D01: u16 = 0x2D01;
const EV_CCFF: u16 = 0xCCFF;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcKp1 {
    pub entered: bool,
    /// `mState` / `mPreviousState`.
    pub state: i8,
    pub previous_state: i8,
    pub action_status: i8,
    /// `mOrder` and the action the demo cut runs.
    pub order: i8,
    pub event_action: i8,
    /// `mNextMsg` and the message shown.
    pub next_msg: u32,
    pub curr_msg: u32,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub item_no: u8,
    pub gave_letter: bool,
    pub gave_heart: bool,
    pub refused: bool,
    pub cancel_present: bool,
    pub attention: bool,
    pub talking: bool,
    pub has_attention: bool,
    pub look_mode: i8,
    pub look_angle: i16,
    pub no_turn: bool,
    pub turn_speed: i16,
    pub anm_no: i8,
    pub anm_attr: u8,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
    pub head_pos: Vec3,
    pub look_pos: Vec3,
    pub do_held: bool,
    pub action_result: bool,
}

impl NpcKp1 {
    pub fn spawn() -> Self {
        Self {
            entered: false,
            state: 1,
            previous_state: 1,
            action_status: 0,
            order: 0,
            event_action: 0,
            next_msg: 0,
            curr_msg: 0xFFFF_FFFF,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            item_no: 0xFF,
            gave_letter: false,
            gave_heart: false,
            refused: false,
            cancel_present: false,
            attention: false,
            talking: false,
            has_attention: false,
            look_mode: 0,
            look_angle: 0,
            no_turn: false,
            turn_speed: 0,
            anm_no: -1,
            anm_attr: 0,
            initial_angle: 0,
            initial_pos: Vec3::ZERO,
            eye_pos: Vec3::ZERO,
            head_pos: Vec3::ZERO,
            look_pos: Vec3::ZERO,
            do_held: false,
            action_result: false,
        }
    }

    /// `getMsg` (`:360-400`).
    fn get_msg(&mut self, stories: &StoryBits) -> u32 {
        if self.gave_letter {
            self.gave_letter = false;
            return 0x1E92;
        }
        if self.gave_heart {
            self.gave_heart = false;
            return 0x1E9E;
        }
        if stories.reg(EV_CCFF) >= 1 {
            0x1E84
        } else if self.refused {
            0x1E93
        } else {
            0x1E8A
        }
    }

    /// `next_msgStatus` (`:300-360`).
    fn next_msg_status(&mut self, stories: &mut StoryBits, select: u8) -> bool {
        let _ = select;
        match self.curr_msg {
            0x1E83 => self.curr_msg = 0x1E85,
            0x1E84 => self.curr_msg = 0x1E86,
            0x1E85 | 0x1E86 => {
                return false;
            }
            0x1E8A => self.curr_msg = 0x1E8B,
            0x1E8B => {
                if stories.reg(EV_CCFF) == 0 {
                    self.curr_msg = 0x1E8C;
                } else {
                    self.curr_msg = 0x1E8D;
                }
            }
            0x1E8C => {
                stories.set_reg(EV_CCFF, 1);
                self.curr_msg = 0x1E8E;
            }
            0x1E8D => self.curr_msg = 0x1E8E,
            0x1E8E => {
                self.refused = true;
                self.curr_msg = 0x1E8F;
            }
            0x1E8F => return false,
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

fn distance_angle(a: i16, b: i16) -> u16 {
    b.wrapping_sub(a).unsigned_abs()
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
    pub stories: &'a mut StoryBits,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub letter_idx: Option<usize>,
    pub heart_idx: Option<usize>,
    pub text: &'a mut Text<'a>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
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
    mut npcs: Query<(Entity, &mut Actor, &mut NpcKp1), Without<Player>>,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
    let letter_idx = list.event_index(EVENT_LETTER);
    let heart_idx = list.event_index(EVENT_HEART);
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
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
        npc.has_attention = (player.pos - actor.pos).length() < 400.0
            && distance_angle(
                actor.angle[1],
                walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z)),
            ) < 0x4000;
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
            stories: &mut world.stories,
            list: &list,
            active: &mut active,
            letter_idx,
            heart_idx,
            text: &mut text,
        };
        if pressed && npc.has_attention && !npc.talking {
            npc.talking = true;
        }
        wait_action(npc, &mut ctx);
        event_order(npc, &mut ctx);
    }
}

fn event_order(npc: &mut NpcKp1, ctx: &mut Ctx<'_>) {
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
        let index = match npc.order {
            3 => ctx.letter_idx,
            4 => ctx.heart_idx,
            _ => None,
        };
        if let Some(index) = index
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, ctx.entity);
        }
    }
}

fn wait_action(npc: &mut NpcKp1, ctx: &mut Ctx<'_>) {
    match npc.action_status {
        0 => {
            npc.set_state(1);
            npc.action_status = 1;
        }
        _ => match npc.state {
            1 => wait01(npc, ctx),
            2 => talk01(npc, ctx),
            _ => {}
        },
    }
}

fn wait01(npc: &mut NpcKp1, ctx: &mut Ctx<'_>) {
    if npc.order == 3 || npc.order == 4 || npc.order == 1 {
        return;
    }
    if npc.talking {
        npc.set_state(2);
        return;
    }
    npc.order = 2;
    npc.look_mode = if npc.has_attention { 1 } else { 3 };
    let _ = ctx;
}

fn talk01(npc: &mut NpcKp1, ctx: &mut Ctx<'_>) {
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
            if npc.next_msg_status(ctx.stories, 0) {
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
            let previous = npc.previous_state;
            npc.set_state(previous);
            npc.talking = false;
            npc.action_result = false;
        }
        _ => {}
    }
}
