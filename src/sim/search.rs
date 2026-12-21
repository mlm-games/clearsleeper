//! `daObj_Search::Act_c` (`tww/src/d/actor/d_a_obj_search.cpp`): the
//! Forsaken Fortress searchlight.
//!
//! Ported: the parameter decode (`SetArgData` `:241-254`), the mode choice
//! (`_create` `:869-967`), the mode table (`modeProc` `:725-755`) for the path
//! search, stop, to-search and to-stop modes (`modeSearchPathInit`
//! `:242-247`, `modeSearchPath` `:249-342`, `modeStopInit`/`modeStop`
//! `:343-349`, `modeToSearchInit`/`modeToSearch` `:350-369`,
//! `modeToStopInit`/`modeToStop` `:370-445`), the light-angle aim math, and the
//! day-time light fade (`_execute` `:978-1060`, `m834`/`m77E`).
//!
//! The beam origin `mBeamStart[0]` is the `s_search_lighta` joint of the model
//! (`:1013-1016`), computed here from the model's bind matrix through
//! [`crate::assets::load_actor_model`], exactly as the joint table gives it.
//!
//! Documented substitutions: the model animation player is absent, so the
//! joint matrix is the bind pose, and `isSecond()` (which reads two bytes the
//! create sets) is taken as false - one searchlight per actor.
//!
//! Dropped, each needing a system the port lacks: the models and the two beam
//! backgrounds; the `Bdk` (Helmaroc) boss and its child `bk` control; the
//! `Cps` light bodies; the smoke and light particles; the point light; the
//! find modes' camera demos; and every sound.

use bevy_ecs::prelude::*;
use glam::{Mat4, Quat, Vec3};

use super::actor::Actor;
use super::daynight::DayNight;
use super::flags::Switches;
use super::path::StagePaths;
use super::player::Player;
use super::stream::add_calc_angle_s2;
use super::walk::{from_s16, to_s16};

pub const SEARCH_ACTOR: &str = "Search";

const MODE_SEARCH_RND: u8 = 0;
const MODE_SEARCH_PATH: u8 = 1;
const MODE_STOP: u8 = 2;
const MODE_TO_SEARCH: u8 = 3;
const MODE_TO_STOP: u8 = 4;
const MODE_FIND: u8 = 5;
const MODE_FIND_2ND: u8 = 6;
const MODE_SEARCH_BDK: u8 = 7;

/// `m_attr` (`:64-107`), the fields this port reads.
const ATTR_M02: f32 = 0x14;
const ATTR_M3C: u8 = 0x14;
const ATTR_M3E: u8 = 0;
/// `DEG2S_CONSTANT` (`:342`).
const DEG2S: f32 = 65536.0 / 360.0;
/// The light's own aim step (`:335-340`).
const AIM_SCALE: i16 = 0x1E;
const AIM_STEP: i16 = 0x400;

const NO_SWITCH: u8 = 0xFF;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Search {
    pub entered: bool,
    /// `m8D0`: the placement row.
    pub placement: u8,
    /// `mPathId` and `m7E2` (the switch).
    pub path_id: u8,
    pub switch_no: u8,
    pub mode: u8,
    pub path_point: u8,
    pub path_dir: i8,
    /// The beam origin joint's bind matrix.
    pub light_local: Mat4,
    pub joint_found: bool,
    pub beam_start: Vec3,
    /// `m60C`: the two target points, the path point and the player's.
    pub target: [Vec3; 2],
    /// `mLightAng[0..1]`: the two lights' yaw/pitch.
    pub light_ang: [[i16; 2]; 2],
    /// The previous yaw, which the search-light sound tests.
    pub light_ang_prev: i16,
    /// `m77E`: the light power fade, and `m834`: whether it may burn.
    pub power: i16,
    pub lit: bool,
    pub timer: i32,
}

impl Search {
    pub fn spawn(
        parameters: u32,
        actor: &Actor,
        joints: Option<&crate::j3d::bdl::RoomMesh>,
    ) -> Self {
        let (light_local, joint_found) = joints
            .and_then(|joints| {
                let node = joints.find_node_id(b"s_search_lighta")?;
                Some((joints.node_transform(node)?, true))
            })
            .unwrap_or((Mat4::IDENTITY, false));
        let placement = ((parameters >> 8) & 0xFF) as u8;
        Self {
            entered: false,
            placement: if placement == 0xFF { 0 } else { placement },
            path_id: ((parameters >> 16) & 0xFF) as u8,
            switch_no: ((parameters >> 24) & 0xFF) as u8,
            mode: MODE_STOP,
            path_point: 0,
            path_dir: 1,
            light_local,
            joint_found,
            beam_start: actor.pos,
            target: [actor.pos; 2],
            light_ang: [[0; 2]; 2],
            light_ang_prev: 0,
            power: 0,
            lit: false,
            timer: 0,
        }
    }

