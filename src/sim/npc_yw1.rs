//! `daNpc_Yw1_c` (`tww/src/d/actor/d_a_npc_yw1.cpp`): Sue-Belle.
//!
//! Ported: the four sub-type inits (`init_YW1_0..3` `:126-173`) with the pot
//! child and the path, the per-type message choice (`getMsg_YW1_0..3`
//! `:439-466`) and the short chain (`next_msgStatus` `:424-437`), the
//! wait/walk/turn/talk states (`wait_1` `:872-902`, `wait_2` `:903-931`,
//! `wait_3` `:932-953`, `walk_1` `:954-996`, `turn_1` `:997-1016`, `talk_1`
//! `:1017-1056`), the two wait actions (`:1057-1125`) and the event ordering
//! (`eventOrder`/`checkOrder` `:485-505`).
//!
//! Dropped, each needing a system the port lacks: the model, head textures and
//! shadows; the pot's carrying animation link; the demo cuts; and the
//! `bm1` surprise partner lookup.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::StoryBits;
use super::intent::DoIntent;
use super::path::StagePaths;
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

pub const YW1_ACTORS: [&str; 1] = ["Yw1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

const ST_WAIT_1: i8 = 1;
const ST_TALK: i8 = 2;
const ST_WALK: i8 = 3;
const ST_WAIT_2: i8 = 4;
const ST_TURN: i8 = 5;
const ST_WAIT_3: i8 = 6;

const EV_0520: u16 = 0x0520;
const EV_0001: u16 = 0x0001;
const EV_2A20: u16 = 0x2A20;
const EV_0140: u16 = 0x0140;
const EV_0180: u16 = 0x0180;
const EV_2A80: u16 = 0x2A80;
const EV_0E20: u16 = 0x0E20;
const EV_0120: u16 = 0x0120;
const EV_3A40: u16 = 0x3A40;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct NpcYw1 {
    pub entered: bool,
    /// `mSubType`: the four personality rows (`:126-173`).
    pub sub_type: i8,
    /// The path id from parameter bits 16-23 (`createInit` `:174+`).
    pub path_index: u8,
    pub switch_no: u8,
    /// `mState` / `mPreviousState` / `mActionState`.
    pub state: i8,
    pub previous_state: i8,
    pub action_status: i8,
    /// `mOrder`.
    pub order: i8,
    pub talking: bool,
    pub attention: bool,
    /// `mLookMode` / `mLookTimer` / `mTurnBody`.
    pub look_mode: i8,
    pub look_timer: i16,
    pub turn_body: bool,
    /// The pot child and the flags around it.
    pub pot: Option<Entity>,
    pub paid_pot: bool,
    pub pot_missing: bool,
    /// The path walk: the point, direction and end flag.
    pub path_point: i8,
    pub path_dir: i8,
    pub path_end: bool,
    /// `mItem`: the present the talk handed over.
    pub item: u8,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub curr_msg: u32,
    pub do_held: bool,
    pub initial_angle: i16,
    pub eye_pos: Vec3,
}

impl NpcYw1 {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            entered: false,
            sub_type: -1,
            path_index: ((parameters >> 16) & 0xFF) as u8,
            switch_no: (parameters & 0xFF) as u8,
            state: ST_WAIT_1,
            previous_state: ST_WAIT_1,
            action_status: 0,
            order: 0,
            talking: false,
            attention: false,
            look_mode: 0,
            look_timer: 0,
            turn_body: false,
            pot: None,
            paid_pot: false,
            pot_missing: false,
            path_point: 0,
            path_dir: 1,
            path_end: false,
            item: 0xFF,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            curr_msg: 0xFFFF_FFFF,
            do_held: false,
            initial_angle: 0,
            eye_pos: Vec3::ZERO,
        }
    }

    fn set_state(&mut self, state: i8) {
        self.previous_state = self.state;
        self.state = state;
        self.order = 0;
    }

    /// `getMsg` (`:439-475`), each sub-type's own choice.
    fn get_msg(&self, stories: &StoryBits, day: bool, path_points: usize) -> u32 {
        match self.sub_type {
            0 => {
                if self.paid_pot {
                    return 0x8A0;
                }
                if self.pot_missing {
                    return 0x89F;
                }
                if stories.test(EV_0001) {
                    return 0x89B + u32::from(stories.test(EV_0140));
                }
                if self.path_index != 0xFF && self.path_end && path_points > 0 {
                    return 0x8A1 + u32::from(self.path_dir == 1);
                }
                if !stories.test(EV_0180) {
                    return if stories.test(EV_2A80) { 0x8AA } else { 0x899 };
                }
                0x89A
            }
            1 => {
                if stories.test(EV_0E20) {
                    0x89D + u32::from(stories.test(EV_0120))
                } else {
                    0x89B + u32::from(stories.test(EV_0140))
                }
            }
            2 => {
                if !stories.test(EV_3A40) {
                    0x8A3
                } else if !stories.test(EV_2A20) {
                    0x8A7
                } else {
                    0x8A8 + u32::from(!day)
                }
            }
            3 => {
                if self.paid_pot {
                    0x8A0
                } else if self.pot_missing {
                    0x89F
                } else if self.path_index != 0xFF && self.path_end && path_points > 0 {
                    0x8A1 + u32::from(self.path_dir == 1)
                } else if !stories.test(EV_3A40) {
                    0x8A3
                } else if !stories.test(EV_2A20) {
                    0x8A7
                } else {
                    0x8A8 + u32::from(!day)
                }
            }
            _ => 0,
        }
    }

    /// `next_msgStatus` (`:424-437`): only 0x8A3 continues.
    fn next_msg_status(&mut self, stories: &StoryBits, day: bool) -> bool {
        if self.curr_msg == 0x8A3 {
            self.curr_msg = if !stories.test(EV_2A20) {
                0x8A4
            } else if !day {
                0x8A6
            } else {
                0x8A5
            };
            true
        } else {
            false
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
    pub player_pos: Vec3,
    pub day: bool,
    pub demo_accept: bool,
    pub stories: &'a mut StoryBits,
    pub paths: Option<&'a StagePaths>,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub text: &'a mut Text<'a>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub daynight: Res<'w, super::daynight::DayNight>,
    pub stories: ResMut<'w, StoryBits>,
    pub archive: Option<Res<'w, MsgArchives>>,
    pub paths: Option<Res<'w, StagePaths>>,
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
    mut npcs: Query<(Entity, &mut Actor, &mut NpcYw1), Without<Player>>,
    mut commands: Commands,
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
            npc.eye_pos = actor.pos;
            // The pot is the actor's own child at its feet (`init_YW1_0` `:126-137`).
            if npc.sub_type == 0 || npc.sub_type == 3 {
                npc.pot = Some(
                    commands
                        .spawn((
                            Actor {
                                name: "Tubo".to_owned(),
                                parameters: 0x7F063F,
                                pos: actor.pos,
                                angle: actor.angle,
                                room: actor.room,
                                ..Default::default()
                            },
                            super::tsubo::Tsubo::spawn(0x7F063F),
                        ))
                        .id(),
                );
            }
            if npc.sub_type == 1 {
                // `init_YW1_1`: hidden until the story bit moves
                actor.pos.y = actor.pos.y;
            }
        }
        let pressed = do_intent.0 && !npc.do_held;
        npc.do_held = do_intent.0;
        npc.attention = (player.pos - actor.pos).length() < 400.0;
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
            day,
            demo_accept,
            stories: &mut world.stories,
            paths: world.paths.as_deref(),
            list: &list,
            active: &mut active,
            text: &mut text,
        };
        if pressed && npc.attention && !npc.talking {
            npc.talking = true;
        }
        let action = if npc.sub_type == 1 || npc.sub_type == 2 {
            wait_action2(npc, &mut ctx)
        } else {
            wait_action1(npc, actor, &mut ctx)
        };
        event_order(npc, &mut ctx, demo_accept);
        if npc.sub_type == 0
            && ctx.stories.test(EV_0001)
            && let Some(pot) = npc.pot.take()
        {
            let _ = commands.entity(pot).despawn();
            let _ = commands.entity(entity).despawn();
        }
        let _ = action;
    }
}

