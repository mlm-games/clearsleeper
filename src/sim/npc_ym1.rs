//! `daNpc_Ym1_c` (`tww/src/d/actor/d_a_npc_ym1.cpp`): Mesa and Abe, the two
//! Windfall girls, one class serving both `Ym1` and `Ym2`.
//!
//! Ported: the type decode (`decideType` `:753-800`), the eight staff inits
//! (`init_YM1_0`..`init_YMx_error` `:104-162`), `createInit`'s dispatch and
//! gravity (`:164-231`), the message choice per staff (`getMsg_YM1_0`..
//! `getMsg_YM2_3` `:522-595`), the message chain (`next_msgStatus`
//! `:437-521`), the attention cone (`dNpc_chkAttn` `d_npc.cpp:936-950`), the
//! wait/kari/turn/NBT/sit states (`kari_1` `:865-884`, `wait_1` `:900-940`,
//! `wait_2` `:942-990`, `turn_1` `:1036-1062`, `NBTwai` `:1064-1098`, `SITwai`
//! `:1100-1126`), the talk state with its per-message event bits
//! (`talk_1` `:992-1034`), the four wait actions (`wait_action1`..
//! `wait_action4` `:1128-1230`), the ordering (`eventOrder` `:596-604`,
//! `checkOrder` `:606-618`) and the HIO's parameter rows
//! (`daNpc_Ym1_HIO_c::daNpc_Ym1_HIO_c` `:23-34`).
//!
//! Dropped, each needing a system the port lacks: the body and head models,
//! their morph and texture animations, the joint look-at and the cut-grass
//! effect; the shadows and `dSnap_RegistFig`; the collision cylinder and the
//! mass-area check; the demo actor channel; every sound; and the attention
//! judge, replaced by the cone test the port's NPCs share.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::daynight::DayNight;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{Collect, StoryBits};
use super::intent::DoIntent;
use super::player::Player;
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

pub const YM1_ACTORS: [&str; 2] = ["Ym1", "Ym2"];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;

const SUB_YM1: i8 = 1;
const SUB_YM2: i8 = 2;

/// The HIO's two rows (`:24-27`): turn speed, area radius, attention height.
const TURN_SPEED: i16 = 1600;
const AREA_RADIUS: [f32; 2] = [400.0, 0.0];
const ATTENTION_HEIGHT: f32 = 190.0;

/// The states `setStt` switches on (`:849-884`).
const ST_KARI: i8 = 1;
const ST_WAIT1: i8 = 2;
const ST_TURN: i8 = 3;
const ST_WAIT2: i8 = 4;
const ST_TALK: i8 = 5;
const ST_NBT: i8 = 6;
const ST_TALK_NBT: i8 = 7;
const ST_SEAT: i8 = 8;
const ST_TALK_SEAT: i8 = 9;
const ST_WAIT_SEAT: i8 = 10;
const ST_SIT: i8 = 11;

/// The animation id `setAnm` pairs with each state (`:350-363`), `m8AB`.
const ANM_BY_STATE: [i8; 12] = [-1, 1, 3, 3, 3, -1, 5, -1, 0, -1, 9, 10];

const EV_0520: u16 = 0x0520;
const EV_0E20: u16 = 0x0E20;
const EV_10: u16 = 0x10;
const EV_20: u16 = 0x20;
const EV_80: u16 = 0x80;
const EV_08: u16 = 0x08;
const EV_B01: u16 = 0xB01;
const EV_2904: u16 = 0x2904;
const EV_2A80: u16 = 0x2A80;
const EV_3004: u16 = 0x3004;
const EV_3140: u16 = 0x3140;
const EV_3402: u16 = 0x3402;
const EV_3540: u16 = 0x3540;
const EV_3580: u16 = 0x3580;
const EV_BFFF: u16 = 0xBFFF;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcYm1 {
    pub entered: bool,
    /// `mSubType`: `1` for `Ym1`, `2` for `Ym2`.
    pub subtype: i8,
    /// `mStaff`: the row that picks the init and the message set.
    pub staff: i8,
    pub refused: bool,
    pub state: i8,
    pub previous_state: i8,
    pub action: i8,
    pub action_state: i8,
    pub order: i8,
    /// `m8A3` talking, `m8A2` attention, `m8A5` turning, `m8A4` look mode.
    pub talking: bool,
    pub has_attention: bool,
    pub turning: bool,
    pub turn: bool,
    pub turn_target: i16,
    /// `m8AF`: the look mode.
    pub look_mode: i8,
    /// `m88E` and `mKariTimer`.
    pub timer: i16,
    pub kari_timer: i16,
    /// `mKariFlag`/`m89C`: the mass-area flag one frame late.
    pub kari_flag: bool,
    pub prev_kari: bool,
    /// `m846`: the angle the attention point was built from.
    pub rot_y: i16,
    /// `m8AB`: the animation id, which the NBT attention row tests.
    pub anim_no: i8,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub item: u8,
    pub do_held: bool,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
    pub attention_pos: Vec3,
    pub seed: u32,
}

