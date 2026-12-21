//! `daTag_Kf1_c` (`tww/src/d/actor/d_a_tag_kf1.cpp`): the tag that watches the
//! Kutani pots and runs the payout demo when one breaks.
//!
//! Ported: the pot search and partner count (`partner_srch` `:52-77`,
//! `checkPartner` `:79-88`), the attention box (`chkAttention` `:111-119`), the
//! wait action with its order rule (`wait01` `:277-283`, `wait_action1`
//! `:284-307`), the event ordering and its start check (`eventOrder` `:89-98`,
//! `checkOrder` `:99-105`), the message chain (`next_msgStatus` `:65-82`) and
//! the payout cut (`privateCut` `:228-282`, `event_talkInit` `:97-108`,
//! `bensyoInit` `:117-123`, `event_cntTsubo` `:125-127`, `event_proc`
//! `:284-296`).
//!
//! Dropped, each needing a system the port lacks: the model, the event camera
//! and the cut's own attention/frame animation; the stage hand-off in
//! `goto_nextStage` (`:90-92`), the sim having no transition consumer for it;
//! the pot-break particles; and the actor's HIO.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::EventFlags;
use super::intent::PadButtons;
use super::pickup::Rupees;
use super::player::Player;
use super::tsubo::Tsubo;
use crate::assets::MsgArchives;
use crate::text::driver::{Counters, TextFlags};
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

