use bevy_ecs::prelude::*;

use super::collision::Collision;
use super::link_proc::{SWIM_ALLOWED, allows};
use super::player::Player;
use super::sea::Sea;
use super::water::{Water, probe};

pub const MIN_DEPTH: f32 = 90.0;
const STAND_DEPTH: f32 = 85.0;
const ENTRY_SPEED_SCALE: f32 = 0.75;
const PLUNGE_MIN_SPEED: f32 = -50.0;
/// How close to the ground still counts as standing for the water entry test.
const GROUND_SNAP: f32 = 5.0;
const BUOY_ACCEL: f32 = 6.0;
const BUOY_TERM: f32 = 9.5;
const SURFACE_ARRIVE_BASE: f32 = 40.1;
const SURFACE_ARRIVE_HIO_28: f32 = 15.0;
const SURFACE_ARRIVE: f32 = SURFACE_ARRIVE_BASE + SURFACE_ARRIVE_HIO_28;
pub const AIR_MAX: i32 = 900;
const AIR_DEEP: f32 = 175.0;

pub const SWIM_MAX_SPEED: f32 = 18.0;
pub const SWIM_DRIVE: f32 = 3.0;
pub const SWIM_TURN_SCALE: i16 = 17;
pub const SWIM_TURN_MAX: i16 = 5000;
pub const SWIM_TURN_MIN: i16 = 1200;
/// `cLib_addCalcAngleS(&current.angle.y, shape_angle.y, 2, 0x2000, 0x1000)`, `swim.inc:47`: the
/// rate the body follows the model at while the player swims.
pub const SWIM_BODY_SCALE: i16 = 2;
pub const SWIM_BODY_MAX: i16 = 0x2000;
pub const SWIM_BODY_MIN: i16 = 0x1000;
pub const SWIM_DECEL_SCALE: f32 = 0.02;
pub const SWIM_DECEL_MAX: f32 = 2.0;
pub const SWIM_DECEL_MIN: f32 = 0.5;
/// `setSpeedAndAngleSwim`, `swim.inc:84`: the speed under which a swimmer going backwards is put
/// back on the stick's own heading and stopped.
pub const SWIM_BACK_SPEED: f32 = 5.0;
/// `setShapeAngleToAtnActor`'s turn (`swim.inc:57`): scale, max step and min step.
pub const SWIM_FACE_CHASE_SCALE: i16 = 2;
pub const SWIM_FACE_CHASE_MAX: i16 = 0x2000;
pub const SWIM_FACE_CHASE_MIN: i16 = 0x800;
pub const BACKWARD_LIMIT: u16 = 0x6000;

/// The swim procs the port distinguishes: `procSwimUp` while rising, and the
/// surfaced `procSwimWait` (`d_a_player_swim.inc:183-446`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SwimProc {
    #[default]
    Up,
    Wait,
}

impl SwimProc {
    /// `daPyFlg0_UNK100` (`d_a_player_swim.inc:435-446`): the surfaced wait.
    pub fn surfaced(self) -> bool {
        self == SwimProc::Wait
    }
}

#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Swim {
    pub active: bool,
    pub proc: SwimProc,
    pub air: i32,
}

impl Swim {
    pub fn surfaced(&self) -> bool {
        self.proc.surfaced()
    }
}

pub fn control(
    water: Res<Water>,
    collision: Option<Res<Collision>>,
    proc: Option<Res<super::link_proc::LinkProc>>,
    mut swim: ResMut<Swim>,
    mut players: Query<&mut Player>,
) {
    for mut player in &mut players {
        let player = &mut *player;
        if !allows(proc.as_deref(), SWIM_ALLOWED) {
            continue;
        }
        if !swim.active && water.in_area && water.surface - player.pos.y > MIN_DEPTH {
            // `ModeFlg_MIDAIR` (`d_a_player_swim.inc:147-173`): a plunge when the
            // player was in the air, a surface float only when standing in water.
            let on_ground = collision
                .as_deref()
                .and_then(|collision| collision.ground_at(player.pos.x, player.pos.z))
                .is_some_and(|ground| player.pos.y - ground <= GROUND_SNAP);
            enter(player, &mut swim, &water, !on_ground);
        }
        if swim.active {
            keep(player, &mut swim, &water, collision.as_deref());
        }
    }
}

pub fn surface(
    sea: Option<Res<Sea>>,
    mut water: ResMut<Water>,
    swim: Res<Swim>,
    mut players: Query<&mut Player>,
) {
    for mut player in &mut players {
        let player = &mut *player;
        let (in_area, height) = probe(sea.as_deref(), player.pos.x, player.pos.z);
        water.in_area = in_area;
        water.surface = height;
        if swim.active && swim.surfaced() && in_area {
            player.pos.y = height;
            player.speed_y = 0.0;
        }
    }
}

fn enter(player: &mut Player, swim: &mut Swim, water: &Water, midair: bool) {
    swim.active = true;
    swim.proc = SwimProc::Up;
    swim.air = AIR_MAX;
    player.speed = (player.speed * ENTRY_SPEED_SCALE).min(SWIM_MAX_SPEED);
    if midair {
        player.pos.y += MIN_DEPTH;
        player.speed_y = player.speed_y.clamp(PLUNGE_MIN_SPEED, 0.0);
    } else {
        player.pos.y = water.surface;
        player.speed_y = 0.0;
        swim.proc = SwimProc::Wait;
    }
}

fn keep(player: &mut Player, swim: &mut Swim, water: &Water, collision: Option<&Collision>) {
    if !water.in_area {
        fall_out(player, swim);
        return;
    }
    let ground = collision.and_then(|collision| collision.ground_at(player.pos.x, player.pos.z));
    if let Some(ground) = ground {
        if water.surface - ground < STAND_DEPTH {
            stand_out(player, swim, water);
            return;
        }
    }
    let deep = match ground {
        Some(ground) => ground <= water.surface - AIR_DEEP,
        None => true,
    };
    if deep {
        swim.air = (swim.air - 1).max(0);
    } else {
        swim.air = AIR_MAX;
    }
    if swim.surfaced() {
        player.pos.y = water.surface;
        player.speed_y = 0.0;
        return;
    }
    if player.speed_y < BUOY_TERM {
        player.speed_y = (player.speed_y + BUOY_ACCEL).min(BUOY_TERM);
    }
    player.pos.y += player.speed_y;
    if water.surface - player.pos.y < SURFACE_ARRIVE && player.speed_y >= 0.0 {
        swim.proc = SwimProc::Wait;
        player.pos.y = water.surface;
        player.speed_y = 0.0;
    }
}

fn fall_out(player: &mut Player, swim: &mut Swim) {
    swim.active = false;
    swim.proc = SwimProc::Up;
    swim.air = 0;
    player.speed = 0.0;
    player.speed_y = 0.0;
}

fn stand_out(player: &mut Player, swim: &mut Swim, water: &Water) {
    swim.active = false;
    swim.proc = SwimProc::Up;
    swim.air = 0;
    player.pos.y = water.surface;
    player.speed_y = 0.0;
}