impl NpcYm1 {
    pub fn spawn(name: &str, parameters: u32, actor: &Actor) -> Self {
        let kind = parameters & 0xFF;
        let mut subtype = -1;
        let mut staff = -1;
        match name {
            "Ym1" => {
                subtype = SUB_YM1;
                staff = match kind {
                    0 => 0,
                    1 => 1,
                    _ => -1,
                };
            }
            "Ym2" => {
                subtype = SUB_YM2;
                staff = match kind {
                    0 => 2,
                    1 => 3,
                    2 => 4,
                    3 => 5,
                    _ => -1,
                };
            }
            _ => {}
        }
        Self {
            entered: false,
            subtype,
            staff,
            refused: subtype == -1 || staff == -1,
            state: ST_WAIT1,
            previous_state: ST_WAIT1,
            action: 1,
            action_state: 0,
            order: 0,
            talking: false,
            has_attention: false,
            turning: false,
            turn: false,
            turn_target: actor.angle[1],
            look_mode: 0,
            timer: 0,
            kari_timer: 0,
            kari_flag: false,
            prev_kari: false,
            rot_y: actor.angle[1],
            anim_no: 13,
            msg_id: NO_MSG_ID,
            curr_msg: 0xFFFF_FFFF,
            msg_bound: false,
            item: 0xFF,
            do_held: false,
            initial_angle: actor.angle[1],
            initial_pos: actor.pos,
            eye_pos: actor.pos,
            attention_pos: actor.pos,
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
            ST_KARI | ST_WAIT1 | ST_TURN | ST_WAIT2 | ST_SEAT | ST_WAIT_SEAT | ST_SIT => {
                self.order = 0;
            }
            ST_TALK | ST_TALK_NBT | ST_TALK_SEAT => {
                self.order = 0;
                self.previous_state = previous;
            }
            ST_NBT => {
                self.order = 0;
                self.kari_timer = self.rnd_range(90, 180);
            }
            _ => {}
        }
        if let Some(index) = usize::try_from(state)
            .ok()
            .filter(|i| *i < ANM_BY_STATE.len())
            && ANM_BY_STATE[index] >= 0
        {
            self.anim_no = ANM_BY_STATE[index];
        }
    }

    /// `createInit`'s staff switch (`:173-210`), answering false when the row
    /// refuses to start.
    fn create_init(&mut self, stories: &StoryBits, day: bool) -> bool {
        let ok = match self.staff {
            0 => !stories.test(EV_0520),
            1 => stories.test(EV_0520),
            2 => !stories.test(EV_0520) && !stories.test(EV_0E20),
            3 => !stories.test(EV_0520) && stories.test(EV_0E20),
            4 => stories.test(EV_0520) && day,
            5 => stories.test(EV_0520) && !day,
            6 | 7 => true,
            _ => false,
        };
        if !ok {
            return false;
        }
        // The action each init sets (`:104-162`): 1 wait_action1, 4
        // wait_action4, 3 wait_action3, 2 wait_action2, 0 the demo.
        self.action = match self.staff {
            0 => 1,
            1 => 4,
            2 => 3,
            3 | 4 | 5 => 2,
            _ => 0,
        };
        true
    }

    fn black_pig(&self, stories: &StoryBits) -> bool {
        stories.reg(EV_BFFF) & 4 != 0
    }

    /// `getMsg_YM1_0` (`:522-532`).
    fn msg_ym1_0(&self, stories: &StoryBits, collect: &Collect) -> u32 {
        if collect.check(0) != 0 {
            return if stories.test(EV_10) { 0x903 } else { 0x901 };
        }
        if stories.test(EV_20) {
            return 0x8FF;
        }
        if stories.test(EV_2A80) { 0x8FD } else { 0x90A }
    }

    /// `getMsg_YM1_1` (`:533-537`).
    fn msg_ym1_1(&self, stories: &StoryBits) -> u32 {
        if stories.test(EV_2904) { 0x907 } else { 0x904 }
    }

