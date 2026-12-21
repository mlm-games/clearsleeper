//! `daNpc_De1_c` (`tww/src/d/actor/d_a_npc_de1.cpp`): the Great Deku Tree.
//!
//! Ported: the subtype choice from symbol bit 2 (`decideType` `:527-544`), the
//! create branch on event bit `0x1801` (`createInit` `:36-61`), the message
//! choice (`getMsg` `:368-391`) with `dLib_setFirstMsg` (`d_lib.cpp:258-266`),
//! the message chain (`next_msgStatus` `:232-367`) over the selection rows and
//! the stage-boss bit, the state table (`setStt` `:208-231`), the five wait
//! states and two talk states (`wait01`..`talk02` `:687-786`), the two actions
//! (`wait_action1`/`wait_action2` `:787-833`) and the ordering (`eventOrder`
//! `:392-407`, `checkOrder` `:408-425`).
//!
//! The leaf lift the second action watches is the port's `Olift`; its height
//! row (`560`) is cited from `d_a_leaflift_static.cpp:11`. `checkEndDownLift`
//! has no decompiled body in either tree, so the settled-and-lowered state
//! stands in, noted at its use.
//!
//! Dropped, each needing a system the port lacks: the model, its joint
//! callbacks and the deformable background; the ten `Cc` partners and the
//! leaf particles; the demo centre and its camera events; the joint look-at;
//! and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{Collect, MemBits, StoryBits, TmpBits};
use super::intent::DoIntent;
use super::inventory::{self, Equipped};
use super::leaflift::Olift;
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

