//! `daNpc_Aj1_c` (`tww/src/d/actor/d_a_npc_aj1.cpp`): Sturgeon.
//!
//! Ported: the sub-type init from the story bits (`init_AJ1_0..2` `:80-110`),
//! the parameter decode (`createInit` `:112-146`), the per-type message choice
//! (`getMsg_AJ1_0..2` `:232-276`) and the message chain (`next_msgStatus`
//! `:216-230`), the far/call/wait/talk states (`FARwai` `:400-415`, `call_1`
//! `:416-439`, `wait_1` `:440-456`, `talk_1` `:457-478`), the attention
//! (`chkAttention` `:300-306`), the two wait actions (`:479-511`) and the event
//! ordering (`eventOrder`/`checkOrder` `:278-298`) over the `angry` event index.
//!
//! Dropped, each needing a system the port lacks: the model, item-stick model,
//! face textures and shadows; the particles; the eight `Aj1` private cut
//! functions (`privateCut` `:340-380`) beyond their state effects; the event XY
//! check callback; and the present-item exchange (`chk_talk` `:299-308`), which
//! spawns an item actor.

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

pub const AJ1_ACTORS: [&str; 1] = ["Aj1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
const EVENT_NAME: &str = "angry";

const EV_0E20: u16 = 0x0E20;
const EV_0502: u16 = 0x0502;
const EV_0520: u16 = 0x0520;
const EV_0510: u16 = 0x0510;
const EV_0504: u16 = 0x0504;
const EV_2A80: u16 = 0x2A80;
const EV_3704: u16 = 0x3704;
const EV_0001: u16 = 0x0001;
const EV_2A20: u16 = 0x2A20;
const EV_3702: u16 = 0x3702;
const EV_3708: u16 = 0x3708;
const EV_3701: u16 = 0x3701;
const EV_0B20: u16 = 0x0B20;

const ST_NONE: i8 = 0;
const ST_FAR: i8 = 1;
const ST_CALL: i8 = 2;
const ST_TALK: i8 = 3;
const ST_WAIT: i8 = 4;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcAj1 {
    pub entered: bool,
    pub sub_type: i8,
    pub switch_no: u8,
    pub state: i8,
    pub previous_state: i8,
    pub action_status: i8,
    pub order: i8,
    pub event_no: usize,
    pub next_msg: u32,
    pub curr_msg: u32,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub item_no: u8,
    pub has_attention: bool,
    pub look_mode: u8,
    pub look_angle: i16,
    pub no_turn: bool,
    pub turn_speed: i16,
    pub anm_no: i8,
    pub anm_attr: u8,
    pub wait_anm_timer: i16,
    pub tire_cycles: i16,
    pub far_timer: i16,
    pub talk_timer: i16,
    pub m_initial_angle: i16,
    pub eye_pos: Vec3,
    pub head_pos: Vec3,
    pub attn_pos: Vec3,
    pub do_held: bool,
    pub talk_request: bool,
    pub seed: u32,
}

impl NpcAj1 {
    pub fn spawn(parameters: u32) -> Self {
        let sub_type = match parameters & 0xFF {
            0 => 0,
            1 => 1,
            2 => 2,
            _ => -1,
        };
        Self {
            entered: false,
            sub_type,
            switch_no: ((parameters >> 8) & 0xFF) as u8,
            state: ST_NONE,
            previous_state: ST_NONE,
            action_status: 0,
            order: 0,
            event_no: 0,
            next_msg: 0,
            curr_msg: 0xFFFF_FFFF,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            item_no: 0xFF,
            has_attention: false,
            look_mode: 0,
            look_angle: 0,
            no_turn: false,
            turn_speed: 0,
            anm_no: -1,
            anm_attr: 0,
            wait_anm_timer: 0,
            tire_cycles: 0,
            far_timer: 0,
            talk_timer: 0,
            m_initial_angle: 0,
            eye_pos: Vec3::ZERO,
            head_pos: Vec3::ZERO,
            attn_pos: Vec3::ZERO,
            do_held: false,
            talk_request: false,
            seed: 0x00A1_1000,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0
    }

    fn rnd_in(&mut self, low: i16, high: i16) -> i16 {
        low + (self.rnd() * f32::from(high - low)) as i16
    }

    /// `init_AJ1_0` (`:80-90`).
    fn init_aj1_0(&mut self, stories: &StoryBits) -> bool {
        !stories.test(EV_0E20) && !stories.test(EV_0502)
    }

    /// `init_AJ1_1` (`:91-101`).
    fn init_aj1_1(&mut self, stories: &mut StoryBits) -> bool {
        if !stories.test(EV_0520) {
            stories.set(EV_0502);
            true
        } else {
            false
        }
    }

    /// `init_AJ1_2` (`:102-110`).
    fn init_aj1_2(&mut self, stories: &StoryBits) -> bool {
        stories.test(EV_0520)
    }

    /// `getMsg` (`:232-276`).
    fn get_msg(&mut self, stories: &mut StoryBits, daynight: bool) -> u32 {
        match self.sub_type {
            0 => {
                if stories.test(EV_0510) {
                    0x9C9
                } else {
                    0x9C6
                }
            }
            1 => {
                if stories.test(EV_0E20) && !stories.test(EV_3702) {
                    stories.set(EV_3702);
                    0x9DB
                } else if stories.test(EV_0504) {
                    0x9CF
                } else if stories.test(EV_2A80) {
                    0x9DC
                } else {
                    0x9CB
                }
            }
            2 => {
                if self.item_no == 0x48 {
                    if !stories.test(EV_3701) {
                        0x9D7
                    } else if stories.test(EV_0B20) {
                        0x9D8
                    } else {
                        0x9D9
                    }
                } else if !stories.test(EV_3708) {
                    0x9D0
                } else if !stories.test(EV_2A20) {
                    0x9D4
                } else if daynight {
                    0x9D5
                } else {
                    0x9D6
                }
            }
            _ => 0,
        }
    }

    /// `next_msgStatus` (`:216-230`).
    fn next_msg_status(&mut self, stories: &mut StoryBits, daynight: bool) -> bool {
        match self.curr_msg {
            0x9C6 => self.curr_msg = 0x9C7,
            0x9C7 => self.curr_msg = 0x9C8,
            0x9C9 => self.curr_msg = 0x9CA,
            0x9C8 | 0x9CA => {
                if stories.test(EV_0001) && !stories.test(EV_3704) {
                    self.curr_msg = 0x9DA;
                } else {
                    return false;
                }
            }
            0x9DB => {
                self.curr_msg = if !stories.test(EV_0504) {
                    if stories.test(EV_2A80) { 0x9DC } else { 0x9CB }
                } else {
                    0x9CF
                };
            }
            0x9CB | 0x9DC => self.curr_msg = 0x9CC,
            0x9CD => self.curr_msg = 0x9CE,
            0x9CF => {
                if stories.test(EV_0001) && !stories.test(EV_3704) {
                    self.curr_msg = 0x9DD;
                } else {
                    return false;
                }
            }
            0x9D0 => {
                self.curr_msg = if !stories.test(EV_2A20) {
                    0x9D1
                } else if daynight {
                    0x9D2
                } else {
                    0x9D3
                };
            }
            _ => return false,
        }
        true
    }

    /// `setStt` (`:390-410`): the state's timers.
    fn set_state(&mut self, state: i8) {
        self.previous_state = self.state;
        self.state = state;
        match state {
            ST_FAR => {
                self.order = 0;
                self.far_timer = 90 + self.rnd_in(0, 30);
            }
            ST_CALL => self.order = 0,
            ST_TALK => {
                self.order = 0;
                self.anm_attr = 0xFF;
            }
            ST_WAIT => {
                self.order = 0;
                if self.anm_no != 1 && self.anm_no != 6 {
                    self.wait_anm_timer = 90 + self.rnd_in(0, 90);
                }
            }
            _ => {}
        }
    }

    /// `chk_areaIN` (`:411-419`).
    fn chk_area_in(&self, distance: f32, angle: i16, pos: Vec3, player: &Player) -> bool {
        let delta = player.pos - pos;
        let angle_to = walk::to_s16(delta.x.atan2(delta.z));
        let diff = angle_to.wrapping_sub(self.m_initial_angle);
        (delta.x * delta.x + delta.z * delta.z).sqrt() < distance
            && delta.y.abs() < 500.0
            && diff.abs() < angle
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
    pub demo_accept: bool,
    pub daynight: bool,
    pub attention_target: Option<Entity>,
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
    lock: Option<Res<super::lock::Lock>>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcAj1), Without<Player>>,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
    let event_index = list.event_index(EVENT_NAME);
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    let daynight = world.daynight.daynight() != 0;
    let clear_count = world.text_flags.clear_count;
    let archive = world.archive.as_deref().map(|held| held as &dyn MsgArchive);
    let target = lock.as_ref().and_then(|lock| lock.target);
    for (entity, mut actor, mut npc) in &mut npcs {
        let npc = &mut *npc;
        let actor = &mut *actor;
        if !npc.entered {
            npc.entered = true;
            npc.m_initial_angle = actor.shape_angle[1];
            let init = match npc.sub_type {
                0 => npc.init_aj1_0(&world.stories),
                1 => npc.init_aj1_1(&mut world.stories),
                2 => npc.init_aj1_2(&world.stories),
                _ => false,
            };
            npc.set_state(if init { ST_FAR } else { ST_WAIT });
            npc.eye_pos = actor.pos;
        }
        let pressed = do_intent.0 && !npc.do_held;
        npc.do_held = do_intent.0;
        npc.has_attention = target == Some(entity);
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
            daynight,
            attention_target: target,
            stories: &mut world.stories,
            list: &list,
            active: &mut active,
            event_index,
            text: &mut text,
        };
        if pressed && npc.order == 2 && npc.has_attention {
            npc.set_state(ST_TALK);
        }
        match npc.state {
            ST_FAR => far_wai(npc, actor, &player),
            ST_CALL => call(npc, actor, &player),
            ST_WAIT => wait1(npc, actor, &player),
            ST_TALK => talk1(npc, actor, &mut ctx),
            _ => {}
        }
        event_order(npc, entity, &mut ctx);
    }
}

fn event_order(npc: &mut NpcAj1, entity: Entity, ctx: &mut Ctx<'_>) {
    if npc.order == 1 || npc.order == 2 {
        if npc.order == 1
            && let Some(index) = ctx.event_index
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, entity);
        }
    } else if npc.order >= 3
        && let Some(index) = ctx.event_index
    {
        npc.event_no = (npc.order - 3) as usize;
        if ctx.active.stage_of(index).is_none() {
            ctx.active.order(ctx.list, index, entity);
        }
    }
}