pub const TAG_KF1_ACTORS: [&str; 1] = ["TagKf1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
const STAFF: &str = "TagKf1";
const EVENT: &str = "BENSYO";
/// `cut_name_tbl` (`:230`).
const CUT_NAMES: [&str; 5] = ["MES_SET", "MES_END", "TSUBO_BENSYO", "GO_NEXT", "CNT_TSUBO"];
const CUT_MES_SET: usize = 0;
const CUT_MES_END: usize = 1;
const CUT_TSUBO_BENSYO: usize = 2;
const CUT_GO_NEXT: usize = 3;
const CUT_CNT_TSUBO: usize = 4;

/// `daTsubo::Act_c::prm_chk_type_kutani` (`d_a_tsubo.h:162`).
const POT_KUTANI: u8 = 0xE;
const POT_MAX: usize = 8;
/// `l_HIO.mPrm` (`:40-41`).
const ATTENTION_DISTANCE: f32 = 150.0;
const ATTENTION_HEIGHT: f32 = 30.0;
/// The count line (`:106-107`).
const MSG_COUNT: u32 = 0x1C2D;

const ST_WAIT1: i8 = 1;
const ST_WAIT2: i8 = 2;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct TagKf1 {
    pub entered: bool,
    pub in_range: bool,
    pub broken_count: i16,
    pub rupees: u16,
    /// `mPotIds`: the Kutani pots found.
    pub pots: [Option<Entity>; POT_MAX],
    pub pot_count: i16,
    pub cut_idx: i8,
    pub order: i8,
    pub state: i8,
    pub action_state: i8,
    pub curr_msg_no: u32,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub event_index: Option<usize>,
}

impl TagKf1 {
    pub fn spawn() -> Self {
        Self {
            entered: false,
            in_range: false,
            broken_count: 0,
            rupees: 0,
            pots: [None; POT_MAX],
            pot_count: 0,
            cut_idx: -1,
            order: 0,
            state: ST_WAIT1,
            action_state: 0,
            curr_msg_no: 0,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            event_index: None,
        }
    }

    /// `partner_srch` (`:52-77`): collects the Kutani pots, refusing the event
    /// when there are none or more than eight.
    fn partner_srch(&mut self, pots: &[(Entity, u8)]) -> bool {
        self.pots = [None; POT_MAX];
        self.pot_count = 0;
        let found: Vec<Entity> = pots
            .iter()
            .filter(|(_, kind)| *kind == POT_KUTANI)
            .map(|(entity, _)| *entity)
            .take(100)
            .collect();
        if found.is_empty() || found.len() > POT_MAX {
            return false;
        }
        for (slot, entity) in found.into_iter().enumerate() {
            self.pots[slot] = Some(entity);
            self.pot_count += 1;
        }
        true
    }

    /// `checkPartner` (`:79-88`): how many of the found pots still exist.
    fn check_partner(&self, live: &[Entity]) -> i16 {
        let mut count = 0;
        for pot in self.pots.iter().flatten() {
            if live.contains(pot) {
                count += 1;
            }
        }
        count
    }

    /// `chkAttention` (`:111-119`): the full distance under the box, and the
    /// player not above it by the height row.
    fn chk_attention(&self, pos: Vec3, player: Vec3) -> bool {
        pos.distance(player) < ATTENTION_DISTANCE && player.y - pos.y < ATTENTION_HEIGHT
    }

    /// `wait01` (`:277-283`): the demo is ordered when a pot went missing
    /// inside the box.
    fn wait01(&mut self, partner: i16) {
        self.order = 0;
        if self.in_range && self.pot_count != partner {
            self.order = 3;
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
    pub player_pos: Option<Vec3>,
    pub talk_command: bool,
    pub event_run: bool,
    pub demo_accept: bool,
    pub rupees: &'a mut Rupees,
    pub counters: &'a mut Counters,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub flags: &'a mut EventFlags,
    pub text: &'a mut Text<'a>,
}

impl Ctx<'_> {
    fn end_cut(&mut self) {
        self.active.end_staff_cut(self.list, self.flags, STAFF);
    }
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub rupees: ResMut<'w, Rupees>,
    pub counters: ResMut<'w, Counters>,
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
    mut flags: ResMut<EventFlags>,
    pad: Res<PadButtons>,
    pots: Query<(Entity, &Tsubo)>,
    mut tags: Query<(Entity, &mut Actor, &mut TagKf1), Without<Player>>,
) {
    let player = msg.players.iter().next().copied();
    let player_pos = player.map(|player| player.pos);
    let event_run = msg.info.event_run_check();
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    let clear_count = world.text_flags.clear_count;
    let archive = world.archive.as_deref().map(|held| held as &dyn MsgArchive);
    let live: Vec<Entity> = pots.iter().map(|(entity, _)| entity).collect();
    let pot_kinds: Vec<(Entity, u8)> = pots
        .iter()
        .map(|(entity, pot)| (entity, pot.kind))
        .collect();
    for (entity, mut actor, mut tag) in &mut tags {
        let tag = &mut *tag;
        let talk_command = pad.trig.a && player.is_some();
        if !tag.entered {
            tag.entered = true;
            tag.event_index = list.event_index(EVENT);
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
            player_pos,
            talk_command,
            event_run,
            demo_accept,
            rupees: &mut world.rupees,
            counters: &mut world.counters,
            list: &list,
            active: &mut active,
            flags: &mut flags,
            text: &mut text,
        };
        // `_execute` (`:311-319`).
        check_order(tag, &mut ctx);
        if ctx.event_run && !ctx.talk_command {
            event_proc(tag, actor.pos, &live, &mut ctx);
        } else {
            wait_action1(tag, actor.pos, &pot_kinds, &live, &mut ctx);
        }
        event_order(tag, &mut ctx);
    }
}

/// `wait_action1` (`:284-307`): the first frame searches the pots, then the
/// attention box and the two wait states run.
fn wait_action1(
    tag: &mut TagKf1,
    pos: Vec3,
    pots: &[(Entity, u8)],
    live: &[Entity],
    ctx: &mut Ctx<'_>,
) {
    if tag.action_state == 0 {
        tag.state = ST_WAIT1;
        tag.action_state = 1;
    } else if tag.action_state != -1 {
        if tag.action_state == 1 {
            let _ = tag.partner_srch(pots);
            tag.action_state = 2;
        }
        tag.in_range = ctx
            .player_pos
            .is_some_and(|player| tag.chk_attention(pos, player));
        match tag.state {
            ST_WAIT1 => {
                let partner = tag.check_partner(live);
                tag.wait01(partner);
            }
            ST_WAIT2 => {}
            _ => {}
        }
    }
}

/// `eventOrder` (`:89-98`) and `checkOrder` (`:99-105`).
fn event_order(tag: &mut TagKf1, ctx: &mut Ctx<'_>) {
    if tag.order == 1 || tag.order == 2 {
        if tag.order == 1
            && let Some(index) = ctx
                .list
                .events
                .iter()
                .position(|event| event.name.starts_with("TALK"))
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, ctx.entity);
        }
    } else if tag.order >= 3
        && let Some(index) = tag.event_index
        && ctx.active.stage_of(index).is_none()
    {
        ctx.active.order(ctx.list, index, ctx.entity);
    }
}

fn check_order(tag: &mut TagKf1, ctx: &mut Ctx<'_>) {
    if ctx.demo_accept
        && tag.order == 3
        && let Some(index) = tag.event_index
        && ctx.active.stage_of(index) == Some(EventStage::Play)
    {
        tag.order = 0;
    }
}

