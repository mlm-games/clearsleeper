//! `kytag03_class` (`tww/src/d/actor/d_a_kytag03.cpp`): the door-contrast tag.
//!
//! Ported: the stay-room switch read and the contrast flag with its colour
//! pattern (`daKytag03_Execute`, `:50-112`). Dropped: the `M_DOOR` model and its
//! park-by-the-player placement (`:16-42`, `:95-110`, shell draw), and the
//! `dEvtFlag_STAFF_ALL_e` half of the event gate (`:52`, the flag this sim does
//! not keep), so the block runs whenever no event is running.

use bevy_ecs::prelude::*;

use super::actor::Actor;
use super::door::StayRoom;
use super::flags::Switches;
use super::kytag00::EnvLight;
use super::weather::{Weather, change_colpat};
use crate::text::msgproc::MsgGameInfo;

pub const KYTAG03_ACTORS: [&str; 1] = ["ky_tag3"];

pub const NO_SWITCH: u8 = 0xFF;

/// The dark-room colour pattern the reference switches to (`:63`, `:71`).
const ON_PATTERN: u8 = 4;
const OFF_PATTERN: u8 = 0;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kytag03 {
    /// `mSwitchNo` (`:127`): parameter bits 0-7.
    pub switch_no: u8,
    /// `mbRoomActive` / `mbIsActive` (`:129-130`).
    pub room_active: bool,
    pub is_active: bool,
}

impl Kytag03 {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            switch_no: (parameters & 0xFF) as u8,
            room_active: false,
            is_active: false,
        }
    }
}

pub fn is_kytag03(name: &str) -> bool {
    KYTAG03_ACTORS.contains(&name)
}

pub fn control(
    switches: Res<Switches>,
    stay: Res<StayRoom>,
    info: Res<MsgGameInfo>,
    mut weather: ResMut<Weather>,
    mut light: ResMut<EnvLight>,
    mut tags: Query<(&Actor, &mut Kytag03)>,
) {
    if info.event_run_check() {
        return;
    }
    for (actor, mut tag) in &mut tags {
        if actor.room != stay.0 {
            continue;
        }
        tag.room_active = true;
        if tag.switch_no != NO_SWITCH && switches.test(tag.switch_no) {
            if !weather.contrast_flag {
                weather.contrast_flag = true;
                change_colpat(&weather, &mut light, ON_PATTERN);
            }
            tag.is_active = true;
        } else {
            if weather.contrast_flag {
                weather.contrast_flag = false;
                change_colpat(&weather, &mut light, OFF_PATTERN);
            }
            tag.is_active = false;
        }
    }
}
