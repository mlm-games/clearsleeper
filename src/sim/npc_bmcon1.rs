//! `daNpcBmcon_c` (`tww/src/d/actor/d_a_npc_bmcon1.cpp`): Willi and Obli, the
//! Flight Control Platform hosts, one class for `Bmcon1` and `Bmcon2`.
//!
//! Ported: the NPC row and constructor defaults (`:66-78`, `getPrmNpcNo`
//! `:897-903`), the rail path set up (`createInit` `:213-288`), the four-mode
//! machine with its init table (`:337-338`, `_execute` `:339-367`,
//! `executeCommon` `:368-425`, `executeSetMode` `:426-430`, `executeWait`
//! `:431-448`, `executeTalk` `:449-468`, `executeWalk` `:469-501`,
//! `executeTurn` `:502-528`), the ordering (`checkOrder` `:529-540`,
//! `eventOrder` `:541-556`) and the attention cone
//! (`chkAttention` `:916-975`).
//!
//! The talk opens the actors' first talk line (`l_msg_bmcon1_talk` `:57`,
//! `l_msg_bmcon2_talk` `:63`) and ends when the box closes; the cut-driven
//! message sequences of the events are part of the demo data and are dropped.
//!
//! Dropped, each needing a system the port lacks: both models, the arm
//! animation and the joint look-at; the shadow; the flight-distance minigame
//! (`executeCommon`'s `mNpcNo == 1` rows, which read stage layers, the magic
//! meter and temporary registers); the `BMCON_RESULT`/`BMCON_GET_ITEM`/
//! `BMCON_END`/`BMCON_END2` event cuts; the collision cylinder; and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::StoryBits;
use super::intent::DoIntent;
use super::path::StagePaths;
use super::player::Player;
use super::stream::add_calc_angle_s2;
use super::walk::to_s16;
use crate::assets::MsgArchives;
use crate::text::driver::TextFlags;
use crate::text::msgbox::Msg2Box;
use crate::text::msgbox1::Msg1Box;
use crate::text::msgget::MsgArchive;
use crate::text::msgproc::{
    FPC_M_ERROR_PROCESS_ID, FPC_NM_MSG, FPC_NM_MSG2, MsgGameInfo, MsgProcs, fop_msgm_message_set,
};
use crate::text::{STATUS_BOX_CLOSED, STATUS_MSG_DESTROYED, STATUS_MSG_DISPLAYED, STATUS_MSG_ENDS};

