//! `daNpc_Bms1_c` (`tww/src/d/actor/d_a_npc_bms1.cpp`): Bomb-Master Cannon,
//! the Windfall bomb-shop keeper, one class for `Bms1` and `Bms2`.
//!
//! Ported: the message choice (`getMsg` `:497-514`) and chain
//! (`next_msgStatus` `:398-496`) over the `0xA02` story bit, the selection rows
//! and the buy prompt with the real `dShop_BoughtErrorStatus` check, the rupee
//! charge and the `checkItemGet` split; the two-state talk loop
//! (`wait01` `:707-717`, `talk01` `:718-740`, `wait_action` `:757-789`); and
//! the create-time rows (`CreateInit` `:608-662`).
//!
//! The shop's three bomb rows are the port's [`shop::SET_BMSHOP`], added from
//! `d_shop.cpp`'s own `bmshop1`/`bmshop2` tables, and the purchase check is the
//! same `bought_error_status` the Beedle shop already uses.
//!
//! Dropped, each needing a system the port lacks: the model, head and hair
//! animation and the shadow; the shop camera and cursor; the item actors the
//! shop creates; the `BMS_LAND_DEMO` and `BMS_GET_DEMO` cuts; the message
//! cancel button (`dComIfGp_checkMesgCancelButton`, no port counterpart); the
//! present-item hand-off; the attention judge, replaced by the shared cone;
//! and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{Collect, StoryBits};
use super::intent::{DoIntent, PadButtons};
use super::inventory::Equipped;
use super::pickup::Rupees;
use super::player::Player;
use super::shop;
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

