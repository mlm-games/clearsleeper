//! `daNpc_Zk1_c` (`tww/src/d/actor/d_a_npc_zk1.cpp`): the Rito Chieftain.
//!
//! Ported: the create gate on symbol bit 1 (`init_ZK1_0` `:86-96`), the two
//! remembered event bits (`:90-91`), the message choice (`getMsg_ZK1_0`
//! `:298-309`) and chain (`next_msgStatus` `:278-297`), the two-state machine
//! (`setStt` `:501-518`, `wait_1` `:519-548`, `talk_1` `:549-571`,
//! `wait_action1` `:572-590`), the per-message event bits at the box's end
//! (`:558-563`), the attention cone (`dNpc_chkAttn` `d_npc.cpp:936-950`) and
//! the ordering (`eventOrder` `:319-329`, `checkOrder` `:330-343`).
//!
//! Dropped, each needing a system the port lacks: the model, face textures and
//! shadows; the joint look-at; the collision cylinder; the demo cuts; and every
//! sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::daynight::DayNight;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{Collect, StoryBits};
use super::intent::DoIntent;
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

pub const ZK1_ACTORS: [&str; 1] = ["Zk1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

const ST_WAIT: i8 = 1;
const ST_TALK: i8 = 2;

const EV_1802: u16 = 0x1802;
const EV_1C01: u16 = 0x1C01;
const EV_1A80: u16 = 0x1A80;
const EV_1D80: u16 = 0x1D80;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcZk1 {
    pub entered: bool,
    pub refused: bool,
    pub state: i8,
    pub previous_state: i8,
    pub action_state: i8,
    pub order: i8,
    pub talking: bool,
    pub has_attention: bool,
    pub update_eye: bool,
    pub look_mode: i8,
    pub look_timer: i16,
    pub return_angle: bool,
    pub no_turn: bool,
    /// The two bits sampled at create, `mHadEvent1802`/`mHadEvent1C01`.
    pub had_event_1802: bool,
    pub had_event_1c01: bool,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub item_no: u8,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
    pub do_held: bool,
    pub seed: u32,
}

impl NpcZk1 {
    pub fn spawn(actor: &Actor) -> Self {
        Self {
            entered: false,
            refused: false,
            state: ST_WAIT,
            previous_state: ST_WAIT,
            action_state: 0,
            order: 0,
            talking: false,
            has_attention: false,
            update_eye: false,
            look_mode: 0,
            look_timer: 0,
            return_angle: true,
            no_turn: false,
            had_event_1802: false,
            had_event_1c01: false,
            msg_id: NO_MSG_ID,
            curr_msg: 0xFFFF_FFFF,
            msg_bound: false,
            item_no: 0xFF,
            initial_angle: actor.angle[1],
            initial_pos: actor.pos,
            eye_pos: actor.pos,
            do_held: false,
            seed: (actor.pos.x.to_bits() ^ actor.pos.z.to_bits()) | 1,
        }
    }

    fn rnd_range(&mut self, low: i16, high: i16) -> i16 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let unit = ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0;
        low + ((high - low) as f32 * unit) as i16
    }

    fn set_state(&mut self, state: i8) {
        let previous = self.state;
        self.state = state;
        match state {
            ST_WAIT => self.order = 0,
            ST_TALK => {
                self.order = 0;
                self.previous_state = previous;
            }
            _ => {}
        }
    }

    /// `getMsg_ZK1_0` (`:298-309`).
    fn get_msg(&self, stories: &StoryBits) -> u32 {
        if !stories.test(EV_1A80) {
            return if stories.test(EV_1802) {
                0x17A7
            } else {
                0x17A2
            };
        }
        if !self.had_event_1802 {
            return if stories.test(EV_1802) {
                0x17AC
            } else {
                0x17A8
            };
        }
        if !self.had_event_1c01 {
            return if stories.test(EV_1C01) {
                0x17B0
            } else {
                0x17AD
            };
        }
        if stories.test(EV_1D80) {
            0x17B2
        } else {
            0x17B1
        }
    }

    /// `next_msgStatus` (`:278-297`).
    fn next_msg_status(&mut self, day: bool) -> bool {
        match self.curr_msg {
            0x17A2 => self.curr_msg = 0x17A3,
            0x17A3 => self.curr_msg = 0x17A4,
            0x17A4 => self.curr_msg = 0x17A5,
            0x17A5 => self.curr_msg = 0x17A6,
            0x17A8 => self.curr_msg = 0x17A9,
            0x17A9 => self.curr_msg = 0x17AA,
            0x17AA => self.curr_msg = 0x17AB,
            0x17AD => self.curr_msg = if !day { 0x17AF } else { 0x17AE },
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

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub stories: ResMut<'w, StoryBits>,
    pub collect: Res<'w, Collect>,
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

pub fn control(
    mut world: Env,
    mut msg: Msg,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    do_intent: Res<DoIntent>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcZk1), Without<Player>>,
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
            // `init_ZK1_0` (`:86-96`): the symbol gates the actor.
            if world.collect.symbol & (1 << 1) != 0 {
                npc.had_event_1802 = world.stories.test(EV_1802);
                npc.had_event_1c01 = world.stories.test(EV_1C01);
            } else {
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
        wait_action(npc, actor, day, &mut world.stories, &mut text);
        event_order(npc, &list, &mut active, entity, demo_accept);
    }
}

/// `chkAttention` (`:412-418`) through the port's shared cone.
fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

/// `wait_action1` (`:572-590`).
fn wait_action(
    npc: &mut NpcZk1,
    actor: &mut Actor,
    day: bool,
    stories: &mut StoryBits,
    text: &mut Text<'_>,
) {
    if npc.action_state == 0 {
        npc.set_state(ST_WAIT);
        npc.return_angle = true;
        npc.action_state = 1;
        return;
    }
    if npc.action_state == 9 {
        return;
    }
    match npc.state {
        ST_WAIT => wait_1(npc, actor),
        ST_TALK => talk_1(npc, day, stories, text),
        _ => {}
    }
}

/// `wait_1` (`:519-548`).
fn wait_1(npc: &mut NpcZk1, actor: &mut Actor) {
    let mut angle = 0;
    if npc.return_angle {
        actor.angle[1] =
            super::walk::add_calc_angle_s(actor.angle[1], npc.initial_angle, 4, 0x800, 0x80);
        angle = npc.initial_angle.wrapping_sub(actor.angle[1]);
    }
    if npc.talking {
        npc.set_state(ST_TALK);
        npc.look_mode = 1;
        npc.no_turn = false;
        npc.return_angle = false;
        return;
    }
    npc.order = 2;
    npc.look_mode = 0;
    npc.no_turn = true;
    if angle == 0 {
        if npc.has_attention {
            npc.look_timer = npc.rnd_range(15, 30);
        }
        if calc_timer(&mut npc.look_timer) != 0 {
            npc.look_mode = 1;
        }
        npc.return_angle = true;
    }
}

/// `talk_1` (`:549-571`): the box runs, then the message's own event bits.
fn talk_1(npc: &mut NpcZk1, day: bool, stories: &mut StoryBits, text: &mut Text<'_>) {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(stories);
        npc.curr_msg = msg;
        npc.msg_id = text.message_set(msg, npc.eye_pos);
        npc.msg_bound = false;
        return;
    }
    if !npc.msg_bound {
        npc.msg_bound = text.bound();
        return;
    }
    match text.status() {
        Some(STATUS_MSG_DISPLAYED) => {
            if npc.next_msg_status(day) {
                text.set_status(STATUS_MSG_CONTINUES);
                let msg = npc.curr_msg;
                npc.msg_id = text.message_set(msg, npc.eye_pos);
                npc.msg_bound = false;
            } else {
                text.set_status(STATUS_MSG_ENDS);
            }
        }
        Some(STATUS_BOX_CLOSED) => {
            text.set_status(STATUS_MSG_DESTROYED);
            npc.msg_id = NO_MSG_ID;
            // `:558-563`: each finished line sets its own bit.
            match npc.curr_msg {
                0x17A6 | 0x17AB => stories.set(EV_1802),
                0x17AE | 0x17AF => stories.set(EV_1C01),
                0x17B1 => stories.set(EV_1D80),
                _ => {}
            }
            npc.item_no = 0xFF;
            npc.talking = false;
            npc.look_timer = npc.rnd_range(15, 30);
            let previous = npc.previous_state;
            npc.set_state(previous);
        }
        _ => {}
    }
}

/// `cLib_calcTimer` for the `s16` look timer.
fn calc_timer(timer: &mut i16) -> i16 {
    let old = *timer;
    if old != 0 {
        *timer = old - 1;
    }
    old
}

/// `eventOrder`/`checkOrder` (`:319-343`).
fn event_order(
    npc: &mut NpcZk1,
    list: &EventList,
    active: &mut ActiveEvent,
    entity: Entity,
    demo_accept: bool,
) {
    if npc.order == 1 || npc.order == 2 {
        if npc.order == 1
            && let Some(index) = list
                .events
                .iter()
                .position(|event| event.name.starts_with("TALK"))
            && active.stage_of(index).is_none()
        {
            active.order(list, index, entity);
        }
    }
    if demo_accept {
        if npc.order >= 3 {
            npc.order = 0;
        }
        return;
    }
    if npc.talking && (npc.order == 1 || npc.order == 2) {
        npc.order = 0;
    }
}
