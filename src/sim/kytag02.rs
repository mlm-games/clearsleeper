//! `kytag02_class` (`tww/src/d/actor/d_a_kytag02.cpp`): the rail-wind tag, which
//! aims the global wind along the nearest point of its room path.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::path::StagePaths;
use super::player::Player;
use super::weather::Weather;

pub const KYTAG02_ACTORS: [&str; 1] = ["ky_tag2"];

/// `windtag_move`'s path chain index (`d_a_kytag02.cpp:14-19`).
const PATH_NONE: u8 = 0xFF;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kytag02 {
    /// `(fopAcM_GetParam(this) >> 16) & 0xFF` (`:16`).
    pub path_index: u8,
}

impl Kytag02 {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            path_index: ((parameters >> 16) & 0xFF) as u8,
        }
    }
}

pub fn is_kytag02(name: &str) -> bool {
    KYTAG02_ACTORS.contains(&name)
}

/// `windtag_move` (`d_a_kytag02.cpp:71-93`) and the delete's override clear (`:122-125`),
/// rebuilt each frame: the nearest path point over the `m_nextID` chain, the wind along the
/// rail there, and the strength the point or the path names in hundredths.
pub fn control(
    paths: Option<Res<StagePaths>>,
    players: Query<&Player>,
    tags: Query<(&Actor, &Kytag02)>,
    mut weather: ResMut<Weather>,
) {
    let Some(paths) = paths.as_deref() else {
        return;
    };
    let player = players.iter().next().map_or(Vec3::ZERO, |link| link.pos);
    let mut overridden = false;
    for (actor, tag) in &tags {
        if tag.path_index == PATH_NONE {
            continue;
        }
        let room = i32::from(actor.room);
        let Some(first) = paths.get(usize::from(tag.path_index), room) else {
            continue;
        };
        // `get_nearpos_rail` (`:44-68`): the closest XZ point over the whole chain.
        let mut best = f32::MAX;
        let mut best_path = first;
        let mut best_index = 0usize;
        let mut current = first;
        loop {
            for (index, point) in current.points.iter().enumerate() {
                let delta = point.pos - player;
                let distance = (delta.x * delta.x + delta.z * delta.z).sqrt();
                if distance < best {
                    best = distance;
                    best_index = index;
                    best_path = current;
                }
            }
            if current.next_id == 0xFFFF {
                break;
            }
            let Some(next) = paths.get(usize::from(current.next_id), room) else {
                break;
            };
            current = next;
        }
        if best_index == best_path.points.len() - 1 {
            best_index -= 1;
        }
        let Some(point) = best_path.points.get(best_index) else {
            continue;
        };
        let Some(next) = best_path.points.get(best_index + 1) else {
            continue;
        };
        // `get_railwind_vec` (`:29-40`).
        let Some(direction) = (next.pos - point.pos).try_normalize() else {
            continue;
        };
        weather.wind.has_wind_vec_override = true;
        weather.wind.wind_vec = direction;
        let strength = if point.arg3 != 0xFF {
            point.arg3
        } else {
            best_path.arg0
        };
        weather.wind.wind_strength_override = f32::from(strength) / 100.0;
        overridden = true;
    }
    if !overridden {
        weather.wind.has_wind_vec_override = false;
    }
}
