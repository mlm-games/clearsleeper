//! `daObjTnTrap_c` (`tww/src/d/actor/d_a_obj_tntrap.cpp`): the Triangle
//! Islands' trap plate, shared by `TnTrap`, `FgTrap` and `CmTrap`.
//!
//! Ported: the appear rule with its story bits and triforce count
//! (`chk_appear` `:91-139`), the event-flag transitions (`chk_event_flg`
//! `:263-300`), the seven actions with their inits (`trap_off_wait_act_proc`
//! `:404-419` .. `hide_wait_act_proc` `:528-553`, `setup_action` `:594-616`), the
//! per-frame execute (`:619-637`) and the triangle placement (`set_tri`
//! `:244-262`) over the reference's own vertex table (`:63-67`).
//!
//! Dropped, each needing a system the port lacks: the `dBgW` plate and its
//! registration; the six particles with their layer offsets; the two sounds;
//! the `break_tntrap` demos; and the ship state flag the plates and the ship
//! share, the port having no ship actor.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{Collect, StoryBits, Switches};
use super::player::Player;

pub const TNTRAP_ACTORS: [&str; 3] = ["TnTrap", "FgTrap", "CmTrap"];

const ACT_OFF_WAIT: u8 = 0;
const ACT_ON_WAIT: u8 = 1;
const ACT_DEMO_REGIST: u8 = 2;
const ACT_DEMO_WAIT: u8 = 3;
const ACT_DEMO_WAIT2: u8 = 4;
const ACT_DEMO_END: u8 = 5;
const ACT_HIDE: u8 = 6;

const TYPE_0: u8 = 0;
const TYPE_1: u8 = 1;
const TYPE_2: u8 = 2;
const TYPE_3: u8 = 3;
const TYPE_5: u8 = 5;

const SWITCH_NONE: u8 = 0xFF;
const TRAP_RANGE: f32 = 500.0;
const LAYER_HEIGHT: f32 = 90.0;

/// `l_tri_vtx` (`:63-67`).
const TRI_VTX: [Vec3; 6] = [
    Vec3::new(300.0, -70.0, 0.0),
    Vec3::new(-300.0, -70.0, 0.0),
    Vec3::new(-300.0, 55.0, 0.0),
    Vec3::new(300.0, 55.0, 0.0),
    Vec3::new(300.0, 180.0, 0.0),
    Vec3::new(-300.0, 180.0, 0.0),
];
/// `table_idx` (`:245`).
const TRI_INDEX: [[usize; 3]; 4] = [[0, 1, 2], [0, 2, 3], [3, 2, 5], [3, 5, 4]];

const EV_3A04: u16 = 0x3A04;
const EV_2C01: u16 = 0x2C01;
const EV_3B40: u16 = 0x3B40;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Trap {
    pub entered: bool,
    pub appear: bool,
    /// `mType`: the placement row the map parameter picks.
    pub kind: u8,
    pub switch_no: u8,
    pub switch2: u8,
    pub arg: u8,
    pub map_type: u8,
    pub action: u8,
    /// `mOffsetY[0]`, the layer the plate follows in the moving rooms.
    pub offset_y: f32,
    /// `mEventIdx`, resolved from the event name on entry.
    pub event_index: Option<usize>,
}

