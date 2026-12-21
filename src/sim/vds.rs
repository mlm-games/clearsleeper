//! `daObjVds::Act_c` (`tww/src/d/actor/d_a_obj_Vds.cpp`): the Earth Temple face
//! statue that lights its eyes from the mirror-shield switches.
//!
//! Ported: the first process from the switch (`set_first_process` `:47-52`,
//! `is_switch` `:26-30`), the two-process machine (`process_init` `:120-130`,
//! `process_main` `:131-137`, `process_off_init` `:85-96`, `process_off_main`
//! `:97-105`, `process_on_init` `:106-114`), the switch search and the
//! left/right sort (`process_common` `:138-174`), the light bookkeeping
//! (`create_point_light` `:175-187`, `execute_point_light` `:188-199`) and the
//! event state machine (`Event_init` `:205-210`, `Event_exe` `:211-229`).
//!
//! Dropped, each needing a system the port lacks: the two models, their joint
//! and tev-register animations, the deformable background and the shadow; the
//! point lights themselves (`dKy_plight_set`/`cut`), so their position and
//! power stay component data; the `Vds` demo's cut data; and the unused
//! `get_eye_set_info` (`:74-84`), whose body the reference marks as
//! reconstructed and stripped.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList};
use super::flags::Switches;
use super::player::Player;
use super::swlight::Swlight;

pub const VDS_ACTOR: &str = "Vds";

const EVENT: &str = "Vds";
const PROC_OFF: u8 = 0;
const PROC_ON: u8 = 1;
/// `execute_point_light`'s power row (`:192`).
const LIGHT_POWER: f32 = 2200.0;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Vds {
    pub entered: bool,
    /// `PRM_SW` (`:27`): the switch that lights the statue.
    pub switch_no: u8,
    pub process: u8,
    /// `mLightState`: the search, the light creation and the light run.
    pub light_state: u8,
    /// `mSwitchId`: the two `Swlight` actors, left and right.
    pub switch_ids: [Option<Entity>; 2],
    /// `mIntensity`: the shield powers the face follows.
    pub intensity: [f32; 2],
    pub event_state: u8,
    pub event_index: Option<usize>,
    pub loop_animation: bool,
    /// The two point lights' data, kept although nothing renders them.
    pub light_pos: [Vec3; 2],
    pub light_power: [f32; 2],
}

impl Vds {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            entered: false,
            switch_no: (parameters & 0xFF) as u8,
            process: PROC_OFF,
            light_state: 0,
            switch_ids: [None; 2],
            intensity: [0.0; 2],
            event_state: 0,
            event_index: None,
            loop_animation: false,
            light_pos: [Vec3::ZERO; 2],
            light_power: [0.0; 2],
        }
    }
}

pub fn is_vds(name: &str) -> bool {
    name == VDS_ACTOR
}

pub fn control(
    mut statues: Query<(Entity, &mut Actor, &mut Vds), Without<Player>>,
    swlights: Query<(Entity, &Actor, &Swlight), Without<Vds>>,
    switches: Res<Switches>,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
) {
    for (entity, mut actor, mut vds) in &mut statues {
        let vds = &mut *vds;
        let actor = &mut *actor;
        if !vds.entered {
            vds.entered = true;
            vds.event_index = list.event_index(EVENT);
            vds.process = if switches.test(vds.switch_no) {
                PROC_ON
            } else {
                PROC_OFF
            };
            if vds.process == PROC_ON {
                vds.intensity = [1.0; 2];
                vds.loop_animation = true;
            }
        }
        event_exe(vds, &list, &mut active, entity);
        // `process_common` (`:138-174`).
        match vds.light_state {
            0 => {
                vds.switch_ids = [None; 2];
                let mut slot = 0;
                for (light, _, _) in swlights.iter() {
                    if slot < 2 {
                        vds.switch_ids[slot] = Some(light);
                        slot += 1;
                    }
                }
                if let [Some(left), Some(right)] = vds.switch_ids {
                    let left_angle = swlights
                        .get(left)
                        .map(|(_, actor, _)| actor.shape_angle[1])
                        .unwrap_or(0);
                    if let (Ok(_), Ok(_)) = (swlights.get(left), swlights.get(right)) {
                        // `:157-161`: the two are swapped so index 0 is on the
                        // statue's left.
                        if left_angle.wrapping_sub(actor.shape_angle[1]) >= 0 {
                            vds.switch_ids = [Some(right), Some(left)];
                        }
                        vds.light_state = 1;
                    }
                }
            }
            1 => {
                if let [Some(left), Some(right)] = vds.switch_ids
                    && let (Ok((_, left_actor, _)), Ok((_, right_actor, _))) =
                        (swlights.get(left), swlights.get(right))
                {
                    vds.light_pos = [left_actor.pos, right_actor.pos];
                    vds.light_power = [0.0; 2];
                    vds.light_state = 2;
                }
            }
            2 => {
                for i in 0..2 {
                    vds.light_power[i] = LIGHT_POWER * vds.intensity[i];
                }
            }
            _ => {}
        }
        // `process_main` (`:131-137`).
        match vds.process {
            PROC_OFF => {
                for i in 0..2 {
                    vds.intensity[i] = vds
                        .switch_ids
                        .get(i)
                        .copied()
                        .flatten()
                        .and_then(|light| swlights.get(light).ok())
                        .map(|(_, _, swlight)| swlight.power)
                        .unwrap_or(0.0);
                }
                if switches.test(vds.switch_no) {
                    vds.process = PROC_ON;
                    vds.intensity = [1.0; 2];
                    vds.loop_animation = true;
                }
            }
            _ => {}
        }
    }
}

/// `Event_exe` (`:211-229`): orders the demo at state 1 and returns to init at
/// its end.
fn event_exe(vds: &mut Vds, list: &EventList, active: &mut ActiveEvent, entity: Entity) {
    match vds.event_state {
        1 => {
            if active
                .running_front()
                .is_some_and(|(_, stage)| stage == super::event::Stage::Play)
            {
                vds.event_state = 2;
            } else if let Some(index) = vds.event_index
                && active.stage_of(index).is_none()
            {
                active.order(list, index, entity);
            }
        }
        2 => {
            if let Some(index) = vds.event_index
                && active.end_check(index)
            {
                active.end(index);
                vds.event_state = 0;
            }
        }
        _ => {}
    }
}
