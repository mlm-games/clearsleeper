//! `daNpc_Bj1_c` (`tww/src/d/actor/d_a_npc_bj1.cpp`): the generic Koroks,
//! one class serving `Bj1`..`Bj9`.
//!
//! Ported: the character decode (`charDecide` `:1668-1790`), the create
//! dispatch over the five inits (`init_BJ4_0` `:160-171`, `init_BJ6_0`
//! `:172-185`, `init_BJ7_0` `:186-196`, `init_BJX_0` `:197-207`, `init_BJX_1`
//! `:208-218`, from `createInit` `:223-357`), the message choice per subtype
//! (`getMsg_BJ1_0`..`getMsg_BJ9_0` `:976-1088`, `getMsg_Corog` `:1089-1136`,
//! `getMsg` `:1137-1181`), the message chain with its bottle and beast-count
//! branches (`next_msgStatus` `:788-975`), the state table's shared rows
//! (`setStt` `:2241-2292`), the first four wait states (`wait_1`..`wait_4`
//! `:2293-2400`) and the talk state's opening (`talk_1` `:2442-2552`).
//!
//! Dropped, each needing a system the port lacks or being motion no subsystem
//! consumes: the body, prop and arm models with their joint callbacks, the
//! Korok leaf/flower morphs, the drug-pot particles and the shadows; the
//! partner actors (`mPartnerID`), the `Jbo` look-at, the flying/falling bodies
//! and the path run; the presents (`mPresentItem`) the bouquet line hands over;
//! the HIO rows per type; the demos and every sound.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{BeastNum, Collect, StoryBits};
use super::intent::DoIntent;
use super::inventory::Equipped;
use super::path::StagePaths;
use super::player::Player;
use super::weather::{self, Weather};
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

pub const BJ1_ACTORS: [&str; 9] = [
    "Bj1", "Bj2", "Bj3", "Bj4", "Bj5", "Bj6", "Bj7", "Bj8", "Bj9",
];

const NO_MSG_ID: u32 = 0xFFFF_FFFF;
const BOKOBABA_SEED: u8 = 0x46;
const EMPTY_BOTTLE_SLOT: usize = 14;
const BOTTLE_SLOTS: usize = 4;
const EMPTY_BOTTLE: u8 = 0x50;

const ST_WAIT1: i8 = 1;
const ST_TALK: i8 = 2;
const ST_WAIT2: i8 = 3;

const EV_1801: u16 = 0x1801;
const EV_1B80: u16 = 0x1B80;
const EV_2E10: u16 = 0x2E10;
const REG_9AFF: u16 = 0x9AFF;
const REG_9EFF: u16 = 0x9EFF;
const REG_98FF: u16 = 0x98FF;
const REG_96FF: u16 = 0x96FF;
const REG_97FF: u16 = 0x97FF;
const REG_99FF: u16 = 0x99FF;

/// The subtype rows (`charDecide` `:1668-1790`): name and its parameter bit.
const SUB_BJ1: i8 = 0;
const SUB_BJ2: i8 = 2;
const SUB_BJ3: i8 = 4;
const SUB_BJ4: i8 = 6;
const SUB_BJ5: i8 = 8;
const SUB_BJ6: i8 = 10;
const SUB_BJ7: i8 = 12;
const SUB_BJ8: i8 = 13;
const SUB_BJ9: i8 = 15;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct NpcBj1 {
    pub entered: bool,
    pub refused: bool,
    /// `mType`, the name row.
    pub kind: i8,
    /// `mSubType`, the name row plus the parameter bit.
    pub subtype: i8,
    pub state: i8,
    pub previous_state: i8,
    pub action: i8,
    pub action_state: i8,
    /// `m8B0`, the event order state.
    pub order: i8,
    pub talking: bool,
    pub attention: bool,
    pub look_mode: i8,
    pub look_angle: i16,
    pub no_turn: bool,
    /// `m832`/`m834`, the wait timers.
    pub timer: i16,
    pub timer2: i16,
    pub anm_no: i8,
    pub anm_end: bool,
    /// `m842`/`m843`/`m840`/`m841`: one-shot and bottle flags the bouquet line
    /// reads.
    pub flag_842: bool,
    pub flag_843: bool,
    pub flag_840: bool,
    pub flag_841: bool,
    pub present_item: u8,
    pub msg_id: u32,
    pub curr_msg: u32,
    pub msg_bound: bool,
    pub path_idx: u8,
    pub home_angle: i16,
    pub home_pos: Vec3,
    pub initial_angle: i16,
    pub initial_pos: Vec3,
    pub eye_pos: Vec3,
    pub do_held: bool,
    pub seed: u32,
}

