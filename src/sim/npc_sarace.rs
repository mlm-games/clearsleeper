//! `daNpc_Sarace_c` (`tww/src/d/actor/d_a_npc_sarace.cpp`): Loot the Sailor,
//! the boat-course host.
//!
//! Ported: the message chain (`next_msgStatus` `:201-259`, `getMsg` `:260-285`)
//! over the `0x2808`/`0x2810`/`0x2820`/`0x2840` bits and the `0xAAFF` race
//! register, the rupee toll and the sail hand-over, the attention test
//! (`chkAttention` `:156-173`), the two orderings and their demo
//! (`eventOrder` `:174-185`, `checkOrder` `:186-200`), the wait and talk states
//! (`wait01` `:378-386`, `talk01` `:387-422`, `wait_action` `:432-453`,
//! `dummy_action` `:423-431`), the demo end (`event_endCheck_action` `:454-474`)
//! and the create-time arrival branch (`CreateInit` `:302-338`).
//!
//! Dropped, each needing a system the port lacks: the body and head models, the
//! texture pattern and shadow; the joint look-at; the event camera
//! `SARACE_EXPCAM` and the barrel reveal it drives (the two `Ktarur` children are
//! created as plain actors, without the `m475` flag the camera would set); the
//! next-stage hand-off's sail swap into the item wheel; and the sounds.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::StoryBits;
use super::goal_flag::SaraceShip;
use super::intent::DoIntent;
use super::pickup::Rupees;
use super::player::Player;
use super::walk;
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

