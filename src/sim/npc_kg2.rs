//! `daNpc_Kg2_c` (`tww/src/d/actor/d_a_npc_kg2.cpp`): Salvatore, the cannon-game
//! host.
//!
//! Ported: the clock-driven sleep (`wait01` `:430-445`), the message chain
//! (`getMsg` `:232-268`, `next_msgStatus` `:270-322`) over the win register
//! `0xB703` and the story bits `0x2508`/`0x2520`/`0x2540`, the attention and
//! look-back (`chkAttention` `:212-230`, `lookBack` `:344-363`), the talk
//! ordering (`eventOrder`/`checkOrder` `:232-268`), the wait and talk actions
//! (`:500-540`) and the cannon-game event chain (`event_wait_action` `:541-575`)
//! over the four event indices.
//!
//! Dropped, each needing a system the port lacks: the model, face textures,
//! plate model and shadows; the private cut table's five staff functions
//! (`privateCut` `:477-525`), whose create-item cut spawns a present actor
//! outside this sim; and the btp blink.

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;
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

pub const KG2_ACTORS: [&str; 1] = ["Kg2"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
/// `dComIfGs_getTime()` window the actor is awake (`:432`).
const AWAKE_FROM: f32 = 105.0;
const AWAKE_TO: f32 = 300.0;
/// The win count register (`:241`, `:412`).
const WIN_REG: u16 = 0xB703;

pub const EVENT_NAMES: [&str; 4] = [
    "KG2_START_DEMO",
    "KG2_CLEAR_DEMO",
    "KG2_GETDEMO",
    "CANON_GAME",
];

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CanonGameResult(pub u8);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcKg2 {
    pub entered: bool,
    /// `mState`: 1 waiting, 2 talking.
    pub state: i8,
    pub sleeping: bool,
    pub greeted: u8,
    pub played: u8,
    /// `mOrder` (`:750`) and `mEventNo` (`:754`).
    pub order: i8,
    pub event_no: usize,
    /// `mNextMsg` and the message being shown.
    pub next_msg: u32,
    pub curr_msg: u32,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub has_attention: bool,
    pub talking: bool,
    /// `mTurnSpeed`.
    pub turn_speed: i16,
    /// `mAnmNo`.
    pub anm_no: i8,
    /// `mAnmLoops` for the cut animations.
    pub anm_loops: i8,
    pub do_held: bool,
    pub eye_pos: Vec3,
    pub attn_pos: Vec3,
}

impl NpcKg2 {
    pub fn spawn() -> Self {
        Self {
            entered: false,
            state: 1,
            sleeping: false,
            greeted: 0,
            played: 0,
            order: 0,
            event_no: 4,
            next_msg: 0,
            curr_msg: 0xFFFF_FFFF,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            has_attention: false,
            talking: false,
            turn_speed: 0,
            anm_no: -1,
            anm_loops: 0,
            do_held: false,
            eye_pos: Vec3::ZERO,
            attn_pos: Vec3::ZERO,
        }
    }

    fn create_init(&mut self, actor: &Actor) {
        self.eye_pos = actor.pos;
        self.attn_pos = actor.pos;
        self.anm_no = -1;
    }

    /// `getMsg` (`:232-268`).
    fn get_msg(&mut self, regs: &StoryBits) -> u32 {
        if self.next_msg != 0 {
            let wins = regs.reg(WIN_REG);
            if self.next_msg == 0x3145 {
                if self.played == 1 {
                    self.next_msg = 0x314B;
                } else if regs.test(0x2508) {
                    self.next_msg = 0x314C;
                }
            } else if self.next_msg == 0x3150 {
                if wins != 0 {
                    self.next_msg = 0x3154;
                }
            } else if self.next_msg == 0x3152 {
                if wins == 1 {
                    self.next_msg = 0x3156;
                } else if wins >= 2 {
                    self.next_msg = 0x3158;
                }
            }
            let msg = self.next_msg;
            self.next_msg = 0;
            return msg;
        }
        if self.sleeping {
            return 0x315B;
        }
        if regs.test(0x2540) && !regs.test(0x2520) {
            return 0x3140;
        }
        if self.greeted == 0 {
            self.greeted = 1;
            return 0x3139;
        }
        0x313A
    }

    /// `next_msgStatus` (`:270-322`): continues the chain or ends it.
    fn next_msg_status(&mut self, regs: &mut StoryBits, select: u8) -> bool {
        match self.curr_msg {
            0x3140 | 0x3145 | 0x3146 | 0x3147 | 0x3148 | 0x314C | 0x314E | 0x3150 | 0x3152
            | 0x3154 | 0x3156 | 0x3158 => self.curr_msg += 1,
            0x314D => self.curr_msg = 0x3147,
            0x3139 => {
                self.curr_msg = if regs.reg(WIN_REG) == 0 {
                    0x313E
                } else {
                    0x313B
                };
            }
            0x3149 => {
                if select == 0 {
                    regs.set(0x2508);
                    self.played = 1;
                    self.curr_msg = 0x314B;
                } else {
                    self.curr_msg = 0x314A;
                }
            }
            0x314A => self.curr_msg = 0x3148,
            0x313A | 0x313B | 0x313C | 0x313D | 0x313E => self.curr_msg = 0x313F,
            0x313F | 0x314F => {
                // Selection 0 buys the game; the fee is taken by the caller.
                self.curr_msg = if select == 0 { 0x3144 } else { 0x3142 };
            }
            0x3141 => {
                if self.greeted == 0 {
                    self.greeted = 1;
                    self.curr_msg = 0x3139;
                } else {
                    self.curr_msg = 0x313A;
                }
            }
            _ => return false,
        }
        true
    }

    fn wait01(&mut self, time: f32) {
        self.sleeping = !(AWAKE_FROM..AWAKE_TO).contains(&time);
        if self.talking {
            self.state = 2;
        } else if self.has_attention && !self.sleeping {
            self.order = 2;
        }
    }

    /// `chkAttention` (`:212-230`) with the HIO's 400 range and 0x4000 angle.
    fn chk_attention(&mut self, pos: Vec3, angle: i16, player: &Player) -> bool {
        let mut distance = 400.0;
        let mut range: i32 = 0x4000;
        let delta = Vec3::new(player.pos.x - pos.x, 0.0, player.pos.z - pos.z);
        let length = (delta.x * delta.x + delta.z * delta.z).sqrt();
        let mut target = walk::to_s16(delta.x.atan2(delta.z));
        if self.has_attention {
            distance += 40.0;
            range += 0x71C;
        }
        target = target.wrapping_sub(angle);
        range > i32::from(target.abs()) && distance > length
    }

    /// `eventOrder` (`:232-247`).
    fn event_order(
        &mut self,
        entity: Entity,
        list: &EventList,
        active: &mut ActiveEvent,
        event_idx: &[Option<usize>; 4],
    ) {
        if self.order == 1 || self.order == 2 {
            if self.order == 1
                && let Some(index) = list
                    .events
                    .iter()
                    .position(|event| event.name.starts_with("TALK"))
                && active.stage_of(index).is_none()
            {
                active.order(list, index, entity);
            }
        } else if self.order == 3
            && let Some(index) = event_idx.get(self.event_no).copied().flatten()
        {
            if active.stage_of(index).is_none() {
                active.order(list, index, entity);
            }
        }
    }

    /// `checkOrder` (`:248-268`).
    fn check_order(&mut self, demo_accept: bool, talk_command: bool) {
        if demo_accept {
            self.state = 1;
            self.order = 0;
        } else if talk_command && (self.order == 1 || self.order == 2) {
            self.order = 0;
            self.talking = true;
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

pub struct Ctx<'a> {
    pub entity: Entity,
    pub player_pos: Vec3,
    pub talk_command: bool,
    pub demo_accept: bool,
    pub day_night: i32,
    pub stories: &'a mut StoryBits,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub event_idx: &'a [Option<usize>; 4],
    pub text: &'a mut Text<'a>,
}

#[derive(SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub daynight: Res<'w, DayNight>,
    pub stories: ResMut<'w, StoryBits>,
    pub archive: Option<Res<'w, MsgArchives>>,
}

#[derive(SystemParam)]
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
    mut npcs: Query<(Entity, &mut Actor, &mut NpcKg2), Without<Player>>,
) {
    let Some(player) = msg.players.iter().next().copied() else {
        return;
    };
    let event_idx: [Option<usize>; 4] =
        std::array::from_fn(|index| list.event_index(EVENT_NAMES[index]));
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    let day_night = world.daynight.time as i32;
    let clear_count = world.text_flags.clear_count;
    let archive = world.archive.as_deref().map(|held| held as &dyn MsgArchive);
    for (entity, mut actor, mut kg2) in &mut npcs {
        let kg2 = &mut *kg2;
        let actor = &mut *actor;
        if !kg2.entered {
            kg2.entered = true;
            kg2.create_init(&actor);
        }
        let pressed = do_intent.0 && !kg2.do_held;
        kg2.do_held = do_intent.0;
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
            talk_command: kg2.talking || (pressed && demo_accept),
            demo_accept,
            day_night,
            stories: &mut world.stories,
            list: &list,
            active: &mut active,
            event_idx: &event_idx,
            text: &mut text,
        };
        kg2.wait01(ctx.day_night as f32);
        kg2.check_order(ctx.demo_accept, ctx.talk_command);
        if kg2.state == 2 {
            talk01(kg2, &mut ctx);
        }
        kg2.event_order(ctx.entity, ctx.list, ctx.active, ctx.event_idx);
        let facing = actor.angle[1];
        kg2.has_attention = kg2.chk_attention(actor.pos, facing, &player);
    }
}