impl NpcBj1 {
    pub fn spawn(name: &str, parameters: u32, actor: &Actor) -> Self {
        let param = (parameters & 0xFF) as i32;
        let (kind, subtype) = match name {
            "Bj1" => (0, if param == 1 { SUB_BJ1 + 1 } else { SUB_BJ1 }),
            "Bj2" => (1, if param == 1 { SUB_BJ2 + 1 } else { SUB_BJ2 }),
            "Bj3" => (2, if param == 1 { SUB_BJ3 + 1 } else { SUB_BJ3 }),
            "Bj4" => (3, if param == 1 { SUB_BJ4 + 1 } else { SUB_BJ4 }),
            "Bj5" => (4, if param == 1 { SUB_BJ5 + 1 } else { SUB_BJ5 }),
            "Bj6" => (5, if param == 1 { SUB_BJ6 + 1 } else { SUB_BJ6 }),
            "Bj7" => (6, SUB_BJ7),
            "Bj8" => (7, if param == 1 { SUB_BJ8 + 1 } else { SUB_BJ8 }),
            "Bj9" => (8, if param == 1 { SUB_BJ9 + 1 } else { SUB_BJ9 }),
            _ => (-1, -1),
        };
        Self {
            entered: false,
            refused: subtype == -1,
            kind,
            subtype,
            state: ST_WAIT1,
            previous_state: ST_WAIT1,
            action: 1,
            action_state: 0,
            order: 0,
            talking: false,
            attention: false,
            look_mode: 0,
            look_angle: 0,
            no_turn: false,
            timer: 0,
            timer2: 0,
            anm_no: 0xB,
            anm_end: false,
            flag_842: false,
            flag_843: false,
            flag_840: false,
            flag_841: false,
            present_item: 0xFF,
            msg_id: NO_MSG_ID,
            curr_msg: 0xFFFF_FFFF,
            msg_bound: false,
            path_idx: ((parameters >> 16) & 0xFF) as u8,
            home_angle: actor.angle[1],
            home_pos: actor.pos,
            initial_angle: actor.angle[1],
            initial_pos: actor.pos,
            eye_pos: actor.pos,
            do_held: false,
            seed: (actor.pos.x.to_bits() ^ actor.pos.z.to_bits()) | 1,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0
    }

    /// `createInit`'s subtype dispatch (`:316-338`).
    fn create_init(&mut self, stories: &StoryBits, collect: &Collect) -> bool {
        let farore = collect.is_symbol(super::flags::SYMBOL_FARORE);
        match self.subtype {
            6 => !farore && stories.test(EV_1801),
            10 => !farore && stories.test(EV_1801),
            12 => stories.test(EV_1801),
            0 | 2 | 4 | 8 | 13 | 15 => !farore && stories.test(EV_1801),
            1 | 3 | 5 | 7 | 9 | 11 | 14 | 16 => farore,
            _ => false,
        }
    }

    /// `setStt` (`:2241-2292`), the rows the wait/talk states read.
    fn set_state(&mut self, state: i8) {
        let previous = self.state;
        self.state = state;
        match state {
            ST_TALK => {
                self.look_mode = 1;
                self.previous_state = previous;
            }
            5 => self.timer = 0x5A,
            _ => {}
        }
    }

    /// `getMsg` (`:1137-1181`), the odd subtypes sharing the generic Korok row.
    fn get_msg(
        &mut self,
        stories: &StoryBits,
        collect: &Collect,
        weather: &Weather,
        beast: &BeastNum,
        counters: &mut Counters,
    ) -> u32 {
        match self.subtype {
            0 => {
                if !stories.test(0x604) {
                    return 0x140E;
                }
                let dir = weather::winds_dir(weather);
                if dir == 1 {
                    if !stories.test(0xC80) {
                        return 0x1412;
                    }
                    return 0x1414;
                }
                0x1410 + u32::from(stories.test(0x904))
            }
            2 => {
                if !stories.test(0x920) {
                    0x13F2
                } else {
                    0x13F4
                }
            }
            4 => {
                if !stories.test(0xC20) {
                    0x13F8
                } else {
                    0x13FA
                }
            }
            6 => {
                if !stories.test(0xC08) {
                    0x13FD
                } else {
                    0x13FF
                }
            }
            8 => {
                if !stories.test(0xC04) {
                    0x13F5
                } else {
                    0x13F7
                }
            }
            10 => {
                if !stories.test(0xC02) {
                    0x1402
                } else {
                    0x1405
                }
            }
            12 => self.msg_bj7(stories, collect),
            13 => {
                if !stories.test(0xD40) {
                    return 0x1406;
                }
                let dir = weather::winds_dir(weather);
                if dir == 7 {
                    if !stories.test(0xD10) {
                        return 0x140B;
                    }
                    return 0x140D;
                }
                0x1409 + u32::from(stories.test(0xD20))
            }
            15 => {
                if !stories.test(0xC10) {
                    0x13ED
                } else {
                    0x13F0
                }
            }
            _ => self.msg_corog(stories, collect, beast, counters),
        }
    }

    /// `getMsg_BJ7_0` (`:1033-1066`): the bouquet pot's one-shot lines first.
    fn msg_bj7(&mut self, stories: &StoryBits, collect: &Collect) -> u32 {
        if self.flag_842 {
            self.flag_842 = false;
            return 0x142B;
        }
        if self.flag_843 {
            self.flag_843 = false;
            return 0x142C;
        }
        if self.present_item == BOKOBABA_SEED {
            return if !stories.test(EV_1B80) {
                0x1422
            } else {
                0x1424
            };
        }
        if self.present_item != 0xFF {
            return 0x1421;
        }
        if collect.is_symbol(super::flags::SYMBOL_FARORE) {
            if !stories.test(0xD08) {
                return 0x1433;
            }
            if stories.test(0x1C80) {
                return if stories.test(EV_1B80) {
                    0x141E
                } else {
                    0x141F
                };
            }
            return 0x1431;
        }
        if stories.test(0xD08) {
            return if stories.test(EV_1B80) {
                0x141E
            } else {
                0x141F
            };
        }
        0x1416
    }

    /// `getMsg_Corog` (`:1089-1136`): the pot count line reads the brought register.
    fn msg_corog(
        &mut self,
        stories: &StoryBits,
        _collect: &Collect,
        _beast: &BeastNum,
        counters: &mut Counters,
    ) -> u32 {
        if stories.reg(REG_9AFF) != 0 {
            if stories.test(0x102) {
                return 0x1485 + u32::from(stories.reg(REG_99FF) != 0);
            }
            if stories.reg(REG_9EFF) == 0 {
                if stories.reg(REG_98FF) == 0 {
                    return 0x1487;
                }
                return 0x149E;
            }
            if stories.reg(REG_96FF) != 0 {
                return 0x1484;
            }
            let ones = stories.reg(REG_9EFF).count_ones() as i32;
            counters.message_count = 8 - ones;
            return 0x1482;
        }
        if stories.test(EV_2E10) {
            if stories.reg(REG_97FF) == 0 {
                return 0x1497;
            }
            return 0x1494;
        }
        if stories.reg(REG_97FF) == 0 {
            return 0x148A;
        }
        0x1494
    }

    /// `next_msgStatus` (`:788-975`), answering true while the chain runs.
    fn next_msg_status(
        &mut self,
        stories: &mut StoryBits,
        equipped: &Equipped,
        beast: &BeastNum,
    ) -> bool {
        match self.curr_msg {
            0x13ED => self.curr_msg = 0x13EE,
            0x13EE => self.curr_msg = 0x13EF,
            0x13F0 => self.curr_msg = 0x13F1,
            0x13F2 => self.curr_msg = 0x13F3,
            0x13F5 => self.curr_msg = 0x13F6,
            0x13F8 => self.curr_msg = 0x13F9,
            0x13FB => self.curr_msg = 0x13FC,
            0x13FD => self.curr_msg = 0x13FE,
            0x13FF => self.curr_msg = 0x1400,
            0x1400 => self.curr_msg = 0x1401,
            0x1402 => self.curr_msg = 0x1403,
            0x1403 => self.curr_msg = 0x1404,
            0x1406 => self.curr_msg = 0x1407,
            0x1407 => self.curr_msg = 0x1408,
            0x140B => self.curr_msg = 0x140C,
            0x140E => self.curr_msg = 0x140F,
            0x1412 => self.curr_msg = 0x1413,
            0x1414 => self.curr_msg = 0x1415,
            0x1416 => self.curr_msg = 0x1417,
            0x1417 => self.curr_msg = 0x1418,
            0x1418 => self.curr_msg = 0x1419,
            0x1419 => self.curr_msg = 0x141A,
            0x141A => self.curr_msg = 0x141B,
            0x141B => self.curr_msg = 0x141C,
            0x141C => self.curr_msg = 0x141D,
            0x141F => self.curr_msg = 0x1420,
            0x142C => self.curr_msg = 0x142D,
            0x1431 => self.curr_msg = 0x1432,
            0x1433 => self.curr_msg = 0x1417,
            0x1422 => self.curr_msg = 0x1423,
            0x1423 => {
                stories.set(EV_1B80);
                self.seed_msg_branch(equipped, beast);
            }
            0x1424 => self.seed_msg_branch(equipped, beast),
            0x1425 => self.curr_msg = 0x1426,
            0x1428 => self.curr_msg = 0x1429,
            0x142E => self.curr_msg = 0x142F,
            0x1487 => self.curr_msg = 0x1488,
            0x1488 => self.curr_msg = 0x1489,
            0x1482 => self.curr_msg = 0x1483,
            0x148A => self.curr_msg = 0x148B,
            0x148B => self.curr_msg = 0x148C,
            0x148C => self.curr_msg = 0x148D,
            0x148D => self.curr_msg = 0x148E,
            0x148E => self.curr_msg = 0x148F,
            0x148F => self.curr_msg = 0x1490,
            0x1490 => self.curr_msg = 0x1491,
            0x1491 => self.curr_msg = 0x1492,
            0x1492 => self.curr_msg = 0x1493,
            0x1497 => self.curr_msg = 0x1498,
            0x1498 => self.curr_msg = 0x1499,
            0x1499 => self.curr_msg = 0x149A,
            0x149A => self.curr_msg = 0x149B,
            0x149B => self.curr_msg = 0x149C,
            0x149C => self.curr_msg = 0x149D,
            0x1494 => self.curr_msg = 0x1495,
            0x1495 => self.curr_msg = 0x1496,
            _ => return false,
        }
        true
    }

    /// The seed branch of `:840-857`: the beast count and the bottle decide
    /// which line the Korok says.
    fn seed_msg_branch(&mut self, equipped: &Equipped, beast: &BeastNum) {
        if beast.get(0) < 4 {
            self.curr_msg = if self.flag_840 { 0x1427 } else { 0x1425 };
        } else if empty_bottle(equipped) {
            self.curr_msg = 0x1428;
        } else if self.flag_841 {
            self.curr_msg = 0x1430;
        } else {
            self.curr_msg = 0x142E;
        }
    }
}

fn empty_bottle(equipped: &Equipped) -> bool {
    (EMPTY_BOTTLE_SLOT..EMPTY_BOTTLE_SLOT + BOTTLE_SLOTS)
        .any(|slot| equipped.item(slot) == EMPTY_BOTTLE)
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
    pub demo_accept: bool,
    pub stories: &'a mut StoryBits,
    pub collect: &'a Collect,
    pub equipped: &'a Equipped,
    pub beast: &'a BeastNum,
    pub weather: &'a Weather,
    pub counters: &'a mut Counters,
    pub list: &'a EventList,
    pub active: &'a mut ActiveEvent,
    pub text: &'a mut Text<'a>,
}

#[derive(bevy_ecs::system::SystemParam)]
pub struct Env<'w> {
    pub text_flags: Res<'w, TextFlags>,
    pub stories: ResMut<'w, StoryBits>,
    pub collect: Res<'w, Collect>,
    pub equipped: Res<'w, Equipped>,
    pub beast: Res<'w, BeastNum>,
    pub weather: Res<'w, Weather>,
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

#[allow(clippy::too_many_arguments)]
pub fn control(
    mut world: Env,
    mut msg: Msg,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    do_intent: Res<DoIntent>,
    paths: Option<Res<StagePaths>>,
    mut npcs: Query<(Entity, &mut Actor, &mut NpcBj1), Without<Player>>,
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
            npc.eye_pos = actor.pos;
            npc.home_pos = actor.pos;
            let path_ok = npc.path_idx == 0xFF
                || paths
                    .as_deref()
                    .and_then(|p| p.get(usize::from(npc.path_idx), i32::from(actor.room)))
                    .is_some();
            if !path_ok || !npc.create_init(&world.stories, &world.collect) {
                npc.refused = true;
            }
        }
        if npc.refused {
            continue;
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
        let mut ctx = Ctx {
            entity,
            player_pos: player.pos,
            demo_accept,
            stories: &mut world.stories,
            collect: &world.collect,
            equipped: &world.equipped,
            beast: &world.beast,
            weather: &world.weather,
            counters: &mut world.counters,
            list: &list,
            active: &mut active,
            text: &mut text,
        };
        wait_action(npc, actor, &mut ctx);
        event_order(npc, &mut ctx);
    }
}