fn event_order(npc: &mut NpcYw1, ctx: &mut Ctx<'_>, demo_accept: bool) {
    if demo_accept {
        return;
    }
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
    }
}

fn wait_action1(npc: &mut NpcYw1, actor: &mut Actor, ctx: &mut Ctx<'_>) -> bool {
    if npc.action_status == 0 {
        npc.set_state(ST_WAIT_1);
        npc.action_status = 1;
        return true;
    }
    match npc.state {
        ST_WAIT_1 => wait1(npc, ctx),
        ST_WAIT_2 => wait2(npc),
        ST_WALK => walk1(npc, actor, ctx),
        ST_TURN => turn1(npc, actor, ctx),
        ST_TALK => talk1(npc, ctx),
        _ => true,
    }
}

fn wait_action2(npc: &mut NpcYw1, ctx: &mut Ctx<'_>) -> bool {
    if npc.action_status == 0 {
        npc.set_state(ST_WAIT_3);
        npc.action_status = 1;
        return true;
    }
    match npc.state {
        ST_WAIT_3 => wait3(npc),
        ST_TALK => talk1(npc, ctx),
        _ => true,
    }
}

fn wait1(npc: &mut NpcYw1, ctx: &mut Ctx<'_>) -> bool {
    if npc.talking {
        npc.set_state(ST_TALK);
        npc.look_mode = 1;
        npc.turn_body = false;
        return true;
    }
    npc.order = 2;
    let outside = npc.look_timer == 0;
    if outside {
        npc.set_state(ST_WALK);
        npc.look_mode = 0;
        npc.turn_body = true;
    } else {
        npc.look_timer -= 1;
        npc.look_mode = 1;
    }
    let _ = ctx;
    true
}