pub const SARACE_ACTORS: [&str; 1] = ["Sarace"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
const DEMO_EVENT: &str = "SARACE_EXPCAM";
/// The select row that pays the thirty-rupee toll (`:228-241`).
const TOLL_SELECT: u8 = 1;
const TOLL_RUPEES: u32 = 30;
/// The attention box (`:62-66`).
const ATTENTION_DIST: f32 = 400.0;
const ATTENTION_ANGLE: i16 = 0x4000;
/// The extra room an already-noticed player keeps (`:166-169`).
const ATTENTION_DIST_HOLD: f32 = 40.0;
const ATTENTION_ANGLE_HOLD: i16 = 0x71C;
/// The two barrels the demo reveals (`:400-401`).
const BARREL_POS: [Vec3; 2] = [
    Vec3::new(175875.0, 50.0, 276520.0),
    Vec3::new(176030.0, 50.0, 278884.0),
];

const EV_2808: u16 = 0x2808;
const EV_2810: u16 = 0x2810;
const EV_2820: u16 = 0x2820;
const EV_2840: u16 = 0x2840;
const EV_AAFF: u16 = 0xAAFF;
const RACE_REGISTER_MAX: u8 = 12;

const ST_WAIT: i8 = 1;
const ST_TALK: i8 = 2;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcSarace {
    pub entered: bool,
    pub state: i8,
    pub previous_state: i8,
    pub action_status: i8,
    /// `mEventOrder`.
    pub order: i8,
    pub next_msg: u32,
    pub curr_msg: u32,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub has_attention: bool,
    pub talking: bool,
    pub do_held: bool,
    pub look_mode: i8,
    pub initial_angle: i16,
    pub eye_pos: Vec3,
    pub attention_pos: Vec3,
    /// The message whose payout already ran, so the race reward is paid once.
    pub paid_msg: u32,
    /// The `SARACE_EXPCAM` index and the two barrel children the talk creates.
    pub demo_index: Option<usize>,
    pub barrels: [Option<Entity>; 2],
    pub arrived: bool,
}

impl NpcSarace {
    pub fn spawn() -> Self {
        Self {
            entered: false,
            state: ST_WAIT,
            previous_state: ST_WAIT,
            action_status: 0,
            order: 0,
            next_msg: 0,
            curr_msg: 0xFFFF_FFFF,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            has_attention: false,
            talking: false,
            do_held: false,
            look_mode: 0,
            initial_angle: 0,
            eye_pos: Vec3::ZERO,
            attention_pos: Vec3::ZERO,
            paid_msg: 0,
            demo_index: None,
            barrels: [None, None],
            arrived: false,
        }
    }

    fn set_state(&mut self, state: i8) {
        self.previous_state = self.state;
        self.state = state;
        self.order = 0;
    }

    /// `getMsg` (`:260-285`): the arrival line, then the two opening lines.
    fn get_msg(
        &mut self,
        stories: &mut StoryBits,
        race: &mut SaraceShip,
        counters: &mut Counters,
    ) -> u32 {
        if self.next_msg != 0 {
            if self.next_msg == 0xFB4 {
                if race.race_result == 1 {
                    self.next_msg = 0xFB7;
                } else if race.race_result == 3 {
                    self.next_msg = 0xFB1;
                } else {
                    counters.message_count = race.race_rupee;
                }
            }
            let result = self.next_msg;
            self.next_msg = 0;
            return result;
        }
        if !stories.test(EV_2810) {
            stories.set(EV_2810);
            return 0xFA1;
        }
        if !stories.test(EV_2840) { 0xFA1 } else { 0xFA2 }
    }

    /// `next_msgStatus` (`:201-259`), answering `true` while the chain goes on.
    fn next_msg_status(
        &mut self,
        stories: &mut StoryBits,
        rupees: &mut Rupees,
        select: u8,
    ) -> bool {
        match self.curr_msg {
            0xFA1 | 0xFA2 | 0xFA5 | 0xFA7 | 0xFB1 | 0xFB2 | 0xFB4 | 0xFB5 | 0xFB7 => {
                self.curr_msg += 1;
            }
            0xFB8 => self.curr_msg = 0xFB3,
            0xFB3 => self.curr_msg = 0xFA3,
            0xFA3 => {
                if select == 0 {
                    self.curr_msg = 0xFA4;
                } else if select == TOLL_SELECT {
                    if rupees.count < TOLL_RUPEES {
                        self.curr_msg = 0xFAF;
                    } else {
                        rupees.count -= TOLL_RUPEES;
                        stories.clear(EV_2820);
                        self.curr_msg = 0xFB0;
                    }
                } else if !stories.test(EV_2808) {
                    stories.set(EV_2808);
                    self.curr_msg = 0xFAD;
                } else {
                    self.curr_msg = 0xFAE;
                }
            }
            0xFA8 => {
                self.curr_msg = if stories.test(EV_2820) { 0xFAA } else { 0xFA9 };
            }
            0xFAA => self.curr_msg = 0xFA9,
            0xFA9 => self.curr_msg = 0xFA3,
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

    /// `dComIfGp_checkMesgSendButton` (`d_com_inf_game.h:2865-2867`): the send
    /// count of the current message, `m116a`, reset when the message opens and
    /// bumped on every send (`msgbox1.rs:2318`, `:2813`).
    pub fn send_count(&self) -> u8 {
        self.one.m116a
    }

    /// The select row the player picked, read the way the chain does (`:225`).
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
    pub demo_accept: bool,
    pub demo_index: Option<usize>,
    pub stories: &'a mut StoryBits,
    pub race: &'a mut SaraceShip,
    pub rupees: &'a mut Rupees,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub counters: &'a mut Counters,
    pub text: &'a mut Text<'a>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub stories: ResMut<'w, StoryBits>,
    pub race: ResMut<'w, SaraceShip>,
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

pub fn control(
    mut world: Env,
    mut msg: Msg,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    do_intent: Res<DoIntent>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcSarace), Without<Player>>,
    mut commands: Commands,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
    let demo_index = list.event_index(DEMO_EVENT);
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
            npc.eye_pos = actor.pos;
            npc.attention_pos = actor.pos;
            // `CreateInit` (`:302-338`): the doorway arrival arms the race line.
            if actor.pos.z <= -7000.0 {
                npc.arrived = true;
                npc.order = 1;
                npc.next_msg = 0xFB4;
            }
        }
        let pressed = do_intent.0 && !npc.do_held;
        npc.do_held = do_intent.0;
        npc.has_attention = attention(player.pos, actor.pos, actor.angle[1], npc.has_attention);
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
            demo_index,
            stories: &mut world.stories,
            race: &mut world.race,
            rupees: &mut world.rupees,
            list: &list,
            active: &mut active,
            counters: &mut world.counters,
            text: &mut text,
        };
        if pressed && npc.has_attention && !npc.talking {
            npc.talking = true;
        }
        wait_action(npc, &mut ctx);
        event_order(npc, &mut ctx);
        if npc.barrels[0].is_none() && npc.order == 3 {
            spawn_barrels(npc, &mut commands);
        }
    }
}

fn spawn_barrels(npc: &mut NpcSarace, commands: &mut Commands) {
    // `:400-401`: `make_prm(Type_01_e, 1, true, false, Texture_00_e)` for the
    // horizontal barrel and `Type_00_e` for the vertical one.
    let prms = [
        super::coming::Coming::make_prm(1, 1, true, 0),
        super::coming::Coming::make_prm(0, 1, true, 0),
    ];
    for slot in 0..2 {
        let parameters = prms[slot];
        npc.barrels[slot] = Some(
            commands
                .spawn((
                    Actor {
                        name: "Ktarur".to_owned(),
                        parameters,
                        pos: BARREL_POS[slot],
                        ..Default::default()
                    },
                    super::buoybarrel::BuoyBarrel::spawn(parameters, BARREL_POS[slot]),
                ))
                .id(),
        );
    }
}