fn attention(pos: Vec3, angle: i16, player: Vec3) -> bool {
    let flat = Vec3::new(player.x - pos.x, 0.0, player.z - pos.z).length();
    let target = super::walk::to_s16((player.x - pos.x).atan2(player.z - pos.z));
    flat < 400.0 && i32::from(target.wrapping_sub(angle).unsigned_abs()) < 0x4000
}

fn wait_action(npc: &mut NpcBj1, actor: &mut Actor, ctx: &mut Ctx<'_>) {
    if npc.action_state == 0 {
        let state = match npc.action {
            1 => ST_WAIT1,
            2 => 5,
            3 => 6,
            4 => 7,
            _ => ST_WAIT1,
        };
        npc.set_state(state);
        npc.action_state = 1;
        return;
    }
    if npc.action_state == 9 {
        return;
    }
    match npc.state {
        ST_WAIT1 => wait_1(npc),
        ST_WAIT2 => wait_2(npc),
        ST_TALK => talk_1(npc, ctx),
        _ => {}
    }
    let _ = actor;
}

/// `wait_1` (`:2293-2326`): the event order gate, then the look row.
fn wait_1(npc: &mut NpcBj1) {
    if npc.order == 1 || npc.order >= 3 {
        return;
    }
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    npc.order = 2;
    if npc.attention {
        npc.timer = 0x3C;
    }
    if calc_timer(&mut npc.timer) != 0 {
        npc.look_mode = 1;
        npc.no_turn = false;
    } else {
        npc.look_mode = 3;
        npc.look_angle = npc.home_angle;
    }
}