    /// `getMsg_YM2_0` (`:538-545`).
    fn msg_ym2_0(&self, stories: &StoryBits) -> u32 {
        if self.black_pig(stories) {
            return 0xA2B + u32::from(stories.test(EV_08));
        }
        0xA29 + u32::from(stories.test(EV_80))
    }

    /// `getMsg_YM2_1` (`:546-550`).
    fn msg_ym2_1(&self, stories: &StoryBits) -> u32 {
        0xA2D + u32::from(stories.test(EV_B01))
    }

    /// `getMsg_YM2_2` (`:551-564`), shared with `YM2_3`.
    fn msg_ym2_2(&self, stories: &StoryBits, day: bool) -> u32 {
        if !stories.test(EV_3140) {
            return 0xA2F;
        }
        if !day {
            return 0xA39 + u32::from(stories.test(EV_3402));
        }
        if !stories.test(EV_3580) {
            return 0xA3B;
        }
        if !stories.test(EV_3540) { 0xA3E } else { 0xA41 }
    }

    /// `getMsg` (`:570-595`).
    fn get_msg(&self, stories: &StoryBits, collect: &Collect, day: bool) -> u32 {
        match self.staff {
            0 => self.msg_ym1_0(stories, collect),
            1 => self.msg_ym1_1(stories),
            2 => self.msg_ym2_0(stories),
            3 => self.msg_ym2_1(stories),
            4 | 5 => self.msg_ym2_2(stories, day),
            _ => 0,
        }
    }

    /// `next_msgStatus` (`:437-521`), answering true while the chain goes on.
    fn next_msg_status(&mut self, stories: &StoryBits, day: bool) -> bool {
        match self.curr_msg {
            0x8FD => self.curr_msg = 0x8FE,
            0x8FF => self.curr_msg = 0x900,
            0x901 => self.curr_msg = 0x902,
            0x90A => self.curr_msg = 0x90B,
            0x904 => self.curr_msg = 0x905,
            0x905 => self.curr_msg = 0x906,
            0x907 => self.curr_msg = 0x908,
            0x908 => {
                if stories.test(EV_3004) {
                    return false;
                }
                self.curr_msg = 0x909;
            }
            0xA2F => {
                self.curr_msg = if !day {
                    0xA30
                } else if stories.reg(EV_BFFF) != 0 {
                    if stories.test(EV_3402) { 0xA31 } else { 0xA33 }
                } else if stories.test(EV_3402) {
                    0xA37
                } else {
                    0xA35
                };
            }
            0xA31 => self.curr_msg = 0xA32,
            0xA33 => self.curr_msg = 0xA34,
            0xA35 => self.curr_msg = 0xA36,
            0xA37 => self.curr_msg = 0xA38,
            0xA3B => {
                self.curr_msg = if stories.test(EV_3402) { 0xA3C } else { 0xA3D };
            }
            0xA3E => {
                self.curr_msg = if stories.test(EV_3402) { 0xA40 } else { 0xA3F };
            }
            0xA41 => self.curr_msg = 0xA42,
            _ => return false,
        }
        true
    }

    /// `talk_1`'s message-end row (`:1004-1033`): each finished line sets its
    /// own event bit.
    fn message_end(&mut self, stories: &mut StoryBits) {
        match self.curr_msg {
            0x902 => stories.set(EV_10),
            0x906 => stories.set(EV_2904),
            0xA29 => stories.set(EV_80),
            0xA2B => stories.set(EV_08),
            0xA2D => stories.set(EV_B01),
            0xA40 => stories.set(EV_3540),
            0x8FE | 0x90B => stories.set(EV_20),
            0xA30 | 0xA32 | 0xA34 | 0xA36 | 0xA38 => stories.set(EV_3140),
            0xA3C | 0xA3D => stories.set(EV_3580),
            _ => {}
        }
        self.item = 0xFF;
        self.talking = false;
        self.timer = self.rnd_range(15, 30);
        let previous = self.previous_state;
        self.set_state(previous);
    }
}

/// `dNpc_chkAttn` (`d_npc.cpp:936-950`): the flat distance and the cone, the
/// distance and the cone widened while the NPC is already looking.
pub fn chk_attn(
    pos: Vec3,
    angle: i16,
    dest: Vec3,
    distance: f32,
    extra_distance: f32,
    width_deg: f32,
    looking: bool,
) -> bool {
    let target = to_s16((dest.x - pos.x).atan2(dest.z - pos.z));
    let flat = Vec3::new(pos.x - dest.x, 0.0, pos.z - dest.z).length();
    let mut max = distance;
    if looking {
        max += extra_distance;
    }
    let width = width_deg.clamp(0.0, 359.0);
    let limit = (width / 360.0 * 65536.0) as i32;
    let diff = i32::from(target.wrapping_sub(angle).unsigned_abs());
    flat <= max && diff <= limit
}