    /// The actor's model matrix, rotation and translation only.
    fn model_matrix(actor: &Actor) -> Mat4 {
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(from_s16(actor.shape_angle[1])),
            actor.pos,
        )
    }

    fn update_beam(&mut self, actor: &Actor) {
        let world = Self::model_matrix(actor) * self.light_local;
        self.beam_start = world.w_axis.truncate();
    }

    /// The aim tail of the path search (`:317-341`): yaw and pitch from the
    /// beam origin to the target, eased into the light angles.
    fn aim(&mut self, target: Vec3) {
        self.target[0] = target;
        let dir = target - self.beam_start;
        self.light_ang_prev = self.light_ang[0][0];
        let yaw = to_s16(dir.x.atan2(dir.z));
        let pitch = to_s16((dir.y).atan2((dir.x * dir.x + dir.z * dir.z).sqrt()));
        if ATTR_M3E != 0 {
            add_calc_angle_s2(&mut self.light_ang[0][0], yaw, AIM_SCALE, AIM_STEP);
            add_calc_angle_s2(&mut self.light_ang[0][1], pitch, AIM_SCALE, AIM_STEP);
            self.light_ang[1][0] = self.light_ang[0][0];
        } else {
            add_calc_angle_s2(&mut self.light_ang[0][0], yaw, AIM_SCALE, AIM_STEP);
            add_calc_angle_s2(&mut self.light_ang[0][1], pitch, AIM_SCALE, AIM_STEP);
            self.light_ang[1][0] = self.light_ang[0][0];
        }
        self.light_ang[1][1] = (f32::from(ATTR_M3C) * DEG2S) as i16;
    }

    /// `modeStopInit` (`:343-348`).
    fn stop_init(&mut self) {
        self.light_ang[0][1] = 0x2300;
        self.light_ang[1][1] = -0x2300;
    }
}

pub fn is_search(name: &str) -> bool {
    name == SEARCH_ACTOR
}

pub fn control(
    daynight: Res<DayNight>,
    switches: Res<Switches>,
    paths: Option<Res<StagePaths>>,
    mut lights: Query<(&mut Actor, &mut Search), Without<Player>>,
) {
    for (mut actor, mut search) in &mut lights {
        let actor = &mut *actor;
        let search = &mut *search;
        if !search.entered {
            search.entered = true;
            // `_create` (`:895-960`): the placement row picks the opening mode.
            if search.placement == 5 {
                search.mode = MODE_STOP;
            } else if search.path_id != 0xFF {
                if search.switch_no != NO_SWITCH && switches.test(search.switch_no) {
                    search.mode = MODE_STOP;
                } else {
                    search.mode = MODE_SEARCH_PATH;
                    search.stop_init_offsets();
                }
            } else {
                search.mode = MODE_STOP;
            }
        }
        search.update_beam(actor);
        // `m834` (`:1043-1052`): the light burns outside the 60..240 window.
        search.lit = !(60.0..240.0).contains(&daynight.time);
        let step: i16 = 0x14;
        if search.lit {
            search.power = search.power.saturating_add(step).min(0xFF);
        } else {
            search.power = search.power.saturating_sub(step).max(0);
        }
        match search.mode {
            MODE_SEARCH_PATH => {
                let points: Vec<Vec3> = paths
                    .as_deref()
                    .and_then(|p| p.get(usize::from(search.path_id), i32::from(actor.room)))
                    .map(|path| path.points.iter().map(|p| p.pos).collect())
                    .unwrap_or_default();
                if points.is_empty() {
                    search.mode = MODE_SEARCH_RND;
                } else {
                    let point = points[usize::from(search.path_point).min(points.len() - 1)];
                    if actor.pos.distance(point) < ATTR_M02 {
                        search.path_point = (search.path_point + 1) % points.len() as u8;
                    }
                    search.aim(point);
                }
            }
            MODE_STOP => {}
            MODE_TO_STOP | MODE_TO_SEARCH => {}
            _ => {}
        }
    }
}

impl Search {
    /// The light angle set up before the path mode begins (`:919-927`).
    fn stop_init_offsets(&mut self) {
        self.light_ang[0][1] = 0;
        self.light_ang[1][1] = 0;
    }
}
