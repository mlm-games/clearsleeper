//! `daNpc_Kg1_c` (`tww/src/d/actor/d_a_npc_kg1.cpp`): Salvatore, the Sploosh
//! Kaboom host.
//!
//! Ported: the twelve-mode game flow (`wait_action` `:310-560`), the message
//! chain (`getMsg` `:505-525`, `next_msgStatus` `:526-590`) over the win and
//! record registers, the event ordering across the three event indices
//! (`eventOrder`/`checkOrder` `:265-295`), the attention test (`chkAttention`
//! `:187-200`) and the talk gating.
//!
//! Dropped, each needing a system the port lacks: the model, plate and 2D
//! displays; the prize present actors (`fopAcM_createItemForPresentDemo` at
//! `:388`, `:437`) and the event item partner they hand to; the minigame camera
//! (`kg1_talk_camera` `:297-306`); shadows, btp blink and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::StoryBits;
use super::intent::DoIntent;
use super::mgboard::MgBoard;
use super::player::Player;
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

pub const KG1_ACTORS: [&str; 1] = ["Kg1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
pub const EVENT_NAMES: [&str; 3] = ["MINIGAME_START", "MINIGAME_END", "KAISEN_GETITEM"];
/// The registers the minigame keeps: best score and the clears.
const BEST_SCORE_REG: u16 = 0xBEFF;
const CLEARS_REG: u16 = 0xFF07;
const PRIZE_REG: u16 = 0xFE07;
const EV_0E04: u16 = 0x0E04;
const EV_2540: u16 = 0x2540;

const ORDER_NONE: i8 = 0;
const ORDER_TALK: i8 = 1;
const ORDER_WAIT: i8 = 2;
const ORDER_START: i8 = 3;
const ORDER_END: i8 = 4;
const ORDER_ITEM: i8 = 5;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcKg1 {
    pub entered: bool,
    /// `mWaitMode` (`:780`): the flow's step.
    pub wait_mode: i32,
    pub met: bool,
    pub explained: bool,
    pub start_game: bool,
    pub did_clear_game: bool,
    pub game_end: bool,
    pub prize_given: bool,
    pub record_prize_given: bool,
    pub new_record: bool,
    pub game_board_score: u8,
    pub end_game_timer: u8,
    pub m778: u8,
    pub m779: u8,
    /// `m732`: the event order the NPC asks for.
    pub order: i8,
    /// `m730`: a talk is open.
    pub talking: bool,
    /// `m751`: the minigame camera.
    pub cam: bool,
    pub do_held: bool,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub curr_msg: u32,
    /// `m74D`: the animation the message attributes pick.
    pub anm: i8,
    pub anm_prev: i8,
    pub eye_pos: Vec3,
    pub head_pos: Vec3,
    pub look_pos: Vec3,
    pub has_attention: bool,
    /// `dComIfGs_isTmpBit(0x101)`'s latch, which the save's temp bits own in retail.
    pub tmp_101: bool,
}

impl NpcKg1 {
    pub fn spawn() -> Self {
        Self {
            entered: false,
            wait_mode: 0,
            met: false,
            explained: false,
            start_game: false,
            did_clear_game: false,
            game_end: false,
            prize_given: false,
            record_prize_given: false,
            new_record: false,
            game_board_score: 0,
            end_game_timer: 0,
            m778: 0,
            m779: 0,
            order: ORDER_NONE,
            talking: false,
            cam: false,
            do_held: false,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            curr_msg: 0xFFFF_FFFF,
            anm: 2,
            anm_prev: 2,
            eye_pos: Vec3::ZERO,
            head_pos: Vec3::ZERO,
            look_pos: Vec3::ZERO,
            has_attention: false,
            tmp_101: false,
        }
    }

    fn clr_seq_flag(&mut self) {
        self.start_game = false;
        self.did_clear_game = false;
        self.game_end = false;
        self.prize_given = false;
        self.record_prize_given = false;
        self.new_record = false;
    }

    /// `getMsg` (`:505-525`), including the best-score and clear registers the
    /// new-record branch writes.
    fn get_msg(&mut self, stories: &mut StoryBits) -> u32 {
        if self.game_end {
            if self.did_clear_game {
                if self.prize_given && !self.record_prize_given {
                    if stories.reg(BEST_SCORE_REG) > self.game_board_score {
                        stories.set(EV_0E04);
                        stories.set_reg(BEST_SCORE_REG, self.game_board_score);
                        let count = stories.reg(CLEARS_REG);
                        if count < 3 {
                            stories.set_reg(CLEARS_REG, count + 1);
                        }
                        self.new_record = true;
                        0x1D63
                    } else {
                        0x1D64
                    }
                } else if self.prize_given && self.record_prize_given {
                    0x1D64
                } else {
                    0x1D5F
                }
            } else {
                0x1D5D
            }
        } else if !self.met {
            0x1D4D
        } else {
            0x1D4E
        }
    }

    /// `next_msgStatus` (`:526-590`).
    fn next_msg_status(&mut self, stories: &mut StoryBits, select: u8) -> bool {
        match self.curr_msg {
            0x1D4D => {
                self.curr_msg = if !stories.test(EV_0E04) {
                    0x1D52
                } else if self.tmp_101 {
                    0x1D50
                } else {
                    self.tmp_101 = true;
                    0x1D51
                };
                self.met = true;
            }
            0x1D4E | 0x1D4F | 0x1D50 | 0x1D51 => self.curr_msg = 0x1D52,
            0x1D52 | 0x1D5E => {
                self.clr_seq_flag();
                if select == 0 {
                    self.curr_msg = 0x1D55;
                } else {
                    self.curr_msg = 0x1D53;
                }
            }
            0x1D55 => {
                self.curr_msg = if !self.explained { 0x1D56 } else { 0x1D5C };
                self.start_game = true;
            }
            0x1D56 | 0x1D57 | 0x1D58 | 0x1D59 | 0x1D5D => self.curr_msg += 1,
            0x1D5A => {
                self.curr_msg = if select == 0 { 0x1D5C } else { 0x1D5B };
            }
            0x1D5B => self.curr_msg = 0x1D57,
            0x1D5F => {
                let count = stories.reg(PRIZE_REG);
                self.curr_msg = match count {
                    0 => 0x1D60,
                    1 => 0x1D61,
                    _ => 0x1D62,
                };
            }
            0x1D5C => {
                self.explained = true;
                return false;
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

    pub fn select_num(&self) -> u8 {
        match self.proc_name() {
            Some(FPC_NM_MSG) => self.one.select_num,
            _ => 0,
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

impl Ctx<'_> {
    /// `dComIfGp_event_reset()` as the sibling NPC ports express it.
    fn reset_event(&mut self) {
        self.text.info.event_mode = crate::text::msgproc::DA_EVT_MODE_NONE;
    }
}

pub struct Ctx<'a> {
    pub entity: Entity,
    pub demo_accept: bool,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub event_idx: &'a [Option<usize>; 3],
    pub board: &'a mut MgBoard,
    pub stories: &'a mut StoryBits,
    pub text: &'a mut Text<'a>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub stories: ResMut<'w, StoryBits>,
    pub archive: Option<Res<'w, MsgArchives>>,
    pub board: ResMut<'w, MgBoard>,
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
    mut npcs: Query<(Entity, &mut Actor, &mut NpcKg1), Without<Player>>,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
    let event_idx: [Option<usize>; 3] =
        std::array::from_fn(|index| list.event_index(EVENT_NAMES[index]));
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    let clear_count = world.text_flags.clear_count;
    let archive = world.archive.as_deref().map(|held| held as &dyn MsgArchive);
    for (entity, mut actor, mut kg1) in &mut npcs {
        let kg1 = &mut *kg1;
        let actor = &mut *actor;
        if !kg1.entered {
            kg1.entered = true;
            kg1.eye_pos = actor.pos;
            kg1.wait_mode = 0;
            kg1.order = ORDER_NONE;
        }
        let pressed = do_intent.0 && !kg1.do_held;
        kg1.do_held = do_intent.0;
        kg1.has_attention = (player.pos - actor.pos).length() < 400.0;
        if pressed && kg1.has_attention && !kg1.talking {
            kg1.talking = true;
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
            demo_accept,
            list: &list,
            active: &mut active,
            event_idx: &event_idx,
            board: &mut world.board,
            stories: &mut world.stories,
            text: &mut text,
        };
        wait_action(kg1, &mut ctx);
        event_order(kg1, &mut ctx);
        let _ = pressed;
    }
}

fn event_order(kg1: &mut NpcKg1, ctx: &mut Ctx<'_>) {
    let target = match kg1.order {
        ORDER_TALK | ORDER_WAIT => {
            if kg1.order == ORDER_WAIT
                && let Some(index) = ctx
                    .list
                    .events
                    .iter()
                    .position(|event| event.name.starts_with("TALK"))
                && ctx.active.stage_of(index).is_none()
            {
                ctx.active.order(ctx.list, index, ctx.entity);
            }
            return;
        }
        ORDER_START => 0,
        ORDER_END => 1,
        ORDER_ITEM => 2,
        _ => return,
    };
    if let Some(index) = ctx.event_idx.get(target).copied().flatten()
        && ctx.active.stage_of(index).is_none()
    {
        ctx.active.order(ctx.list, index, ctx.entity);
    }
}

/// One `talk(1)` frame, answering the box status when it closes.
fn talk_step(kg1: &mut NpcKg1, ctx: &mut Ctx<'_>) -> Option<u8> {
    if kg1.msg_id == NO_MSG_ID {
        let msg = kg1.get_msg(ctx.stories);
        kg1.curr_msg = msg;
        kg1.msg_id = ctx.text.message_set(msg, kg1.eye_pos);
        kg1.msg_bound = false;
        return None;
    }
    if !kg1.msg_bound {
        kg1.msg_bound = ctx.text.bound();
        return None;
    }
    match ctx.text.status() {
        Some(STATUS_MSG_DISPLAYED) => {
            let select = ctx.text.select_num();
            if kg1.next_msg_status(ctx.stories, select) {
                ctx.text.set_status(STATUS_MSG_CONTINUES);
                let msg = kg1.curr_msg;
                kg1.msg_id = ctx.text.message_set(msg, kg1.eye_pos);
                kg1.msg_bound = false;
            } else {
                ctx.text.set_status(STATUS_MSG_ENDS);
            }
            None
        }
        Some(STATUS_BOX_CLOSED) => {
            ctx.text.set_status(STATUS_MSG_DESTROYED);
            kg1.msg_id = NO_MSG_ID;
            Some(0x12)
        }
        _ => None,
    }
}

/// `wait_action` (`:310-560`): the game flow.
fn wait_action(kg1: &mut NpcKg1, ctx: &mut Ctx<'_>) {
    match kg1.wait_mode {
        0 => {
            kg1.cam = false;
            kg1.clr_seq_flag();
            kg1.order = if kg1.has_attention {
                ORDER_TALK
            } else {
                ORDER_NONE
            };
            if !kg1.talking {
                return;
            }
            kg1.wait_mode = 1;
        }
        1 => {
            if let Some(0x12) = talk_step(kg1, ctx) {
                kg1.talking = false;
                if kg1.start_game {
                    kg1.order = ORDER_START;
                    kg1.wait_mode = 2;
                    kg1.cam = false;
                } else {
                    kg1.wait_mode = 0;
                }
            }
        }
        2 => {
            ctx.board.req_start_game();
            kg1.wait_mode = 3;
            kg1.end_game_timer = 60;
        }
        3 => {
            if kg1.order == ORDER_NONE {
                kg1.game_end = ctx.board.check_end_game();
                if kg1.game_end {
                    if kg1.end_game_timer > 0 {
                        kg1.end_game_timer -= 1;
                    }
                    if kg1.end_game_timer == 0 {
                        kg1.did_clear_game = ctx.board.check_clear_game();
                        if kg1.did_clear_game {
                            kg1.game_board_score = ctx.board.get_score();
                        }
                        kg1.end_game_timer = 90;
                        kg1.m778 = 0;
                        kg1.wait_mode = 4;
                        kg1.m779 = 1;
                    }
                }
            }
        }
        4 => {
            kg1.m779 = 0;
            ctx.stories.set(EV_2540);
            ctx.board.set_force_end(true);
            kg1.wait_mode = 5;
            kg1.order = ORDER_WAIT;
            ctx.reset_event();
        }
        5 => {
            if kg1.talking {
                if let Some(0x12) = talk_step(kg1, ctx) {
                    kg1.order = ORDER_NONE;
                    kg1.talking = false;
                    if kg1.did_clear_game {
                        kg1.order = ORDER_ITEM;
                        kg1.wait_mode = 6;
                    } else if kg1.start_game {
                        kg1.order = ORDER_START;
                        kg1.wait_mode = 2;
                    } else {
                        kg1.wait_mode = 0;
                    }
                }
            }
        }
        6 => {
            if kg1.order == ORDER_NONE {
                // The prize present actor is dropped: the event item partner is not
                // in this sim (`fopAcM_createItemForPresentDemo`, `:388`).
                kg1.wait_mode = 7;
            }
        }
        7 => {
            if ctx
                .event_idx
                .get(2)
                .copied()
                .flatten()
                .is_some_and(|index| ctx.active.end_check(index))
            {
                ctx.reset_event();
                kg1.prize_given = true;
                kg1.order = ORDER_WAIT;
                kg1.wait_mode = 8;
            }
        }
        8 => {
            if kg1.talking {
                if let Some(0x12) = talk_step(kg1, ctx) {
                    kg1.talking = false;
                    kg1.order = ORDER_NONE;
                    if kg1.new_record {
                        kg1.order = ORDER_ITEM;
                        kg1.wait_mode = 9;
                    } else {
                        kg1.wait_mode = 0;
                    }
                }
            }
        }
        9 => {
            if kg1.order == ORDER_NONE {
                kg1.wait_mode = 10;
            }
        }
        10 => {
            if ctx
                .event_idx
                .get(2)
                .copied()
                .flatten()
                .is_some_and(|index| ctx.active.end_check(index))
            {
                ctx.reset_event();
                kg1.record_prize_given = true;
                kg1.order = ORDER_WAIT;
                kg1.wait_mode = 11;
            }
        }
        11 => {
            if kg1.talking {
                if let Some(0x12) = talk_step(kg1, ctx) {
                    ctx.reset_event();
                    kg1.order = ORDER_NONE;
                    kg1.talking = false;
                    kg1.wait_mode = 0;
                }
            }
        }
        _ => {}
    }
}
