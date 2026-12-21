//! `daNpc_Kf1_c` (`tww/src/d/actor/d_a_npc_kf1.cpp`): Mila's father as the rich
//! pot-owner of the Kutani booth.
//!
//! Ported: the create gate on a path (`createInit` `:125-183`), the message
//! choice (`getMsg_KF1_0` `:425-445`) and chain (`next_msgStatus`
//! `:330-423`) over bits `0xA02`/`0xB02`/`0x2780` and register `0xBCFF`, the
//! pot search and count (`srch_Tsubo` `:594-613`, `chk_tsubo` `:1194-1206`) and
//! the event trigger they feed (`orderTsuboEvent` `:1207-1226`), the four
//! states (`setStt` `:1155-1181`, `wait_1` `:1227-1258`, `walk_1`
//! `:1259-1302`, `talk_1` `:1303-1334`, `wait_action1` `:1335-1365`), the path
//! cursor (`set_pthPoint` `:1182-1193`) and the ordering (`eventOrder`
//! `:446-470`, `checkOrder` `:471-495`).
//!
//! `dPath_c` has no decompiled body in either reference tree, so the cursor's
//! point-passed test is the port's own flat-distance threshold, documented at
//! its use.
//!
//! Dropped, each needing a system the port lacks: the model, face textures,
//! item model, morph animation and shadow; the joint look-at; every cut of the
//! three demos (`angry`, `rupee_age`, `bensyou` `:30`), which move the player,
//! spawn the rupee display and drive the Kutani camera - the cuts' visible
//! products (`create_rupee` `:614-653`, `ready_kutaniCamera` `:654-695`) spawn
//! through `fopAcM_createItemForKP2`, a channel the sim does not have; the
//! attention judge, replaced by the shared cone test; and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::daynight::DayNight;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{Collect, StoryBits, Switches};
use super::intent::DoIntent;
use super::path::StagePaths;
use super::pickup::Rupees;
use super::player::Player;
use super::tsubo::Tsubo;
use super::walk::{add_calc_angle_s, to_s16};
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