impl Trap {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            entered: false,
            appear: false,
            kind: 0,
            switch_no: (parameters & 0xFF) as u8,
            switch2: ((parameters >> 8) & 0xFF) as u8,
            arg: ((parameters >> 16) & 1) as u8,
            map_type: ((parameters >> 17) & 0x3) as u8,
            action: ACT_OFF_WAIT,
            offset_y: 0.0,
            event_index: None,
        }
    }

    /// `chk_appear` (`:91-139`).
    fn chk_appear(&mut self, stories: &StoryBits, switches: &Switches, collect: &Collect) -> bool {
        let mut result = false;
        match self.map_type {
            0 => {
                if stories.test(EV_3A04) {
                    if self.switch_no != SWITCH_NONE && switches.test(self.switch_no) {
                        if collect.triforce.count_ones() == 8 && self.arg == 0 {
                            if stories.test(EV_2C01) {
                                if self.switch2 != SWITCH_NONE && !switches.test(self.switch2) {
                                    self.kind = TYPE_2;
                                    result = true;
                                }
                            } else {
                                self.kind = TYPE_1;
                                result = true;
                            }
                        }
                    } else {
                        self.kind = TYPE_0;
                        result = true;
                    }
                }
            }
            1 => {
                if self.switch_no != SWITCH_NONE && !switches.test(self.switch_no) {
                    self.kind = TYPE_3;
                    result = true;
                }
            }
            2 => {
                if self.switch_no == SWITCH_NONE || !switches.test(self.switch_no) {
                    self.kind = TYPE_5;
                    result = true;
                }
            }
            _ => {}
        }
        result
    }

    /// `set_em_set_offsetY` (`:310-322`).
    fn set_offset(&mut self, player_eye: f32, home_y: f32) {
        if self.kind == TYPE_5 {
            let layer = ((player_eye - home_y) / 180.0).floor() as i32;
            self.offset_y = 180.0 * layer as f32;
        } else {
            self.offset_y = 0.0;
        }
    }

    /// `setup_action` (`:594-616`), the inits included.
    fn setup_action(&mut self, action: u8, player_eye: f32, home_y: f32) {
        self.action = action;
        match action {
            ACT_ON_WAIT => self.set_offset(player_eye, home_y),
            ACT_OFF_WAIT | ACT_DEMO_REGIST | ACT_DEMO_WAIT2 => self.offset_y = 0.0,
            _ => {}
        }
    }

    /// `chk_event_flg` (`:263-300`), answering `false` when the plate deletes
    /// itself.
    fn chk_event_flg(&mut self, stories: &mut StoryBits, switches: &mut Switches) -> bool {
        let mut result = true;
        match self.kind {
            TYPE_0 => {
                if self.switch_no != SWITCH_NONE && switches.test(self.switch_no) {
                    let mut action = ACT_DEMO_WAIT2;
                    if self.arg == 0 {
                        action = ACT_DEMO_REGIST;
                        stories.set(EV_3B40);
                    }
                    self.action = action;
                }
            }
            TYPE_2 => {
                if self.action == ACT_ON_WAIT {
                    self.action = ACT_DEMO_REGIST;
                }
            }
            TYPE_3 | TYPE_5 => {
                if self.switch_no != SWITCH_NONE && switches.test(self.switch_no) {
                    result = false;
                }
            }
            _ => {}
        }
        result
    }

    /// The action bodies (`:404-553`). The reference's `bool` is the collision
    /// still being set this frame (`:628-636`), not the plate's life: only
    /// `chk_event_flg` answering `false` deletes it.
    fn run_action(
        &mut self,
        player: Option<Vec3>,
        player_eye: f32,
        home: Vec3,
        switches: &Switches,
    ) -> bool {
        match self.action {
            ACT_OFF_WAIT => {
                if let Some(pos) = player
                    && flat_distance(pos, home) < TRAP_RANGE
                {
                    self.action = ACT_ON_WAIT;
                    self.set_offset(player_eye, home.y);
                }
                true
            }
            ACT_ON_WAIT => {
                if let Some(pos) = player {
                    if flat_distance(pos, home) > TRAP_RANGE {
                        self.action = ACT_OFF_WAIT;
                        self.offset_y = 0.0;
                    } else if self.kind == TYPE_5 {
                        let below = pos.y - (LAYER_HEIGHT + (home.y + self.offset_y));
                        if below.abs() > 80.0 {
                            let offset = if below > 0.0 {
                                180.0 + self.offset_y
                            } else {
                                self.offset_y - 180.0
                            };
                            if (pos.y - (LAYER_HEIGHT + (home.y + offset))).abs() <= 150.0 {
                                self.offset_y = offset;
                            }
                        }
                    }
                }
                true
            }
            ACT_DEMO_REGIST | ACT_DEMO_WAIT | ACT_DEMO_WAIT2 => true,
            ACT_DEMO_END => false,
            ACT_HIDE => {
                // `hide_wait_act_proc` (`:528-553`): the ship's own flag brings the
                // plate back; with no ship in the port the plate simply stays.
                if self.switch2 != SWITCH_NONE && switches.test(self.switch2) {
                    self.setup_action(ACT_OFF_WAIT, player_eye, home.y);
                }
                false
            }
            _ => true,
        }
    }

    /// The demo actions (`:460-527`), answering `true` when the plate deletes.
    ///
    /// The cut-name steps (`"Delete"` in `demo_wait_act_proc`, `"Delete2"` in
    /// `demo_wait2_act_proc`) belong to the demo's own script, which the port
    /// does not run; the event reaching its end stands in for them, and the
    /// second switch is written at the same point the reference writes it.
    fn demo_step(
        &mut self,
        list: &EventList,
        active: &mut ActiveEvent,
        entity: Entity,
        demo_accept: bool,
    ) -> bool {
        match self.action {
            ACT_DEMO_REGIST => {
                if self.event_index.is_none() {
                    let name = if self.kind == TYPE_2 {
                        "break_tntrap2"
                    } else {
                        "break_tntrap"
                    };
                    self.event_index = list.event_index(name);
                }
                let Some(index) = self.event_index else {
                    return false;
                };
                if demo_accept {
                    self.action = ACT_DEMO_WAIT;
                } else if active.stage_of(index).is_none() {
                    active.order(list, index, entity);
                }
                false
            }
            ACT_DEMO_WAIT | ACT_DEMO_WAIT2 => {
                if let Some(index) = self.event_index
                    && active.end_check(index)
                {
                    self.action = ACT_DEMO_END;
                }
                false
            }
            ACT_DEMO_END => match self.event_index {
                Some(index) => {
                    if active.end_check(index) {
                        active.end(index);
                        true
                    } else {
                        false
                    }
                }
                None => true,
            },
            _ => false,
        }
    }

    /// `set_tri` (`:244-262`): the four triangles the plate tests against, at
    /// the plate's own layer.
    pub fn triangles(&self, home: Vec3, angle: [i16; 3], scale: Vec3) -> [[Vec3; 3]; 4] {
        let mut out = [[Vec3::ZERO; 3]; 4];
        for (row, indices) in TRI_INDEX.iter().enumerate() {
            for (column, index) in indices.iter().enumerate() {
                let local = TRI_VTX[*index] * scale;
                out[row][column] = home + Vec3::Y * self.offset_y + rotate_xyz(local, angle);
            }
        }
        out
    }
}