pub const BMS1_ACTORS: [&str; 2] = ["Bms1", "Bms2"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

const ST_WAIT: i8 = 1;
const ST_TALK: i8 = 2;

const EV_A02: u16 = 0x0A02;

/// What one step of the message chain does (`fopMsgStts_MSG_*`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    Next(u32),
    /// Status 14: the line stays open, waiting for a button.
    Stay,
    End,
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcBms1 {
    pub entered: bool,
    pub state: i8,
    pub previous_state: i8,
    pub action_state: i8,
    pub order: i8,
    pub talking: bool,
    pub has_attention: bool,
    /// `mOverrideMsgNo`.
    pub override_msg_no: u32,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub item_no: u8,
    pub do_held: bool,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
}

impl NpcBms1 {
    pub fn spawn(actor: &Actor) -> Self {
        Self {
            entered: false,
            state: ST_WAIT,
            previous_state: ST_WAIT,
            action_state: 0,
            order: 0,
            talking: false,
            has_attention: false,
            override_msg_no: 0,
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

    /// `getMsg` (`:497-514`).
    fn get_msg(&mut self, stories: &StoryBits) -> u32 {
        if self.override_msg_no != 0 {
            let msg = self.override_msg_no;
            self.override_msg_no = 0;
            return msg;
        }
        if !stories.test(EV_A02) {
            0x2775
        } else {
            0x2782
        }
    }

    /// `next_msgStatus` (`:398-496`).
    fn next_msg_status(
        &mut self,
        stories: &mut StoryBits,
        select: u8,
        send_b: bool,
        text: &mut Text<'_>,
        rupees: &mut Rupees,
        equipped: &Equipped,
        collect: &Collect,
    ) -> Step {
        match self.curr_msg {
            0x2775 | 0x2777 | 0x2780 | 0x2782 => Step::Next(self.curr_msg + 1),
            0x2784 => Step::Next(0x2786),
            0x2776 | 0x2783 => {
                if !send_b {
                    return Step::Stay;
                }
                Step::Next(if self.curr_msg == 0x2776 {
                    0x2779
                } else {
                    0x2787
                })
            }
            0x277A | 0x277B | 0x277C => {
                if send_b {
                    Step::Next(0x2779)
                } else {
                    Step::Next(self.curr_msg + 3)
                }
            }
            0x2788 | 0x2789 | 0x278A => {
                if send_b {
                    Step::Next(0x2787)
                } else {
                    Step::Next(self.curr_msg + 3)
                }
            }
            0x2778 | 0x2781 => Step::Next(0x2776),
            0x2786 | 0x278E | 0x278F => Step::Next(0x2783),
            0x277D | 0x277E | 0x277F => {
                if select == 0 {
                    Step::Next(0x2780)
                } else {
                    Step::Next(self.curr_msg.wrapping_sub(3))
                }
            }
            0x278B | 0x278C | 0x278D => {
                if select != 0 {
                    return Step::Next(self.curr_msg.wrapping_sub(3));
                }
                // The row names the item: 0x278B..0x278D are the buy prompts
                // of the three bomb packs (`d_shop.cpp:239-261`).
                let index = (self.curr_msg - 0x278B) as usize;
                let Some(entry) = shop::SET_BMSHOP.get(index) else {
                    return Step::End;
                };
                let price = text.message_rupee();
                let status =
                    shop::bought_error_status(entry, price, rupees.count, equipped, collect);
                if status & shop::BUY_RUPEES != 0 {
                    return Step::Next(0x278E);
                }
                if status & shop::BUY_MAXIMUM != 0 {
                    return Step::Next(0x278F);
                }
                rupees.count = rupees.count.saturating_sub(i32::from(price).max(0) as u32);
                self.item_no = entry.item.item;
                if !shop::item_get_ok(self.item_no) {
                    self.order = 3;
                    return Step::End;
                }
                Step::Next(0x2790)
            }
            0x2790 => {
                let _ = stories;
                Step::Next(0x2783)
            }
            _ => Step::End,
        }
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

    /// `dComIfGp_getMessageRupee` (`d_com_inf_game.h`).
    pub fn message_rupee(&self) -> i16 {
        self.info.message_rupee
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
    pub demo_accept: bool,
    pub stories: &'a mut StoryBits,
    pub collect: &'a Collect,
    pub equipped: &'a Equipped,
    pub rupees: &'a mut Rupees,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub text: &'a mut Text<'a>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub stories: ResMut<'w, StoryBits>,
    pub collect: Res<'w, Collect>,
    pub equipped: Res<'w, Equipped>,
    pub rupees: ResMut<'w, Rupees>,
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
    pad: Res<PadButtons>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcBms1), Without<Player>>,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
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
            demo_accept,
            stories: &mut world.stories,
            collect: &world.collect,
            equipped: &world.equipped,
            rupees: &mut world.rupees,
            list: &list,
            active: &mut active,
            text: &mut text,
        };
        wait_action(npc, pad.trig.b, &mut ctx);
    }
}

fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

/// `wait_action` (`:757-789`).
fn wait_action(npc: &mut NpcBms1, send_b: bool, ctx: &mut Ctx<'_>) {
    if npc.action_state == 0 {
        npc.state = ST_WAIT;
        npc.action_state = 1;
        return;
    }
    if npc.action_state == -1 {
        return;
    }
    match npc.state {
        ST_WAIT => {
            if npc.talking {
                npc.previous_state = npc.state;
                npc.state = ST_TALK;
            } else if npc.has_attention {
                npc.order = 2;
            }
        }
        ST_TALK => talk_1(npc, send_b, ctx),
        _ => {}
    }
}

/// `talk01` (`:718-740`) and the box rows of `normal_talk` (`:531-553`).
fn talk_1(npc: &mut NpcBms1, send_b: bool, ctx: &mut Ctx<'_>) {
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
            let select = ctx.text.select();
            let step = npc.next_msg_status(
                ctx.stories,
                select,
                send_b,
                ctx.text,
                ctx.rupees,
                ctx.equipped,
                ctx.collect,
            );
            match step {
                Step::Next(msg) => {
                    ctx.text.set_status(STATUS_MSG_CONTINUES);
                    npc.curr_msg = msg;
                    npc.msg_id = ctx.text.message_set(msg, npc.eye_pos);
                    npc.msg_bound = false;
                }
                Step::Stay => {}
                Step::End => ctx.text.set_status(STATUS_MSG_ENDS),
            }
        }
        Some(STATUS_BOX_CLOSED) => {
            ctx.text.set_status(STATUS_MSG_DESTROYED);
            npc.msg_id = NO_MSG_ID;
            npc.talking = false;
            npc.state = npc.previous_state;
        }
        _ => {}
    }
}