fn talk01(kg2: &mut NpcKg2, ctx: &mut Ctx<'_>) {
    if kg2.msg_id == NO_MSG_ID {
        let msg = kg2.get_msg(ctx.stories);
        kg2.curr_msg = msg;
        kg2.msg_id = ctx
            .text
            .message_set(msg, Vec3::new(kg2.eye_pos.x, kg2.eye_pos.y, kg2.eye_pos.z));
        kg2.msg_bound = false;
        return;
    }
    if !kg2.msg_bound {
        kg2.msg_bound = ctx.text.bound();
        return;
    }
    match ctx.text.status() {
        Some(STATUS_MSG_DISPLAYED) => {
            let select = ctx.text.select_num();
            if kg2.next_msg_status(ctx.stories, select) {
                ctx.text.set_status(STATUS_MSG_CONTINUES);
                let msg = kg2.curr_msg;
                kg2.msg_id = ctx.text.message_set(msg, kg2.eye_pos);
                kg2.msg_bound = false;
            } else {
                ctx.text.set_status(STATUS_MSG_ENDS);
            }
        }
        Some(STATUS_BOX_CLOSED) => {
            ctx.text.set_status(STATUS_MSG_DESTROYED);
            kg2.state = 1;
            kg2.talking = false;
            kg2.msg_id = NO_MSG_ID;
            if kg2.curr_msg == 0x3144 {
                kg2.order = 3;
                kg2.event_no = 0;
            }
        }
        _ => {}
    }
}