/// `cLib_calcTimer` (`c_lib.cpp`): decrements a timer that is running and
/// answers its old value.
pub fn calc_timer(timer: &mut i16) -> i16 {
    let old = *timer;
    if old != 0 {
        *timer = old - 1;
    }
    old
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
    pub collect: &'a Collect,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub text: &'a mut Text<'a>,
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

#[allow(clippy::too_many_arguments)]
pub fn control(
    mut world: Env,
    mut msg: Msg,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    do_intent: Res<DoIntent>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcYm1), Without<Player>>,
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
            npc.attention_pos = actor.pos;
            npc.turn_target = actor.angle[1];
            npc.rot_y = actor.angle[1];
            if npc.refused || !npc.create_init(&world.stories, day) {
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
            day,
            demo_accept,
            stories: &mut world.stories,
            collect: &world.collect,
            list: &list,
            active: &mut active,
            text: &mut text,
        };
        if pressed && npc.has_attention && !npc.talking {
            npc.talking = true;
        }
        wait_action(npc, actor, &mut ctx);
        event_order(npc, &mut ctx);
    }
}

fn wait_action(npc: &mut NpcYm1, actor: &mut Actor, ctx: &mut Ctx<'_>) {
    if npc.action_state == 0 {
        match npc.action {
            1 => npc.set_state(ST_KARI),
            2 => npc.set_state(ST_SEAT),
            3 => npc.set_state(ST_NBT),
            4 => npc.set_state(ST_SIT),
            _ => {}
        }
        npc.turning = true;
        npc.action_state = 1;
        return;
    }
    if npc.action_state == 9 {
        return;
    }
    npc.has_attention = chk_attn(
        actor.pos,
        actor.angle[1],
        ctx.player_pos,
        if npc.subtype == SUB_YM1 { 250.0 } else { 200.0 },
        50.0,
        if npc.subtype == SUB_YM1 { 120.0 } else { 92.0 },
        npc.look_mode == 1,
    );
    match npc.state {
        ST_KARI => kari(npc, actor, ctx),
        ST_WAIT1 => wait_1(npc, actor, ctx),
        ST_WAIT2 | ST_WAIT_SEAT | ST_SEAT => wait_2(npc, actor, ctx),
        ST_TURN => turn_1(npc, actor, ctx),
        ST_TALK | ST_TALK_NBT | ST_TALK_SEAT => talk_1(npc, ctx),
        ST_NBT => nbt_wait(npc, actor, ctx),
        ST_SIT => sit_wait(npc, actor, ctx),
        _ => {}
    }
    if npc.turning {
        actor.angle[1] = add_calc_angle_s(actor.angle[1], npc.turn_target, 4, TURN_SPEED, 128);
    }
}

/// `kari_1` (`:865-884`).
fn kari(npc: &mut NpcYm1, actor: &Actor, ctx: &mut Ctx<'_>) {
    if calc_timer(&mut npc.kari_timer) != 0 {
        return;
    }
    let radius = AREA_RADIUS[usize::from(npc.subtype == SUB_YM2)];
    let inside = area_in(actor.pos, ctx.player_pos, radius);
    if inside || !npc.prev_kari {
        npc.set_state(ST_WAIT1);
        npc.look_mode = 0;
        npc.turn = true;
    }
}

/// `chk_areaIN` (`:886-898`): flat distance under the radius, height under 300.
fn area_in(pos: Vec3, player: Vec3, radius: f32) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    flat < radius && (player.y - pos.y).abs() < 300.0
}

/// `wait_1` (`:900-940`).
fn wait_1(npc: &mut NpcYm1, actor: &Actor, ctx: &mut Ctx<'_>) {
    if npc.talking {
        if chk_talk(npc) {
            npc.set_state(ST_TALK);
            npc.look_mode = 1;
            npc.turn = false;
            npc.turning = false;
        }
        return;
    }
    npc.order = 2;
    npc.look_mode = 1;
    npc.turn = true;
    let radius = AREA_RADIUS[usize::from(npc.subtype == SUB_YM2)] + 50.0;
    if !area_in(actor.pos, ctx.player_pos, radius) && calc_timer(&mut npc.timer) == 0 {
        npc.set_state(ST_TURN);
        npc.look_mode = 0;
        npc.turn = true;
    }
}