/// `chkAttention` (`:156-173`).
fn attention(player: Vec3, pos: Vec3, angle: i16, held: bool) -> bool {
    let dx = player.x - pos.x;
    let dz = player.z - pos.z;
    let distance = (dx * dx + dz * dz).sqrt();
    let mut max_dist = ATTENTION_DIST;
    let mut max_angle = ATTENTION_ANGLE;
    if held {
        max_dist += ATTENTION_DIST_HOLD;
        max_angle = max_angle.wrapping_add(ATTENTION_ANGLE_HOLD);
    }
    let target = walk::to_s16(dx.atan2(dz));
    let diff = target.wrapping_sub(angle).unsigned_abs();
    i32::from(diff) < i32::from(max_angle) && distance < max_dist
}

fn wait_action(npc: &mut NpcSarace, ctx: &mut Ctx<'_>) {
    match npc.action_status {
        0 => {
            npc.set_state(ST_WAIT);
            npc.action_status = 1;
        }
        _ => match npc.state {
            ST_WAIT => wait01(npc, ctx),
            ST_TALK => talk01(npc, ctx),
            _ => {}
        },
    }
}

/// `wait01` (`:378-386`).
fn wait01(npc: &mut NpcSarace, ctx: &mut Ctx<'_>) {
    if npc.order == 3 {
        return;
    }
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    if npc.order == 0 {
        npc.order = 2;
    }
    npc.look_mode = if npc.has_attention { 1 } else { 3 };
    let _ = ctx;
}

/// `talk01` (`:387-422`): the chain runs, then the three endings split.
fn talk01(npc: &mut NpcSarace, ctx: &mut Ctx<'_>) {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(ctx.stories, ctx.race, ctx.counters);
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
            // `:416-421`: the race reward line pays out on the send button.
            if npc.curr_msg == 0xFB6 && ctx.text.send_count() > 0 && npc.paid_msg != 0xFB6 {
                npc.paid_msg = 0xFB6;
                ctx.rupees.count += ctx.race.race_rupee.max(0) as u32;
                let previous = ctx.stories.reg(EV_AAFF);
                let count = if previous + 1 > RACE_REGISTER_MAX {
                    RACE_REGISTER_MAX
                } else {
                    previous + 1
                };
                ctx.stories.set_reg(EV_AAFF, count);
                if previous != count {
                    ctx.stories.set(EV_2820);
                }
            }
            let select = ctx.text.select();
            if npc.next_msg_status(ctx.stories, ctx.rupees, select) {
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
            match npc.curr_msg {
                0xFA4 => {
                    // `:396-406`: the camera cut, then the two barrels.
                    if let Some(index) = ctx.demo_index
                        && ctx.active.stage_of(index).is_none()
                    {
                        ctx.active.order(ctx.list, index, ctx.entity);
                    }
                    npc.order = 3;
                }
                0xFB0 => {
                    // `:407-415`: the fare paid, the stage hands off to the sea.
                    ctx.stories.set(EV_2840);
                    npc.order = 0;
                }
                _ => {
                    ctx.race.race_result = 0;
                    ctx.race.race_rupee = 0;
                }
            }
            let previous = npc.previous_state;
            npc.set_state(previous);
            npc.talking = false;
        }
        _ => {}
    }
}

/// `checkOrder` (`:186-200`), the demo end included.
fn check_order(npc: &mut NpcSarace, ctx: &mut Ctx<'_>) {
    if ctx.demo_accept {
        if npc.order == 3 {
            npc.order = 0;
            event_end(npc, ctx);
        }
    } else if npc.talking && (npc.order == 1 || npc.order == 2) {
        npc.order = 0;
    }
}

/// `event_endCheck_action` (`:454-474`).
fn event_end(npc: &mut NpcSarace, ctx: &mut Ctx<'_>) {
    let Some(index) = ctx.demo_index else {
        return;
    };
    if ctx.active.end_check(index) {
        npc.next_msg = 0xFA7;
        ctx.active.end(index);
        npc.order = 1;
        npc.action_status = 0;
    }
}

fn event_order(npc: &mut NpcSarace, ctx: &mut Ctx<'_>) {
    match npc.order {
        3 => {
            if let Some(index) = ctx.demo_index
                && ctx.active.stage_of(index).is_none()
                && !ctx.demo_accept
            {
                ctx.active.order(ctx.list, index, ctx.entity);
            }
        }
        1 | 2 => {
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
        _ => {}
    }
    check_order(npc, ctx);
}
