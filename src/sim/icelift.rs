//! `daIlift_c` (`tww/src/d/actor/d_a_icelift.cpp`): the moving ice platform.
//!
//! Ported: the create-time parameter decode (`:131-146`), the way point walk
//! (`lift_normal_move`/`set_next_pnt`, `:229-299`) and the slab's top surface as a
//! ground platform the ride check reads (`movebox::ExtraPlatforms`).
//!
//! Dropped, each needing a system the port lacks: the `dBgW` registration and its
//! switch-gated attribute codes (`:148-166`), the ride callback's tilt and wave
//! (`rideCallBack` `:84-118`, `lift_wave` `:169-205`) with the quaternion slerp in
//! `_execute` (`:219-226`), and the model and shadow.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::movebox::{ExtraPlatforms, Platform};
use super::path::StagePaths;
use super::walk;

pub const ICELIFT_ACTORS: [&str; 3] = ["Yllic", "Ylsic", "Ylkic"];

/// `daIlift_c::m_max_speed` (`d_a_icelift.cpp:30`).
const MAX_SPEED: f32 = 4.0;
/// `lift_normal_move`'s own constants (`:230-234`).
const NEAR_DIST: f32 = 50.0;
const DIV: f32 = 4.0;
const STEP: f32 = 1.0;
const DECEL: f32 = 2.2;
const PATH_NONE: u8 = 0xFF;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Icelift {
    /// `mType` (`:132`): the archive pair index, `0` or `1`.
    pub kind: u8,
    /// `mPathId` (`:161`): the room path, `0xFF` for none.
    pub path_id: u8,
    /// `mSwitch` (`:176`): the switch that swaps the slab's collision attributes.
    pub switch_no: u8,
    /// `mPointIndex` / `mPathDirection` (`:163-164`).
    pub point: i8,
    pub direction: i8,
    /// `mTargetPos` (`:166-167`).
    pub target: Vec3,
    /// `mMoveState` / `mMoveTimer` / `mMoveSpeed` (`:235-238`).
    pub move_state: u8,
    pub move_timer: u16,
    pub move_speed: f32,
    /// `_create` answered `cPhs_ERROR_e` for a type past the pair (`:133-134`).
    pub refused: bool,
    /// Whether the path placement has run.
    pub placed: bool,
    /// The model's top over the actor origin and its half extents, from the
    /// actor archive's own `dzb`.
    pub top: f32,
    pub half_x: f32,
    pub half_z: f32,
}

impl Icelift {
    /// `_create`'s parameter decode (`d_a_icelift.cpp:131-146`).
    /// The archive pair `m_arcname` (`d_a_icelift.cpp:17`).
    pub fn archive_name(parameters: u32) -> Option<&'static str> {
        match parameters & 0xF {
            0 => Some("Ylsic"),
            1 => Some("Yllic"),
            _ => None,
        }
    }

    pub fn spawn(parameters: u32, background: Option<&super::collision::Collision>) -> Self {
        let kind = (parameters & 0xF) as u8;
        let (top, half_x, half_z) = background
            .and_then(super::collision::Collision::model_bounds)
            .map_or((0.0, 75.0, 75.0), |(min, max)| {
                (max.y, (max.x - min.x) * 0.5, (max.z - min.z) * 0.5)
            });
        Self {
            kind,
            path_id: ((parameters >> 4) & 0xFF) as u8,
            switch_no: ((parameters >> 12) & 0xFF) as u8,
            point: 1,
            direction: 1,
            target: Vec3::ZERO,
            move_state: 0,
            move_timer: 0,
            move_speed: 0.0,
            refused: kind >= 2,
            placed: false,
            top,
            half_x,
            half_z,
        }
    }

    /// `set_next_pnt` (`:257-290`): the next point, wrapping on a closed path and
    /// bouncing at the ends of an open one.
    fn set_next_pnt(&mut self, path: &super::path::Path) {
        if self.path_id == PATH_NONE {
            return;
        }
        self.point = self.point.wrapping_add(self.direction);
        if path.closed {
            if i32::from(self.point) > path.points.len() as i32 - 1 {
                self.point = 0;
            } else if self.point < 0 {
                self.point = path.points.len() as i8 - 1;
            }
        } else if i32::from(self.point) > path.points.len() as i32 - 1 {
            self.direction = -1;
            self.point = path.points.len() as i8 - 2;
        } else if self.point < 0 {
            self.direction = 1;
            self.point = 1;
        }
        self.target = path
            .points
            .get(self.point.max(0) as usize)
            .map_or(self.target, |point| point.pos);
    }

    /// `lift_normal_move` (`:229-255`): approach the point at a speed that ramps
    /// up, holds while far, and decays once arrived.
    fn lift_normal_move(&mut self, actor: &mut Actor, path: &super::path::Path) {
        if self.move_state == 0 {
            self.move_state = 1;
            self.move_timer = 0;
            self.set_next_pnt(path);
        }
        match self.move_state {
            1 => {
                self.move_timer = self.move_timer.wrapping_add(1);
                walk::add_calc(&mut self.move_speed, MAX_SPEED, 1.0 / DIV, STEP, 1.0);
                if self.move_speed == MAX_SPEED {
                    self.move_state = 2;
                }
            }
            2 => {
                self.move_timer = 0;
                if (actor.pos - self.target).length() < NEAR_DIST {
                    self.move_state = 3;
                }
            }
            3 => {
                self.move_timer = self.move_timer.wrapping_add(1);
                let target = MAX_SPEED / DECEL;
                walk::add_calc(&mut self.move_speed, target, STEP / DIV, STEP, STEP);
                if self.move_speed == target {
                    self.move_state = 0;
                }
            }
            _ => {}
        }
        // `cLib_addCalcPos2(&current.pos, mTargetPos, 1.0f, mMoveSpeed)`.
        let delta = self.target - actor.pos;
        let distance = delta.length();
        if distance > 0.0 {
            let step = distance.min(self.move_speed);
            actor.pos += delta / distance * step;
        }
    }
}

pub fn is_icelift(name: &str) -> bool {
    ICELIFT_ACTORS.contains(&name)
}

pub fn control(
    paths: Option<Res<StagePaths>>,
    mut lifts: Query<(Entity, &mut Actor, &mut Icelift), Without<super::player::Player>>,
    mut extra: ResMut<ExtraPlatforms>,
    mut commands: Commands,
) {
    for (entity, mut actor, mut lift) in &mut lifts {
        if lift.refused {
            let _ = commands.entity(entity).despawn();
            continue;
        }
        let path = paths
            .as_deref()
            .and_then(|paths| paths.get(usize::from(lift.path_id), i32::from(actor.room)));
        if !lift.placed {
            lift.placed = true;
            if let Some(path) = path
                && let Some(first) = path.points.first()
            {
                actor.pos = first.pos;
                if let Some(second) = path.points.get(1) {
                    lift.target = second.pos;
                }
            }
        }
        if let Some(path) = path {
            lift.lift_normal_move(&mut actor, path);
        }
        // This frame's slab surface, replaced by entity so the list stays shared.
        extra.0.retain(|platform| platform.source != Some(entity));
        extra.0.push(Platform {
            // The slab's top, not its centre.
            pos: actor.pos + Vec3::Y * lift.top,
            afloat: true,
            sink: 0.0,
            drive_x: 0.0,
            drive_z: 0.0,
            source: Some(entity),
            half_x: lift.half_x,
            half_z: lift.half_z,
        });
    }
}