pub const DE1_ACTORS: [&str; 1] = ["De1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
/// `daLlift_c::m_height` (`d_a_leaflift_static.cpp:11`).
const LIFT_HEIGHT: f32 = 560.0;
/// `l_HIO.mPrm.mDemoRadius`.
const DEMO_RADIUS: f32 = 600.0;

const ST_WAIT1: i8 = 1;
const ST_TALK1: i8 = 2;
const ST_WAIT2: i8 = 3;
const ST_TALK2: i8 = 4;
const ST_LIFT_DOWN: i8 = 5;
const ST_DEMO_WAIT: i8 = 6;
const ST_CC_WAIT: i8 = 7;

const EV_1801: u16 = 0x1801;
const EV_102: u16 = 0x102;
const EV_1820: u16 = 0x1820;
const EV_1C40: u16 = 0x1C40;
const EV_1D40: u16 = 0x1D40;
const EV_3940: u16 = 0x3940;
/// `dComIfGs_onTmpBit(0x308)` at the `DE_CHUCHU` end (`:663`).
const TMP_308: u16 = 0x0308;
/// The three demo names (`:392-394`), ordered by `mOrder` 3..5.
const DEMO_NAMES: [&str; 3] = ["LIFT_UP", "DE_CHUCHU", "contact"];

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcDe1 {
    pub entered: bool,
    /// `mSubType`: 0 without symbol bit 2, 1 with it.
    pub subtype: i8,
    pub state: i8,
    pub previous_state: i8,
    pub action: i8,
    pub action_state: i8,
    pub order: i8,
    pub attention: bool,
    pub talking: bool,
    /// `mMet`.
    pub met: bool,
    pub lift: Option<Entity>,
    pub demo_center: Vec3,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub item_no: u8,
    pub do_held: bool,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
}

impl NpcDe1 {
    pub fn spawn(actor: &Actor) -> Self {
        Self {
            entered: false,
            subtype: 0,
            state: ST_WAIT1,
            previous_state: ST_WAIT1,
            action: 1,
            action_state: 0,
            order: 0,
            attention: false,
            talking: false,
            met: false,
            lift: None,
            demo_center: actor.pos,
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

    fn set_state(&mut self, state: i8) {
        let previous = self.state;
        self.state = state;
        match state {
            ST_TALK1 | ST_TALK2 => self.previous_state = previous,
            _ => {}
        }
    }

    /// `getMsg` (`:368-391`): the first-meeting helper sets its bit as it
    /// picks.
    fn get_msg(&mut self, stories: &mut StoryBits, collect: &Collect, equipped: &Equipped) -> u32 {
        match self.subtype {
            0 => {
                if inventory::check_get_item(equipped, collect, 0x1A) {
                    first_msg(stories, 0x0E40, 0x139F, 0x13A1)
                } else {
                    first_msg(stories, 0x0E80, 0x139C, 0x139D)
                }
            }
            _ => {
                if stories.test(EV_1C40) {
                    if self.met {
                        0x13AC
                    } else {
                        self.met = true;
                        0x13A8
                    }
                } else {
                    first_msg(stories, 0x1C20, 0x13A3, 0x13A7)
                }
            }
        }
    }

    /// `next_msgStatus` (`:232-367`), answering true while the chain runs.
    fn next_msg_status(&mut self, stories: &mut StoryBits, memory: &MemBits, select: u8) -> bool {
        match self.curr_msg {
            0x139D => self.curr_msg = 0x139E,
            0x139F => self.curr_msg = 0x13A0,
            0x13A1 => self.curr_msg = 0x13A2,
            0x13A3 => self.curr_msg = 0x13A4,
            0x13A4 => self.curr_msg = 0x13A5,
            0x13A5 => self.curr_msg = 0x13A6,
            0x13A8 => self.curr_msg = 0x13A9,
            0x13AC => self.curr_msg = 0x13A9,
            0x13A9 | 0x13C5 => {
                self.curr_msg = if stories.test(EV_1D40) {
                    0x13AA
                } else {
                    0x13AB
                };
            }
            0x13AA | 0x13AB => match select {
                0 => self.curr_msg = 0x13AD,
                1 => {
                    self.curr_msg = if self.curr_msg == 0x13AA {
                        0x13C7
                    } else {
                        0x13CC
                    };
                }
                _ => self.curr_msg = 0x13C6,
            },
            0x13CC => self.curr_msg = 0x13CD,
            0x13CD => self.curr_msg = 0x13CE,
            0x13CE => self.curr_msg = 0x13CF,
            0x13CF => self.curr_msg = 0x13D0,
            0x13D0 => self.curr_msg = 0x13D1,
            0x13C7 => self.curr_msg = 0x13C8,
            0x13C8 => self.curr_msg = 0x13C9,
            0x13C9 => self.curr_msg = 0x13CA,
            0x13CA => self.curr_msg = 0x13CB,
            0x13AD => match select {
                0 => {
                    self.curr_msg = if stories.test(EV_102) {
                        0x13B0
                    } else if stories.test(EV_3940) {
                        0x13AF
                    } else {
                        stories.set(EV_3940);
                        0x13AE
                    };
                }
                1 => self.curr_msg = 0x13B6,
                _ => self.curr_msg = 0x13C6,
            },
            0x13B6 => {
                self.curr_msg = if stories.test(EV_1820) {
                    if memory.is_stage_boss_enemy() {
                        0x13C2
                    } else {
                        0x13C4
                    }
                } else {
                    0x13C0
                };
            }
            0x13C0 => self.curr_msg = 0x13C1,
            0x13C2 => self.curr_msg = 0x13C3,
            0x13AE | 0x13AF | 0x13B0 | 0x13C1 | 0x13C3 | 0x13C4 => self.curr_msg = 0x13C5,
            _ => return false,
        }
        true
    }
}

/// `dLib_setFirstMsg` (`d_lib.cpp:258-266`): the first visit sets the bit and
/// shows the first line.
fn first_msg(stories: &mut StoryBits, bit: u16, first: u32, second: u32) -> u32 {
    if !stories.test(bit) {
        stories.set(bit);
        first
    } else {
        second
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

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub stories: ResMut<'w, StoryBits>,
    pub collect: Res<'w, Collect>,
    pub memory: Res<'w, MemBits>,
    pub equipped: Res<'w, Equipped>,
    pub tmp: ResMut<'w, TmpBits>,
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
    lifts: Query<(Entity, &Actor, &Olift), Without<NpcDe1>>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcDe1), Without<Player>>,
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
            npc.subtype = if world.collect.symbol & (1 << 2) != 0 {
                1
            } else {
                0
            };
            npc.initial_angle = actor.angle[1];
            npc.initial_pos = actor.pos;
            npc.eye_pos = actor.pos;
            npc.demo_center = actor.pos;
            npc.action = if npc.subtype == 1 {
                2
            } else if world.stories.test(EV_1801) {
                2
            } else {
                1
            };
            if let Some((lift, _, _)) = lifts.iter().next() {
                npc.lift = Some(lift);
            }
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
        let lift = npc.lift.and_then(|lift| {
            lifts
                .iter()
                .find(|(e, _, _)| *e == lift)
                .map(|(_, a, l)| (a.pos, l))
        });
        wait_action(
            npc,
            actor,
            player.pos,
            lift,
            &mut world.stories,
            &world.collect,
            &world.equipped,
            &world.memory,
            &mut text,
        );
        event_order(
            npc,
            &list,
            &mut active,
            entity,
            demo_accept,
            &mut world.stories,
            &mut world.tmp,
        );
    }
}

fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = super::walk::to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

#[allow(clippy::too_many_arguments)]
fn wait_action(
    npc: &mut NpcDe1,
    actor: &mut Actor,
    player: Vec3,
    lift: Option<(Vec3, &Olift)>,
    stories: &mut StoryBits,
    collect: &Collect,
    equipped: &Equipped,
    memory: &MemBits,
    text: &mut Text<'_>,
) {
    if npc.action_state == 0 {
        npc.set_state(if npc.action == 1 {
            ST_DEMO_WAIT
        } else {
            ST_WAIT1
        });
        npc.action_state = 1;
        return;
    }
    if npc.action_state == -1 {
        return;
    }
    if npc.action == 1 {
        match npc.state {
            ST_DEMO_WAIT => wait04(npc, actor.pos, player),
            ST_CC_WAIT => wait05(npc),
            _ => {}
        }
    } else {
        match npc.state {
            ST_WAIT1 => wait01(npc),
            ST_TALK1 => talk01(npc),
            ST_WAIT2 => wait02(npc, lift),
            ST_TALK2 => talk02(npc, stories, collect, equipped, memory, text),
            ST_LIFT_DOWN => wait03(npc, lift),
            _ => {}
        }
    }
}

/// `wait01` (`:687-697`).
fn wait01(npc: &mut NpcDe1) {
    if npc.talking {
        npc.set_state(ST_TALK1);
    } else if npc.attention {
        npc.order = 2;
    } else {
        npc.order = 0;
    }
}

/// `wait02` (`:698-718`): the lift below its raised height starts the descent wait.
fn wait02(npc: &mut NpcDe1, lift: Option<(Vec3, &Olift)>) {
    if npc.talking {
        npc.set_state(ST_TALK2);
        return;
    }
    if let Some((pos, olift)) = lift
        && pos.y < olift.parked_y + LIFT_HEIGHT
    {
        npc.set_state(ST_LIFT_DOWN);
        return;
    }
    if npc.attention {
        npc.order = 2;
    } else {
        npc.order = 0;
    }
}

/// `wait03` (`:719-726`): `checkEndDownLift` has no reference body, so the
/// settled-and-lowered state stands in.
fn wait03(npc: &mut NpcDe1, lift: Option<(Vec3, &Olift)>) {
    if let Some((_, olift)) = lift
        && olift.settled
        && !olift.raised
    {
        npc.set_state(ST_WAIT1);
    }
}

/// `wait04` (`:727-737`): the demo radius pulls the player in.
fn wait04(npc: &mut NpcDe1, pos: Vec3, player: Vec3) {
    npc.order = 0;
    let flat = Vec3::new(
        player.x - npc.demo_center.x,
        0.0,
        player.z - npc.demo_center.z,
    )
    .length();
    if flat < DEMO_RADIUS {
        npc.order = 4;
        let _ = pos;
    }
}

/// `wait05` (`:738-755`): waits for the ten `Cc` partners to go.
fn wait05(npc: &mut NpcDe1) {
    if npc.order == 5 {
        return;
    }
    npc.order = 5;
}

/// `talk01` (`:756-763`): the demo hand-off.
fn talk01(npc: &mut NpcDe1) {
    if npc.order != 3 {
        npc.item_no = 0xFF;
        npc.talking = false;
        npc.order = 3;
    }
}

/// `talk02` (`:764-786`): the box runs and closes back to the previous state.
fn talk02(
    npc: &mut NpcDe1,
    stories: &mut StoryBits,
    collect: &Collect,
    equipped: &Equipped,
    memory: &MemBits,
    text: &mut Text<'_>,
) {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(stories, collect, equipped);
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
            let select = text.select();
            if npc.next_msg_status(stories, memory, select) {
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
            npc.item_no = 0xFF;
            npc.talking = false;
            let previous = npc.previous_state;
            npc.set_state(previous);
        }
        _ => {}
    }
}

/// `eventOrder` (`:392-407`), `checkOrder` (`:408-425`) and the
/// `event_proc` end rows (`:657-673`).
#[allow(clippy::too_many_arguments)]
fn event_order(
    npc: &mut NpcDe1,
    list: &EventList,
    active: &mut ActiveEvent,
    entity: Entity,
    demo_accept: bool,
    stories: &mut StoryBits,
    tmp: &mut TmpBits,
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
    } else if npc.order >= 3 {
        let slot = usize::try_from(npc.order - 3).unwrap_or(usize::MAX);
        if let Some(name) = DEMO_NAMES.get(slot)
            && let Some(index) = list.event_index(name)
            && active.stage_of(index).is_none()
        {
            active.order(list, index, entity);
        }
    }
    if demo_accept {
        // checkOrder's start rows (`:409-424`).
        let started = |name: &str| {
            list.event_index(name)
                .and_then(|index| active.stage_of(index))
                == Some(EventStage::Play)
        };
        if npc.order == 3 && started(DEMO_NAMES[0]) {
            npc.order = 0;
        } else if npc.order == 4 && started(DEMO_NAMES[1]) {
            npc.order = 0;
        } else if npc.order == 5 && started(DEMO_NAMES[2]) {
            // `:422-423`: the contact demo marks the tree met. The next-stage
            // hand-off has no consumer in the sim, so it is not done here.
            stories.set(EV_1801);
            npc.order = 0;
        }
    } else if npc.talking && (npc.order == 1 || npc.order == 2) {
        npc.order = 0;
    }
    // event_proc's end rows (`:657-673`): each demo's end moves the NPC on.
    for (slot, name) in DEMO_NAMES.iter().enumerate() {
        let Some(index) = list.event_index(name) else {
            continue;
        };
        if !active.end_check(index) {
            continue;
        }
        active.end(index);
        match slot {
            0 => {
                npc.order = 1;
                npc.set_state(ST_WAIT2);
            }
            1 => {
                tmp.set(TMP_308);
                npc.set_state(ST_CC_WAIT);
            }
            _ => {
                npc.action = 2;
                npc.action_state = 0;
            }
        }
        break;
    }
}