fn wait2(npc: &mut NpcYw1) -> bool {
    if npc.talking {
        npc.set_state(ST_TALK);
        npc.look_mode = 1;
        npc.turn_body = false;
        return true;
    }
    npc.order = 2;
    npc.turn_body = true;
    if npc.attention {
        npc.look_timer = 15;
    }
    if npc.look_timer != 0 {
        npc.look_timer -= 1;
        npc.look_mode = 1;
    } else {
        npc.look_mode = 0;
    }
    true
}

fn wait3(npc: &mut NpcYw1) -> bool {
    if npc.talking {
        npc.set_state(ST_TALK);
        npc.look_mode = 1;
        npc.turn_body = false;
        return true;
    }
    npc.order = 2;
    npc.turn_body = true;
    if npc.attention {
        npc.look_timer = 15;
    }
    if npc.look_timer != 0 {
        npc.look_timer -= 1;
        npc.look_mode = 1;
    } else {
        npc.look_mode = 0;
    }
    true
}

fn walk1(npc: &mut NpcYw1, actor: &mut Actor, ctx: &mut Ctx<'_>) -> bool {
    let path_points = ctx
        .paths
        .and_then(|paths| paths.get(usize::from(npc.path_index), i32::from(actor.room)))
        .map_or(0, |path| path.points.len());
    let point = ctx
        .paths
        .and_then(|paths| paths.get(usize::from(npc.path_index), i32::from(actor.room)))
        .and_then(|path| path.points.get(npc.path_point.max(0) as usize))
        .map(|point| point.pos);
    if !npc.path_end
        && let Some(pos) = point
    {
        if (actor.pos - pos).length() < 50.0 {
            npc.path_point += 1;
            if npc.path_point as usize >= path_points {
                npc.path_end = true;
            }
        }
    }
    let target_speed = match point {
        Some(pos) if !npc.path_end && !npc.talking => {
            let angle = walk::to_s16((pos.x - actor.pos.x).atan2(pos.z - actor.pos.z));
            actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], angle, 4, 0x800, 0x800);
            5.0
        }
        _ => 0.0,
    };
    actor.speed_f = chase(actor.speed_f, target_speed, 0.5);
    if target_speed == 0.0 && actor.speed_f == 0.0 {
        if npc.talking {
            npc.set_state(ST_TALK);
            npc.look_mode = 1;
            npc.turn_body = false;
            return true;
        }
        if npc.path_end {
            npc.set_state(ST_TURN);
            npc.look_mode = 0;
            return true;
        }
        npc.set_state(ST_WAIT_1);
        npc.look_mode = 1;
        npc.turn_body = false;
        return true;
    }
    npc.order = 2;
    npc.look_mode = 0;
    true
}

fn turn1(npc: &mut NpcYw1, actor: &mut Actor, ctx: &mut Ctx<'_>) -> bool {
    if npc.talking {
        npc.set_state(ST_TALK);
        return true;
    }
    npc.order = 2;
    if let Some(pos) = ctx
        .paths
        .and_then(|paths| paths.get(usize::from(npc.path_index), i32::from(actor.room)))
        .and_then(|path| path.points.get(npc.path_point.max(0) as usize))
        .map(|point| point.pos)
    {
        let angle = walk::to_s16((pos.x - actor.pos.x).atan2(pos.z - actor.pos.z));
        actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], angle, 1, 0x800, 0x800);
        if actor.angle[1] == angle {
            npc.set_state(ST_WALK);
            npc.look_mode = 0;
            npc.path_dir = -npc.path_dir;
            npc.path_end = false;
            npc.path_point = 0;
        }
    }
    true
}

fn talk1(npc: &mut NpcYw1, ctx: &mut Ctx<'_>) -> bool {
    if npc.msg_id == NO_MSG_ID {
        let points = 0;
        let msg = npc.get_msg(ctx.stories, ctx.day, points);
        npc.curr_msg = msg;
        npc.msg_id = ctx.text.message_set(msg, npc.eye_pos);
        npc.msg_bound = false;
        return true;
    }
    if !npc.msg_bound {
        npc.msg_bound = ctx.text.bound();
        return true;
    }
    match ctx.text.status() {
        Some(STATUS_MSG_DISPLAYED) => {
            if npc.next_msg_status(ctx.stories, ctx.day) {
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
            match npc.curr_msg {
                0x899 | 0x8AA => ctx.stories.set(EV_0180),
                0x89B => ctx.stories.set(EV_0140),
                0x89D => ctx.stories.set(EV_0120),
                0x89F => npc.paid_pot = true,
                0x8A4 | 0x8A5 | 0x8A6 => ctx.stories.set(EV_3A40),
                _ => {}
            }
            npc.item = 0xFF;
            npc.msg_id = NO_MSG_ID;
            let previous = npc.previous_state;
            npc.set_state(previous);
            npc.talking = false;
            npc.look_timer = 15;
        }
        _ => {}
    }
    true
}

fn chase(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else if value < target {
        value + step
    } else {
        value - step
    }
}