/// `wait_2` (`:942-990`).
fn wait_2(npc: &mut NpcYm1, actor: &mut Actor, ctx: &mut Ctx<'_>) {
    if npc.talking {
        if chk_talk(npc) {
            npc.set_state(ST_TALK);
            npc.look_mode = 1;
            npc.turn = false;
            npc.turning = false;
        }
        return;
    }
    npc.order = 2;
    npc.look_mode = 0;
    npc.turn = true;
    let width = if npc.subtype == SUB_YM1 { 120.0 } else { 92.0 };
    let distance = if npc.subtype == SUB_YM1 { 250.0 } else { 200.0 };
    if calc_timer(&mut npc.timer) != 0 {
        npc.look_mode = 1;
    }
    if chk_attn(
        actor.pos,
        actor.angle[1],
        ctx.player_pos,
        distance,
        50.0,
        width,
        npc.look_mode == 1,
    ) {
        return;
    }
    npc.look_mode = 0;
    npc.turning = true;
}

/// `turn_1` (`:1036-1062`).
fn turn_1(npc: &mut NpcYm1, actor: &mut Actor, ctx: &mut Ctx<'_>) {
    if npc.turn_target.wrapping_sub(actor.angle[1]) == 0 {
        if npc.prev_kari {
            npc.set_state(ST_WAIT1);
            npc.look_mode = 0;
            npc.turn = true;
            npc.kari_timer = npc.rnd_range(30, 60);
        } else {
            npc.set_state(ST_WAIT2);
            npc.look_mode = 0;
            npc.turn = true;
        }
    }
    let _ = ctx;
}

/// `talk_1` (`:992-1034`): the chain runs, then the message's end row.
fn talk_1(npc: &mut NpcYm1, ctx: &mut Ctx<'_>) {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(ctx.stories, ctx.collect, ctx.day);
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
            npc.msg_id = NO_MSG_ID;
            npc.message_end(ctx.stories);
        }
        _ => {}
    }
}

/// `NBTwai` (`:1064-1098`).
fn nbt_wait(npc: &mut NpcYm1, actor: &mut Actor, ctx: &mut Ctx<'_>) {
    if npc.talking {
        if chk_talk(npc) {
            npc.set_state(ST_TALK_NBT);
            npc.look_mode = 0;
            npc.turn = true;
        }
        return;
    }
    npc.order = 2;
    npc.look_mode = 0;
    npc.turn = true;
    if npc.black_pig(ctx.stories) {
        npc.set_state(ST_SEAT);
        npc.turning = true;
        return;
    }
    if npc.anim_no == 6 {
        if npc.timer == 0 {
            npc.kari_timer = npc.rnd_range(90, 180);
        }
        return;
    }
    if calc_timer(&mut npc.timer) != 0 {
        npc.look_mode = 1;
        return;
    }
    if calc_timer(&mut npc.kari_timer) == 0 {
        npc.anim_no = 6;
    }
    let _ = actor;
}

/// `SITwai` (`:1100-1126`).
fn sit_wait(npc: &mut NpcYm1, actor: &Actor, ctx: &mut Ctx<'_>) {
    if npc.talking {
        if chk_talk(npc) {
            npc.set_state(ST_TALK);
            npc.look_mode = 1;
            npc.turn = true;
        }
        return;
    }
    npc.order = 2;
    npc.look_mode = 0;
    npc.turn = true;
    if calc_timer(&mut npc.timer) != 0 {
        npc.look_mode = 1;
    }
    if chk_attn(
        actor.pos,
        actor.angle[1],
        ctx.player_pos,
        250.0,
        50.0,
        120.0,
        npc.look_mode == 1,
    ) {
        return;
    }
    npc.look_mode = 0;
}

/// `chk_talk` (`:684-694`): the present hand-off is the talk target's; the
/// port's talkers always accept.
fn chk_talk(npc: &mut NpcYm1) -> bool {
    npc.item = 0xFF;
    true
}

/// `eventOrder`/`checkOrder` (`:596-618`).
fn event_order(npc: &mut NpcYm1, ctx: &mut Ctx<'_>) {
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
    if ctx.demo_accept {
        return;
    }
    if npc.talking && (npc.order == 1 || npc.order == 2) {
        npc.order = 0;
    }
}