fn rotate_xyz(value: Vec3, angle: [i16; 3]) -> Vec3 {
    super::sie_flag::zxy_rot_m(value, angle)
}

fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    let dx = a.x - b.x;
    let dz = a.z - b.z;
    (dx * dx + dz * dz).sqrt()
}

pub fn is_tntrap(name: &str) -> bool {
    TNTRAP_ACTORS.contains(&name)
}

pub fn control(
    mut traps: Query<(Entity, &mut Actor, &mut Trap), Without<Player>>,
    players: Query<&Actor, (With<Player>, Without<Trap>)>,
    mut stories: ResMut<StoryBits>,
    mut switches: ResMut<Switches>,
    collect: Res<Collect>,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    mut commands: Commands,
) {
    let player_actor = players.iter().next();
    let player_pos = player_actor.map(|actor| actor.pos);
    let player_eye = player_actor.map_or(0.0, |actor| actor.eye.y);
    let demo_accept = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    for (entity, mut actor, mut trap) in &mut traps {
        let trap = &mut *trap;
        let actor = &mut *actor;
        if !trap.entered {
            trap.entered = true;
            trap.appear = trap.chk_appear(&stories, &switches, &collect);
            if !trap.appear {
                let _ = commands.entity(entity).despawn();
                continue;
            }
            trap.set_offset(player_eye, actor.pos.y);
            let action = if trap.kind == TYPE_3 {
                ACT_HIDE
            } else {
                ACT_OFF_WAIT
            };
            trap.setup_action(action, player_eye, actor.pos.y);
            if trap.kind == TYPE_3 {
                continue;
            }
        }
        let collide = trap.run_action(player_pos, player_eye, actor.pos, &switches);
        let _ = collide;
        if !trap.chk_event_flg(&mut stories, &mut switches) {
            let _ = commands.entity(entity).despawn();
            continue;
        }
        if trap.demo_step(&list, &mut active, entity, demo_accept) {
            if trap.action == ACT_DEMO_END && trap.kind == TYPE_2 && trap.switch2 != SWITCH_NONE {
                // `demo_end_wait_act_proc` (`:507-527`) sets the second switch
                // just before it deletes the plate.
                switches.set(trap.switch2);
            }
            let _ = commands.entity(entity).despawn();
        }
    }
}