pub const KF1_ACTORS: [&str; 1] = ["Kf1"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

/// The three demo names (`:30`): angry, rupee_age, bensyou.
const EVENT_NAMES: [&str; 3] = ["angry", "rupee_age", "bensyou"];

/// The state machine (`setStt` `:1155-1181`).
const ST_NONE: i8 = 0;
const ST_WAIT: i8 = 1;
const ST_TALK: i8 = 2;
const ST_WALK: i8 = 3;

/// The HIO row (`:23`).
const TURN_RATE: i16 = 10;
const WALK_TURN_SPEED: i16 = 0x400;
const WALK_SPEED: f32 = 2.0;
const ACCELERATION: f32 = 0.2;
const ATTENTION_Y_OFFSET: f32 = 200.0;

/// The port's path cursor radius, `dPath_c` having no reference body.
const PATH_PASS_RADIUS: f32 = 30.0;

const EV_A02: u16 = 0xA02;
const EV_B02: u16 = 0xB02;
const EV_2780: u16 = 0x2780;
const EV_BCFF: u16 = 0xBCFF;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcKf1 {
    pub entered: bool,
    pub refused: bool,
    /// `mSwitch`: the switch that re-arms the pot event.
    pub switch_no: u8,
    pub path_idx: u8,
    /// The path cursor, `dPath_c`'s index and direction.
    pub path_point: u8,
    pub path_dir: i8,
    pub state: i8,
    pub previous_state: i8,
    pub action_state: i8,
    pub event_order: i8,
    pub move_timer: i32,
    pub look_timer: i32,
    pub wait_timer: i32,
    pub look_mode: i8,
    pub no_turn: bool,
    pub talking: bool,
    pub has_attention: bool,
    pub update_eye: bool,
    pub anm_index: i8,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub present_item: u8,
    pub saved_rupees: u16,
    pub broken_pots: i16,
    pub pot_count: i16,
    pub pots: [Option<Entity>; 8],
    pub gave_rupees: bool,
    pub offer_accepted: bool,
    pub event_ids: [Option<usize>; 3],
    pub do_held: bool,
    pub initial_angle: i16,
    pub eye_pos: Vec3,
    pub seed: u32,
}

impl NpcKf1 {
    pub fn spawn(parameters: u32, actor: &Actor) -> Self {
        Self {
            entered: false,
            refused: false,
            switch_no: ((parameters >> 8) & 0xFF) as u8,
            path_idx: ((parameters >> 16) & 0xFF) as u8,
            path_point: 0,
            path_dir: 1,
            state: ST_NONE,
            previous_state: ST_WAIT,
            action_state: 0,
            event_order: 0,
            move_timer: 0,
            look_timer: 0,
            wait_timer: 0,
            look_mode: 0,
            no_turn: false,
            talking: false,
            has_attention: false,
            update_eye: false,
            anm_index: 10,
            msg_id: NO_MSG_ID,
            curr_msg: 0xFFFF_FFFF,
            msg_bound: false,
            present_item: 0xFF,
            saved_rupees: 0,
            broken_pots: 0,
            pot_count: 0,
            pots: [None; 8],
            gave_rupees: false,
            offer_accepted: false,
            event_ids: [None; 3],
            do_held: false,
            initial_angle: actor.angle[1],
            eye_pos: actor.pos,
            seed: (actor.pos.x.to_bits() ^ actor.pos.z.to_bits()) | 1,
        }
    }

    fn rnd_range(&mut self, low: i32, high: i32) -> i32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let unit = ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0;
        low + ((high - low) as f32 * unit) as i32
    }

    /// `setStt` (`:1155-1181`).
    fn set_state(&mut self, state: i8) {
        let previous = self.state;
        self.state = state;
        match state {
            ST_WAIT => {
                self.event_order = 0;
                self.move_timer = self.rnd_range(60, 90);
            }
            ST_TALK => {
                self.event_order = 0;
                self.previous_state = previous;
            }
            ST_WALK => {
                self.event_order = 0;
                self.move_timer = self.rnd_range(90, 90);
            }
            _ => {}
        }
    }

    /// `set_pthPoint` (`:1182-1193`): the cursor jumps to `point` and the
    /// actor is placed on it, facing the next point.
    fn set_path_point(&mut self, actor: &mut Actor, points: &[Vec3], point: u8) {
        if points.is_empty() {
            return;
        }
        self.path_point = point;
        let index = usize::from(point).min(points.len() - 1);
        actor.pos = points[index];
        if let Some(next) = points.get(index + 1) {
            actor.angle[1] = to_s16((next.x - actor.pos.x).atan2(next.z - actor.pos.z));
        }
    }

    /// `getMsg_KF1_0` (`:425-445`).
    fn get_msg(&self, stories: &StoryBits, collect: &Collect, day: bool) -> u32 {
        if self.gave_rupees {
            return 0x1C38;
        }
        if stories.test(EV_A02) && collect.symbol & 1 == 0 {
            return 0x1C3B;
        }
        if stories.test(EV_B02) {
            let flags = stories.reg(EV_BCFF);
            if !day || !stories.test(EV_2780) || flags & 1 != 0 {
                return 0x1C26;
            }
            return 0x1C27;
        }
        0x1C21
    }

    /// `next_msgStatus` (`:330-423`): the two branches on the select row, and
    /// the pot-count line whose two endings differ by the saved purse.
    fn next_msg_status(&mut self, stories: &mut StoryBits, select: u8) -> bool {
        match self.curr_msg {
            0x1C23 => match select {
                0 => self.curr_msg = 0x1C24,
                1 => self.curr_msg = 0x1C25,
                _ => return false,
            },
            0x1C28 => match select {
                0 => self.curr_msg = 0x1C2A,
                1 => self.curr_msg = 0x1C29,
                _ => return false,
            },
            0x1C24 => {
                stories.set(EV_B02);
                return false;
            }
            0x1C2B => {
                self.offer_accepted = true;
                return false;
            }
            0x1C21 => self.curr_msg = 0x1C22,
            0x1C22 => self.curr_msg = 0x1C34,
            0x1C34 => self.curr_msg = 0x1C23,
            0x1C27 => self.curr_msg = 0x1C28,
            0x1C2A => self.curr_msg = 0x1C2B,
            0x1C30 => self.curr_msg = 0x1C31,
            0x1C2D => self.curr_msg = 0x1C2E,
            0x1C33 => {
                self.curr_msg =
                    if u32::from(self.saved_rupees) < (self.broken_pots.max(0) as u32) * 10 {
                        0x1C30
                    } else {
                        0x1C2F
                    };
            }
            0x1C36 => self.curr_msg = 0x1C37,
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
    pub player_pos: Vec3,
    pub day: bool,
    pub demo_accept: bool,
    pub stories: &'a mut StoryBits,
    pub collect: &'a Collect,
    pub switches: &'a Switches,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub text: &'a mut Text<'a>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub stories: ResMut<'w, StoryBits>,
    pub collect: Res<'w, Collect>,
    pub switches: Res<'w, Switches>,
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

#[allow(clippy::too_many_arguments)]
pub fn control(
    mut world: Env,
    mut msg: Msg,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    do_intent: Res<DoIntent>,
    paths: Option<Res<StagePaths>>,
    pots: Query<Entity, With<Tsubo>>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcKf1), Without<Player>>,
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
        let path = paths
            .as_deref()
            .and_then(|paths| paths.get(usize::from(npc.path_idx), i32::from(actor.room)));
        if !npc.entered {
            npc.entered = true;
            npc.eye_pos = actor.pos;
            for (slot, name) in EVENT_NAMES.iter().enumerate() {
                npc.event_ids[slot] = list.event_index(name);
            }
            // `createInit` (`:132-142`): the path parameter must name a real
            // path, or the actor refuses to start.
            if npc.path_idx == 0xFF || path.is_none() {
                npc.refused = true;
            } else if let Some(path) = path {
                let points: Vec<Vec3> = path.points.iter().map(|p| p.pos).collect();
                npc.set_path_point(actor, &points, 0);
            }
            if !npc.refused {
                npc.set_state(ST_WALK);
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
            day,
            demo_accept,
            stories: &mut world.stories,
            collect: &world.collect,
            switches: &world.switches,
            list: &list,
            active: &mut active,
            text: &mut text,
        };
        if pressed && npc.has_attention && !npc.talking {
            npc.talking = true;
        }
        let points: Vec<Vec3> = path
            .map(|path| path.points.iter().map(|p| p.pos).collect())
            .unwrap_or_default();
        let closed = path.map(|path| path.closed).unwrap_or(false);
        wait_action(npc, actor, &points, closed, &pots, &mut ctx);
        event_order(npc, &mut ctx);
    }
}

/// `wait_action1` (`:1335-1365`).
fn wait_action(
    npc: &mut NpcKf1,
    actor: &mut Actor,
    path_points: &[Vec3],
    path_closed: bool,
    pots: &Query<Entity, With<Tsubo>>,
    ctx: &mut Ctx<'_>,
) {
    if npc.action_state == 0 {
        npc.set_state(ST_WALK);
        npc.action_state = 1;
        return;
    }
    if npc.action_state == 9 {
        return;
    }
    npc.has_attention = attention(actor.pos, actor.angle[1], ctx.player_pos);
    match npc.state {
        ST_WAIT => npc.update_eye = wait_1(npc),
        ST_TALK => npc.update_eye = talk_1(npc, ctx),
        ST_WALK => npc.update_eye = walk_1(npc, actor, path_points, path_closed, ctx),
        _ => {}
    }
    if npc.action_state > 1 {
        order_tsubo_event(npc, pots, ctx);
    }
}

/// `chkAttention` (`:473-479`): the port's shared cone, the attention judge
/// being absent.
fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

/// `wait_1` (`:1227-1258`).
fn wait_1(npc: &mut NpcKf1) -> bool {
    if npc.talking {
        npc.set_state(ST_TALK);
        npc.look_mode = 1;
        npc.no_turn = false;
        return true;
    }
    if npc.event_order < 3 {
        npc.event_order = 2;
    }
    npc.no_turn = true;
    if npc.anm_index == 9 {
        npc.look_timer = 0;
    }
    if calc_timer(&mut npc.look_timer) == 0 {
        if npc.anm_index != 9 {
            npc.anm_index = 9;
            npc.move_timer = 0;
        }
        if calc_timer(&mut npc.move_timer) == 0 {
            npc.set_state(ST_WALK);
            return true;
        }
    }
    npc.look_mode = 0;
    true
}

/// `walk_1` (`:1259-1302`): only a closed path walks, the cursor wrapping at
/// the last point.
fn walk_1(
    npc: &mut NpcKf1,
    actor: &mut Actor,
    points: &[Vec3],
    closed: bool,
    ctx: &mut Ctx<'_>,
) -> bool {
    if points.is_empty() || !closed {
        return true;
    }
    let path_len = points.len();
    let passed = points
        .get(usize::from(npc.path_point))
        .is_some_and(|point| {
            Vec3::new(actor.pos.x - point.x, 0.0, actor.pos.z - point.z).length() < PATH_PASS_RADIUS
        });
    if passed {
        npc.path_point = (npc.path_point + 1) % path_len as u8;
    }
    let Some(point) = points.get(usize::from(npc.path_point)).copied() else {
        return true;
    };
    let target_angle = to_s16((point.x - actor.pos.x).atan2(point.z - actor.pos.z));
    actor.angle[1] = add_calc_angle_s(
        actor.angle[1],
        target_angle,
        TURN_RATE,
        WALK_TURN_SPEED,
        0x80,
    );
    let mut target = WALK_SPEED;
    if calc_timer_i32(&mut npc.move_timer) == 0 || npc.talking {
        target = 0.0;
    }
    actor.speed_f = chase(actor.speed_f, target, ACCELERATION);
    if target == 0.0 && actor.speed_f == 0.0 {
        npc.set_state(ST_WAIT);
        npc.anm_index = 9;
        return true;
    }
    if npc.event_order < 3 {
        npc.event_order = 2;
    }
    npc.look_mode = 0;
    npc.no_turn = true;
    true
}

/// `talk_1` (`:1303-1334`).
fn talk_1(npc: &mut NpcKf1, ctx: &mut Ctx<'_>) -> bool {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(ctx.stories, ctx.collect, ctx.day);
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
            let select = ctx.text.select();
            if npc.next_msg_status(ctx.stories, select) {
                ctx.text.set_status(STATUS_MSG_CONTINUES);
                let msg = npc.curr_msg;
                npc.msg_id = ctx.text.message_set(msg, npc.eye_pos);
                npc.msg_bound = false;
            } else {
                ctx.text.set_status(STATUS_MSG_ENDS);
            }
            true
        }
        Some(STATUS_BOX_CLOSED) => {
            ctx.text.set_status(STATUS_MSG_DESTROYED);
            npc.msg_id = NO_MSG_ID;
            npc.present_item = 0xFF;
            npc.talking = false;
            let previous = npc.previous_state;
            npc.set_state(previous);
            npc.anm_index = 0;
            npc.look_timer = npc.rnd_range(30, 60);
            npc.wait_timer = npc.rnd_range(15, 30);
            npc.anm_index != 4
        }
        _ => true,
    }
}