/// `event_proc` (`:284-296`): the demo's cut runs the payout, then the end
/// check moves the tag to its second wait.
fn event_proc(tag: &mut TagKf1, pos: Vec3, live: &[Entity], ctx: &mut Ctx<'_>) {
    let Some(index) = tag.event_index else {
        return;
    };
    if ctx.active.end_check(index) {
        tag.state = ST_WAIT2;
        return;
    }
    private_cut(tag, pos, live, ctx);
}

/// `privateCut` (`:228-282`).
fn private_cut(tag: &mut TagKf1, pos: Vec3, live: &[Entity], ctx: &mut Ctx<'_>) {
    let Some((cut, advance)) = ctx.active.staff_cut(ctx.list, STAFF) else {
        return;
    };
    let Some(index) = CUT_NAMES
        .iter()
        .position(|name| ctx.list.cut_name(cut) == Some(*name))
    else {
        ctx.end_cut();
        return;
    };
    tag.cut_idx = index as i8;
    if advance {
        match index {
            CUT_MES_SET => {
                let slot = ctx
                    .active
                    .staff_slot_of(ctx.entity, STAFF, ctx.list)
                    .or_else(|| ctx.list.staff_of(STAFF));
                let msg_no = slot.and_then(|slot| ctx.list.number(slot, "MsgNo"));
                tag.curr_msg_no = msg_no.unwrap_or(0) as u32;
                if tag.curr_msg_no == MSG_COUNT {
                    ctx.counters.message_count = i32::from(tag.broken_count) * 10;
                }
            }
            CUT_TSUBO_BENSYO => {
                let broken = tag.broken_count.max(0) as u32;
                ctx.rupees.count = ctx.rupees.count.saturating_sub(broken * 10);
                tag.curr_msg_no = if u32::from(tag.rupees) > broken * 10 {
                    0x1C2F
                } else {
                    0x1C30
                };
            }
            CUT_GO_NEXT => {}
            CUT_CNT_TSUBO => tag.broken_count = tag.pot_count - tag.check_partner(live),
            _ => {}
        }
    }
    let done = match index {
        CUT_MES_SET | CUT_TSUBO_BENSYO => mes_set(tag, pos, ctx),
        CUT_MES_END => mes_end(tag, pos, ctx),
        _ => true,
    };
    if done {
        ctx.end_cut();
    }
}

/// `event_mesSet` (`:109-113`): opens the message and answers once the box is
/// live.
fn mes_set(tag: &mut TagKf1, pos: Vec3, ctx: &mut Ctx<'_>) -> bool {
    if tag.msg_id == NO_MSG_ID {
        tag.msg_id = ctx.text.message_set(tag.curr_msg_no, pos);
        tag.msg_bound = false;
        return false;
    }
    if !tag.msg_bound {
        tag.msg_bound = ctx.text.bound();
        return false;
    }
    true
}

/// `event_mesEnd` (`:115-117`): answers when the box closed.
fn mes_end(tag: &mut TagKf1, pos: Vec3, ctx: &mut Ctx<'_>) -> bool {
    if tag.msg_id == NO_MSG_ID {
        return false;
    }
    match ctx.text.status() {
        Some(STATUS_MSG_DISPLAYED) => {
            if next_msg_status(tag, ctx) {
                ctx.text.set_status(STATUS_MSG_CONTINUES);
                let msg = tag.curr_msg_no;
                tag.msg_id = ctx.text.message_set(msg, pos);
                tag.msg_bound = false;
            } else {
                ctx.text.set_status(STATUS_MSG_ENDS);
            }
            false
        }
        Some(STATUS_BOX_CLOSED) => {
            ctx.text.set_status(STATUS_MSG_DESTROYED);
            tag.msg_id = NO_MSG_ID;
            true
        }
        _ => false,
    }
}

/// `next_msgStatus` (`:65-82`): the two continuation lines, and `0x1C2E`
/// refreshing the purse before it ends.
fn next_msg_status(tag: &mut TagKf1, ctx: &mut Ctx<'_>) -> bool {
    match tag.curr_msg_no {
        0x1C30 => {
            tag.curr_msg_no = 0x1C35;
            true
        }
        0x1C35 => {
            tag.curr_msg_no = 0x1C31;
            true
        }
        0x1C2E => {
            tag.rupees = ctx.rupees.count.min(u32::from(u16::MAX)) as u16;
            false
        }
        _ => false,
    }
}