pub const BMCON_ACTORS: [&str; 2] = ["Bmcon1", "Bmcon2"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

const MODE_WAIT: u8 = 0;
const MODE_TALK: u8 = 1;
const MODE_WALK: u8 = 2;
const MODE_TURN: u8 = 3;

/// The NPC rows (`l_npc_dat` `:45-48`), the fields the sim reads: attention
/// range and angle, walk speed and turn speed.
struct Row {
    attention_dist: f32,
    attention_angle: i16,
    walk_speed: f32,
    walk_turn: i16,
    turn_speed: i16,
}

const ROWS: [Row; 2] = [
    Row {
        attention_dist: 400.0,
        attention_angle: 20000,
        walk_speed: 3.0,
        walk_turn: 1024,
        turn_speed: 1500,
    },
    Row {
        attention_dist: 400.0,
        attention_angle: 32767,
        walk_speed: 3.0,
        walk_turn: 1024,
        turn_speed: 1500,
    },
];

/// The first talk line per NPC (`:57`, `:63`).
const TALK_MSG: [u32; 2] = [0x2A95, 0x2AFA];

const EV_2A40: u16 = 0x2A40;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Bmcon {
    pub entered: bool,
    pub refused: bool,
    pub npc_no: u8,
    pub rail: u8,
    pub mode: u8,
    pub order: i8,
    pub talking: bool,
    pub attention: bool,
    pub near_player: bool,
    pub turn_speed: i16,
    pub target_speed: f32,
    pub walk_timer: i16,
    pub path_point: u8,
    pub path_dir: i8,
    pub path_placed: bool,
    pub default_angle: i16,
    pub look_angle: i16,
    pub no_turn: bool,
    pub look_mode: i8,
    pub can_turn: bool,
    pub can_look: bool,
    pub msg_id: u32,
    pub msg_bound: bool,
    pub do_held: bool,
    pub event1: Option<usize>,
    pub event2: Option<usize>,
    pub seed: u32,
}

impl Bmcon {
    pub fn spawn(name: &str, parameters: u32, actor: &Actor) -> Self {
        // `getPrmNpcNo` reads the placement argument, which `StageActor` does
        // not carry; the two OBJNAME rows are the two NPCs (`d_stage.cpp:721-722`).
        let npc_no = if name == "Bmcon2" { 1 } else { 0 };
        Self {
            entered: false,
            refused: false,
            npc_no,
            rail: ((parameters >> 16) & 0xFF) as u8,
            mode: MODE_WAIT,
            order: 0,
            talking: false,
            attention: false,
            near_player: false,
            turn_speed: 0,
            target_speed: 0.0,
            walk_timer: 0,
            path_point: 0,
            path_dir: 1,
            path_placed: false,
            default_angle: actor.angle[1],
            look_angle: 0,
            no_turn: true,
            look_mode: 0,
            can_turn: true,
            can_look: true,
            msg_id: NO_MSG_ID,
            msg_bound: false,
            do_held: false,
            event1: None,
            event2: None,
            seed: (actor.pos.x.to_bits() ^ actor.pos.z.to_bits()) | 1,
        }
    }

    fn row(&self) -> &'static Row {
        &ROWS[usize::from(self.npc_no).min(ROWS.len() - 1)]
    }

    fn rnd(&mut self, range: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0 * range
    }

    /// `executeSetMode` (`:426-430`): the init table's answer is the new mode.
    fn set_mode(&mut self, mode: u8) {
        self.target_speed = 0.0;
        self.mode = mode;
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
    pub actor_pos: Vec3,
    pub demo_accept: bool,
    pub stories: &'a mut StoryBits,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub text: &'a mut Text<'a>,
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

#[allow(clippy::too_many_arguments)]
pub fn control(
    mut world: Env,
    mut msg: Msg,
    paths: Option<Res<StagePaths>>,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    do_intent: Res<DoIntent>,
    mut npcs: Query<(Entity, &mut Actor, &mut Bmcon), Without<Player>>,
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
            npc.event1 = list.event_index(if npc.npc_no == 0 {
                "BMCON_RESULT"
            } else {
                "BMCON_END"
            });
            npc.event2 = list.event_index(if npc.npc_no == 0 {
                "BMCON_GET_ITEM"
            } else {
                "BMCON_END2"
            });
            if npc.rail != 0xFF
                && paths
                    .as_deref()
                    .and_then(|p| p.get(usize::from(npc.rail), i32::from(actor.room)))
                    .is_none()
            {
                npc.refused = true;
            }
        }
        if npc.refused {
            continue;
        }
        let pressed = do_intent.0 && !npc.do_held;
        npc.do_held = do_intent.0;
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
            actor_pos: actor.pos,
            demo_accept,
            stories: &mut world.stories,
            list: &list,
            active: &mut active,
            text: &mut text,
        };
        if pressed && npc.attention && !npc.talking {
            npc.talking = true;
        }
        npc.attention = attention(actor, player.pos);
        check_order(npc);
        match npc.mode {
            MODE_WAIT => execute_wait(npc, ctx.stories),
            MODE_TALK => execute_talk(npc, &mut ctx),
            MODE_WALK => {
                let points = path_points(&paths, npc.rail, actor.room);
                execute_walk(npc, actor, &points);
            }
            MODE_TURN => {
                let points = path_points(&paths, npc.rail, actor.room);
                execute_turn(npc, actor, &points);
            }
            _ => {}
        }
        event_order(npc, &mut ctx);
        // The speed chase (`:356-364`).
        let step = if npc.mode == MODE_WALK { 0.3 } else { 0.1 };
        chase(&mut actor.speed_f, npc.target_speed, step);
        actor.pos += yrot_s(Vec3::new(0.0, 0.0, actor.speed_f), actor.angle[1]);
        actor.speed.y += actor.gravity;
        actor.pos.y += actor.speed.y;
    }
}

fn path_points(paths: &Option<Res<StagePaths>>, rail: u8, room: i8) -> Vec<Vec3> {
    paths
        .as_deref()
        .and_then(|p| p.get(usize::from(rail), i32::from(room)))
        .map(|path| path.points.iter().map(|p| p.pos).collect())
        .unwrap_or_default()
}

/// `chkAttention` (`:916-975`): the cone test, widened while already noticed.
fn attention(actor: &Actor, player: Vec3) -> bool {
    let distance = Vec3::new(player.x - actor.pos.x, 0.0, player.z - actor.pos.z).length();
    let angle = to_s16((player.x - actor.pos.x).atan2(player.z - actor.pos.z));
    let diff = i32::from(angle.wrapping_sub(actor.shape_angle[1]).unsigned_abs());
    distance < 400.0 && diff < 20000 && player.y > actor.pos.y - 200.0
}

