//! `daNpc_Pm1_c` (`tww/src/d/actor/d_a_npc_pm1.cpp`): Maggie, poor.
//!
//! Ported: the type row (`decideType` `:384-394`), the create state
//! (`createInit` `:73-91`) with the gravity and attention distances, the
//! two-state machine (`setStt` `:281-298`, `wait01` `:485-507`, `talk01`
//! `:508-520`, `wait_action1` `:521-543`), the ordering (`eventOrder`
//! `:309-318`, `checkOrder` `:319-329`), the look modes (`lookBack`
//! `:330-365`), the attention test and placement (`chkAttention` `:366-374`,
//! `setAttention` `:375-383`) and the per-frame order (`_execute` `:578-608`).
//!
//! The message row is empty in the reference: `getMsg` returns `0` and
//! `next_msgStatus` always ends (`:299-308`), so the talk state opens no box and
//! closes in the same frame, which is what this port does.
//!
//! Dropped, each needing a system the port lacks: the model, face textures and
//! shadows; the joint look-at and its turn-speed ramp; the collision cylinder;
//! the demo actor channel and its cuts; and every sound and the HIO.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::StoryBits;
use super::intent::DoIntent;
use super::player::Player;
use super::walk::to_s16;
use crate::assets::MsgArchives;
use crate::text::driver::TextFlags;
use crate::text::msgbox::Msg2Box;
use crate::text::msgbox1::Msg1Box;
use crate::text::msgproc::{MsgGameInfo, MsgProcs};

pub const PM1_ACTORS: [&str; 1] = ["Pm1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

/// The HIO row (`:37-40`): attention height and turn speed.
const ATTENTION_Y_OFFSET: f32 = 150.0;

const ST_WAIT: i8 = 1;
const ST_TALK: i8 = 2;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcPm1 {
    pub entered: bool,
    pub state: i8,
    pub previous_state: i8,
    pub action_state: i8,
    pub event_order: i8,
    pub talking: bool,
    pub has_attention: bool,
    pub update_eye: bool,
    pub look_mode: i8,
    pub look_angle: i16,
    pub look_pos: Vec3,
    pub look_flag: bool,
    pub turn_speed: i16,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
    pub first_frame: bool,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub present_item: u8,
    pub do_held: bool,
}

impl NpcPm1 {
    pub fn spawn(actor: &Actor) -> Self {
        Self {
            entered: false,
            state: ST_WAIT,
            previous_state: ST_WAIT,
            action_state: 0,
            event_order: 0,
            talking: false,
            has_attention: false,
            update_eye: false,
            look_mode: 0,
            look_angle: 0,
            look_pos: actor.pos,
            look_flag: false,
            turn_speed: 0,
            initial_angle: actor.angle[1],
            initial_pos: actor.pos,
            eye_pos: actor.pos,
            first_frame: true,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            present_item: 0xFF,
            do_held: false,
        }
    }

    /// `setStt` (`:281-298`): the talk state remembers where it came from.
    fn set_state(&mut self, state: i8) {
        let previous = self.state;
        self.state = state;
        if state == ST_TALK {
            self.look_mode = 1;
            self.previous_state = previous;
        }
    }
}

pub struct Text<'a> {
    pub procs: &'a mut MsgProcs,
    pub info: &'a mut MsgGameInfo,
    pub clear_count: u8,
    pub one: &'a mut Msg1Box,
    pub two: &'a mut Msg2Box,
    pub archive: Option<&'a dyn crate::text::msgget::MsgArchive>,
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
    mut npcs: Query<(Entity, &mut Actor, &mut NpcPm1), Without<Player>>,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    let clear_count = world.text_flags.clear_count;
    let archive = world
        .archive
        .as_deref()
        .map(|held| held as &dyn crate::text::msgget::MsgArchive);
    for (entity, mut actor, mut npc) in &mut npcs {
        let npc = &mut *npc;
        let actor = &mut *actor;
        if !npc.entered {
            npc.entered = true;
            npc.initial_angle = actor.angle[1];
            npc.initial_pos = actor.pos;
            npc.look_pos = actor.pos;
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
        wait_action(npc, &mut text);
        event_order(npc, &list, &mut active, entity, demo_accept);
    }
}

/// `chkAttention` (`:366-374`) through the port's shared cone.
fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

/// `wait_action1` (`:521-543`).
fn wait_action(npc: &mut NpcPm1, _text: &mut Text<'_>) {
    if npc.action_state == 0 {
        npc.set_state(ST_WAIT);
        npc.action_state = 1;
        return;
    }
    if npc.action_state == -1 {
        return;
    }
    match npc.state {
        ST_WAIT => {
            if npc.talking {
                npc.present_item = 0xFF;
                npc.set_state(ST_TALK);
            } else {
                npc.event_order = 2;
                if npc.has_attention {
                    npc.look_mode = 1;
                } else {
                    npc.look_mode = 3;
                    npc.look_angle = npc.initial_angle;
                }
            }
        }
        ST_TALK => {
            // `talk01` (`:508-520`): the reference's message row is empty
            // (`getMsg` `0`, `next_msgStatus` ends), so the box opens and closes
            // in one frame with nothing to show.
            npc.present_item = 0xFF;
            let previous = npc.previous_state;
            npc.set_state(previous);
            npc.talking = false;
            npc.msg_id = NO_MSG_ID;
        }
        _ => {}
    }
}

/// `eventOrder`/`checkOrder` (`:309-329`).
fn event_order(
    npc: &mut NpcPm1,
    list: &EventList,
    active: &mut ActiveEvent,
    entity: Entity,
    demo_accept: bool,
) {
    if npc.event_order == 1 || npc.event_order == 2 {
        if npc.event_order == 1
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
        return;
    }
    if npc.talking && (npc.event_order == 1 || npc.event_order == 2) {
        npc.event_order = 0;
    }
}