/// `FARwai` (`:400-415`): the distant idle.
fn far_wai(npc: &mut NpcAj1, actor: &mut Actor, player: &Player) {
    if npc.chk_area_in(1500.0, 21000, actor.pos, player) {
        npc.set_state(ST_CALL);
        npc.look_mode = 1;
        npc.no_turn = false;
    }
}

/// `call_1` (`:416-439`): the player inside the talk area.
fn call(npc: &mut NpcAj1, actor: &mut Actor, player: &Player) {
    if npc.chk_area_in(550.0, 25000, actor.pos, player) {
        npc.order = 2;
    }
}

/// `wait_1` (`:440-456`): the near idle, turning to its initial angle.
fn wait1(npc: &mut NpcAj1, actor: &mut Actor, player: &Player) {
    actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], npc.m_initial_angle, 4, 0x400, 0x400);
    if npc.order == 1 || npc.order >= 3 {
        return;
    }
    npc.order = 2;
    let _ = player;
}

/// `talk_1` (`:457-478`): the message and its end bits.
fn talk1(npc: &mut NpcAj1, actor: &mut Actor, ctx: &mut Ctx<'_>) {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(ctx.stories, ctx.daynight);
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
            if npc.next_msg_status(ctx.stories, ctx.daynight) {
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
            npc.talk_timer = 15;
            let _ = actor;
        }
        _ => {}
    }
}