/// `checkOrder` (`:529-540`).
fn check_order(npc: &mut Bmcon) {
    if npc.talking {
        npc.order = 0;
    }
}

/// `executeWait` (`:443-448`).
fn execute_wait(npc: &mut Bmcon, stories: &StoryBits) {
    if npc.talking {
        npc.set_mode(MODE_TALK);
    } else if npc.npc_no == 1 && npc.attention && !stories.test(EV_2A40) {
        npc.order = 2;
    }
}

/// `executeTalk` (`:454-468`): the box runs and its end returns to the wait.
fn execute_talk(npc: &mut Bmcon, ctx: &mut Ctx<'_>) {
    if npc.msg_id == NO_MSG_ID {
        let msg = TALK_MSG[usize::from(npc.npc_no).min(1)];
        npc.msg_id = ctx.text.message_set(msg, ctx.actor_pos);
        npc.msg_bound = false;
        return;
    }
    if !npc.msg_bound {
        npc.msg_bound = ctx.text.bound();
        return;
    }
    match ctx.text.status() {
        Some(STATUS_MSG_DISPLAYED) => {
            // The chain is the event's; the port closes on the first line.
            ctx.text.set_status(STATUS_MSG_ENDS);
        }
        Some(STATUS_BOX_CLOSED) => {
            ctx.text.set_status(STATUS_MSG_DESTROYED);
            npc.msg_id = NO_MSG_ID;
            npc.talking = false;
            npc.set_mode(MODE_WAIT);
        }
        _ => {}
    }
}

/// `executeWalk` (`:474-501`): follow the rail, turning to each point.
fn execute_walk(npc: &mut Bmcon, actor: &mut Actor, points: &[Vec3]) {
    if npc.talking || points.is_empty() {
        return;
    }
    let point = points[usize::from(npc.path_point).min(points.len() - 1)];
    if actor.pos.distance(point) < 50.0 {
        npc.path_point = (npc.path_point + 1) % points.len() as u8;
    }
    let angle = to_s16((point.x - actor.pos.x).atan2(point.z - actor.pos.z));
    npc.look_angle = angle;
    npc.default_angle = angle;
    npc.no_turn = false;
    npc.look_mode = 2;
    npc.target_speed = npc.row().walk_speed;
    add_calc_angle_s2(&mut actor.angle[1], angle, 4, npc.row().walk_turn);
}

/// `executeTurn` (`:514-528`): turn on the spot, then walk.
fn execute_turn(npc: &mut Bmcon, actor: &mut Actor, points: &[Vec3]) {
    if npc.talking || points.is_empty() {
        return;
    }
    let point = points[usize::from(npc.path_point).min(points.len() - 1)];
    let angle = to_s16((point.x - actor.pos.x).atan2(point.z - actor.pos.z));
    npc.look_angle = angle;
    npc.no_turn = false;
    npc.look_mode = 2;
    add_calc_angle_s2(&mut actor.angle[1], angle, 4, npc.row().turn_speed);
    if actor.angle[1] == angle {
        npc.set_mode(MODE_WALK);
        npc.walk_timer = 30;
    }
}

/// `eventOrder` (`:541-556`) and the event start rows of `checkOrder`.
fn event_order(npc: &mut Bmcon, ctx: &mut Ctx<'_>) {
    if npc.order == 1 || npc.order == 2 {
        if npc.order == 2
            && let Some(index) = ctx
                .list
                .events
                .iter()
                .position(|event| event.name.starts_with("TALK"))
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, ctx.entity);
        }
    } else if npc.order == 3 || npc.order == 4 {
        let index = if npc.order == 3 {
            npc.event1
        } else {
            npc.event2
        };
        if let Some(index) = index
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, ctx.entity);
        }
    }
    if ctx.demo_accept {
        return;
    }
    if npc.talking && (npc.order == 1 || npc.order == 2) {
        npc.order = 0;
    }
}

fn chase(value: &mut f32, target: f32, step: f32) {
    if (target - *value).abs() <= step {
        *value = target;
    } else if *value < target {
        *value += step;
    } else {
        *value -= step;
    }
}

fn yrot_s(v: Vec3, yaw: i16) -> Vec3 {
    let (s, c) = super::walk::from_s16(yaw).sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}