/// `wait_2` (`:2327-2361`): the two timers run down toward the talk state.
fn wait_2(npc: &mut NpcBj1) {
    if npc.order == 1 || npc.order >= 3 {
        return;
    }
    if npc.talking {
        npc.set_state(ST_TALK);
        return;
    }
    npc.order = 2;
    if npc.attention {
        npc.timer = 0x3C;
        npc.timer2 = 0x5A;
    }
    if calc_timer(&mut npc.timer) != 0 {
        npc.look_mode = 1;
        npc.no_turn = false;
        return;
    }
    if calc_timer(&mut npc.timer2) == 0 {
        npc.set_state(ST_WAIT2);
    }
}

/// `talk_1` (`:2442-2552`): the box runs, then the message's own effects.
fn talk_1(npc: &mut NpcBj1, ctx: &mut Ctx<'_>) {
    if npc.msg_id == NO_MSG_ID {
        let msg = npc.get_msg(
            ctx.stories,
            ctx.collect,
            ctx.weather,
            ctx.beast,
            ctx.counters,
        );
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
            if npc.next_msg_status(ctx.stories, ctx.equipped, ctx.beast) {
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
            npc.present_item = 0xFF;
            npc.talking = false;
            let previous = npc.previous_state;
            npc.set_state(previous);
        }
        _ => {}
    }
}

/// `eventOrder`/`checkOrder`, the talk event through the port's event list.
fn event_order(npc: &mut NpcBj1, ctx: &mut Ctx<'_>) {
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

fn calc_timer(timer: &mut i16) -> i16 {
    let old = *timer;
    if old != 0 {
        *timer = old - 1;
    }
    old
}