/// `orderTsuboEvent` (`:1207-1226`): a broken pot starts the bensyou demo, the
/// switch row when the story has moved on.
fn order_tsubo_event(npc: &mut NpcKf1, pots: &Query<Entity, With<Tsubo>>, ctx: &mut Ctx<'_>) {
    if npc.talking {
        return;
    }
    let alive = npc.chk_tsubo(pots);
    if !ctx.stories.test(EV_2780) {
        if npc.pot_count > alive {
            npc.event_order = 3;
        }
        return;
    }
    if npc.switch_no != 0xFF && ctx.switches.test(npc.switch_no) && npc.pot_count > alive {
        npc.event_order = 5;
    }
}

impl NpcKf1 {
    /// `chk_tsubo` (`:1194-1206`): the pots still in the world.
    fn chk_tsubo(&self, pots: &Query<Entity, With<Tsubo>>) -> i16 {
        let mut count = 0;
        for pot in self.pots.iter().flatten() {
            if pots.get(*pot).is_ok() {
                count += 1;
            }
        }
        count
    }
}

/// `cLib_calcTimer` for the `s16` timers.
fn calc_timer(timer: &mut i32) -> i32 {
    let old = *timer;
    if old != 0 {
        *timer = old - 1;
    }
    old
}

fn calc_timer_i32(timer: &mut i32) -> i32 {
    calc_timer(timer)
}

/// `cLib_chaseF`.
fn chase(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else if value < target {
        value + step
    } else {
        value - step
    }
}

/// `eventOrder` (`:446-470`) and `checkOrder` (`:471-495`).
fn event_order(npc: &mut NpcKf1, ctx: &mut Ctx<'_>) {
    if npc.event_order == 1 || npc.event_order == 2 {
        if npc.event_order == 1
            && let Some(index) = ctx
                .list
                .events
                .iter()
                .position(|event| event.name.starts_with("TALK"))
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, ctx.entity);
        }
    } else if npc.event_order >= 3 {
        let index = usize::try_from(npc.event_order - 3)
            .ok()
            .and_then(|slot| npc.event_ids.get(slot).copied().flatten());
        if let Some(index) = index
            && ctx.active.stage_of(index).is_none()
        {
            ctx.active.order(ctx.list, index, ctx.entity);
        }
    }
    if ctx.demo_accept {
        return;
    }
    if npc.talking && (npc.event_order == 1 || npc.event_order == 2) {
        npc.event_order = 0;
    }
}
