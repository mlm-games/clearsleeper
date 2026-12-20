//! `bl_class` (`tww/src/d/actor/d_a_bl.cpp`): the Bubble.
//!
//! Ported: the parameter decode (`daBL_Create` `:1885-2000`), the three body
//! reactions (`skull_atari_check` `:228-317`, `blue_body_atari_check`
//! `:317-547`, `red_body_atari_check` `:547-780`) as far as the port's hit model
//! carries them, the hover height (`fuwafuwa_keisan` `:790-808`), the ground pass
//! (`BG_check` `:808-822`), the line probe (`Line_check` `:822-836`), the
//! way-point scan (`way_check` `:849-878`), the move action (`action_dousa`
//! `:878-1083`), the attack (`action_kougeki` `:1083-1199`), the recoil
//! (`action_sagarimasu` `:1199-1241`) and the death flight (`action_itaiyo_ne_san`
//! `:1397-1532`), plus the execute dispatch (`:1694-1817`).
//!
//! Dropped, each needing a system the port lacks: the model and all animations,
//! the fire/smoke emitters, the enemy ice/fire wrappers, the CcD sphere (the port
//! has no row for this actor, so hits come through `HitPoints` and the player is
//! hurt by proximity), the skull carry variant (`mType & 0x80`, needs `checkCarryNow`),
//! the wind knock (`action_kaze_move`) and the hook (`action_hook_atari`).

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::carry::Carry;
use super::collision::Collision;
use super::combat::HitPoints;
use super::ground;
use super::health::Health;
use super::path::StagePaths;
use super::player::Player;
use super::walk;

pub const BL_ACTORS: [&str; 1] = ["Bubble"];

/// `m2D2` (`d_a_bl.h`): the action.
const ACT_DOUSA: u8 = 0;
const ACT_KOUGEKI: u8 = 1;
const ACT_SAGARIMASU: u8 = 2;
const ACT_ITAI: u8 = 4;

const TYPE_NONE: u8 = 0xFF;
const PATH_NONE: u8 = 0xFF;
const HOVER_TOP: f32 = 100.0;
const HOVER_WAVE: f32 = 40.0;
const HOVER_STEP: f32 = 3.0;
const HOVER_STEP_RIDDEN: f32 = 6.0;
const MAX_FALL: f32 = -55.0;
const NOTICE: f32 = 1000.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Bl {
    /// `mType` (`:2D0`): 0 red, 1 blue, with bit 7 the skull variant.
    pub kind: u8,
    /// `m2D1` (`:2D1`): a spawned (not placed) Bubble.
    pub spawned: u8,
    /// `m2E9` (`:2E9`): the room path it wanders, `0xFF` for none.
    pub path_index: u8,
    /// `mSwitch` (`:2D5`).
    pub switch_no: u8,
    /// `m2D2`: the action and `m306`: its step.
    pub state: u8,
    pub mode: u8,
    /// `mBtkMode`: whether the body is lit (the "on" material).
    pub btk_mode: u8,
    /// `m2D4`: the last hit's kind.
    pub hit_type: u8,
    /// `mHitTimer` (`:2F4`).
    pub hit_timer: i16,
    /// `m304`/`m318`/`m320`: the hover phase, height and base.
    pub bob: i16,
    pub hover_y: f32,
    pub ground: f32,
    /// `m31C`: the scale target.
    pub scale_target: f32,
    /// `m324`: the path speed (`current.angle.z` at create).
    pub path_speed: f32,
    /// `m300`: the aimed angle.
    pub aim: i16,
    /// `m2EC`: a timer the flight reads.
    pub flight_timer: i16,
    /// The last `HitPoints` value seen.
    pub seen_hp: i32,
    /// `m306` while the skull form runs (`action_normal_skull`, `:1589-1694`): `0x64` waiting
    /// to be carried, `0x65` carried, `0x66` thrown, `0x68` spent, `0` for the flying forms.
    pub skull_mode: u16,
    /// Whether the create-time setup has run.
    pub placed: bool,
}

impl Bl {
    /// `daBL_Create`'s parameter decode (`d_a_bl.cpp:1900-1930`).
    pub fn spawn(parameters: u32, angle_z: i16) -> Self {
        let mut kind = parameters as u8;
        if kind == TYPE_NONE {
            kind = 0;
        }
        let mut spawned = (parameters >> 24) as u8;
        if spawned == TYPE_NONE {
            spawned = 0;
        }
        let path_index = (parameters >> 16) as u8;
        Self {
            kind,
            spawned,
            path_index,
            switch_no: (parameters >> 8) as u8,
            state: ACT_DOUSA,
            mode: 0,
            btk_mode: 0,
            hit_type: 0,
            hit_timer: 0,
            bob: 0,
            hover_y: 0.0,
            ground: 0.0,
            scale_target: 0.0,
            path_speed: f32::from(angle_z),
            aim: 0,
            flight_timer: 0,
            seen_hp: 2,
            skull_mode: if kind & 0x80 != 0 { SKULL_WAIT } else { 0 },
            placed: false,
        }
    }
}

pub fn is_bl(name: &str) -> bool {
    BL_ACTORS.contains(&name)
}

pub fn control(
    solid: Option<Res<Collision>>,
    paths: Option<Res<StagePaths>>,
    mut health: ResMut<Health>,
    carry: Res<Carry>,
    mut bubbles: Query<(Entity, &mut Actor, &mut Bl, &HitPoints), Without<Player>>,
    players: Query<&Player>,
    mut commands: Commands,
) {
    let Some(player) = players.iter().next().copied() else {
        return;
    };
    let solid = solid.as_deref();
    for (entity, mut actor, mut bl, hit_points) in &mut bubbles {
        let bl = &mut *bl;
        let actor = &mut *actor;
        if !bl.placed {
            bl.placed = true;
            actor.speed = Vec3::ZERO;
            actor.gravity = 0.0;
            actor.scale = Vec3::ZERO;
            bl.state = ACT_DOUSA;
            bl.mode = 0;
            bl.scale_target = 0.0;
        }
        if bl.hit_timer != 0 {
            bl.hit_timer -= 1;
        }
        if bl.flight_timer != 0 {
            bl.flight_timer -= 1;
        }
        // A HitPoints drop is the body's hit (`*_body_atari_check`).
        if hit_points.0 < bl.seen_hp && bl.hit_timer == 0 {
            bl.hit_timer = 8;
            bl.hit_type = 6;
            if hit_points.0 <= 0 {
                bl.state = ACT_ITAI;
                bl.mode = 0x28;
            } else {
                bl.state = ACT_SAGARIMASU;
                bl.mode = 0x14;
            }
        }
        bl.seen_hp = hit_points.0;

        if bl.skull_mode != 0 {
            skull(bl, actor, &player, &carry, entity);
        } else {
            match bl.state {
                ACT_DOUSA => dousa(bl, actor, &player, solid, paths.as_deref()),
                ACT_KOUGEKI => kougeki(bl, actor, &player, solid),
                ACT_SAGARIMASU => sagarimasu(bl, actor),
                ACT_ITAI => itai(bl, actor, solid),
                _ => {}
            }
        }

        // The shared motion (`daBL_Execute` `:1725-1750`).
        let (sin, cos) = walk::from_s16(actor.angle[1]).sin_cos();
        actor.speed.x = sin * actor.speed_f;
        actor.speed.z = cos * actor.speed_f;
        actor.speed.y = (actor.speed.y + actor.gravity).max(MAX_FALL);
        actor.pos += actor.speed;
        actor.scale = Vec3::splat(chase(actor.scale.x, bl.scale_target, 0.3));
        if let Some(floor) = solid.and_then(|solid| solid.ground_at(actor.pos.x, actor.pos.z))
            && actor.pos.y < floor
        {
            actor.pos.y = floor;
            actor.speed.y = 0.0;
        }
        // The body's contact hurts the player (`mSph`, radius 50-60), on the
        // local hit-once timer.
        if bl.hit_timer == 0 && (player.pos - actor.pos).length() < 60.0 {
            health.damage(1);
            bl.hit_timer = 30;
        }
    }
}

/// `action_dousa` (`:878-1083`): rise out of the floor, hover, wander.
fn dousa(
    bl: &mut Bl,
    actor: &mut Actor,
    player: &Player,
    solid: Option<&Collision>,
    paths: Option<&StagePaths>,
) {
    match bl.mode {
        0 => {
            bl.bob = 0;
            if (actor.pos - player.pos).length() > NOTICE {
                return;
            }
            actor.scale = Vec3::ZERO;
            bl.mode += 1;
        }
        1 => {
            bl.scale_target = 1.5;
            walk::add_calc(&mut actor.speed.y, 10.0, 0.8, 1.0, 1.0);
            if actor.pos.y < HOVER_TOP + bl.ground {
                return;
            }
            actor.speed.y = 0.0;
            bl.mode += 1;
        }
        2 => {
            bl.mode = 5;
        }
        5 => {
            actor.scale = Vec3::splat(bl.scale_target);
            bl.hover_hover(actor, player);
            if bl.path_index != PATH_NONE
                && let Some(path) = paths
                    .and_then(|paths| paths.get(usize::from(bl.path_index), i32::from(actor.room)))
            {
                if let Some(point) = path.points.first() {
                    bl.aim =
                        walk::to_s16((point.pos.x - actor.pos.x).atan2(point.pos.z - actor.pos.z));
                }
            }
            bl.mode += 1;
        }
        6 => {
            // The way scan keeps the heading clear of walls (`way_check` `:849-878`).
            bl.aim = way_check(bl.aim, actor.pos, solid);
            actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], bl.aim, 1, 0x120, 0x120);
            actor.shape_angle[1] =
                walk::add_calc_angle_s(actor.shape_angle[1], actor.angle[1], 1, 0x400, 0x400);
            let near = (actor.pos - player.pos).length() < 400.0;
            if near {
                bl.state = ACT_KOUGEKI;
                bl.mode = 0x0A;
            }
        }
        _ => {}
    }
}

impl Bl {
    /// `fuwafuwa_keisan` (`:790-808`): the hover height over the player or the ground.
    fn hover_hover(&mut self, actor: &mut Actor, player: &Player) {
        let mut max_step = HOVER_STEP;
        if self.state == ACT_DOUSA {
            self.bob = self.bob.wrapping_add(0x3E8);
            self.hover_y = 80.0 + player.pos.y;
            self.hover_y += 10.0 * walk::from_s16(self.bob).sin();
            max_step = HOVER_STEP_RIDDEN;
        } else {
            self.bob = self.bob.wrapping_add(0x1F4);
            self.hover_y = HOVER_TOP + self.ground;
            self.hover_y += HOVER_WAVE * walk::from_s16(self.bob).sin();
        }
        actor.pos.y = chase(actor.pos.y, self.hover_y, max_step);
    }
}

/// `way_check` (`:849-878`): the first heading among eight that has no wall.
fn way_check(angle: i16, pos: Vec3, solid: Option<&Collision>) -> i16 {
    let Some(solid) = solid else {
        return angle;
    };
    let step: i16 = 0x2000;
    let mut probe = angle;
    for _ in 0..8 {
        let (sin, cos) = walk::from_s16(probe).sin_cos();
        let dest = pos + Vec3::new(sin * 300.0, 0.0, cos * 300.0);
        if solid.line_cross(pos, dest).is_none() {
            return probe;
        }
        probe = probe.wrapping_add(step);
    }
    angle
}

/// `action_kougeki` (`:1083-1199`): the lunge and bite.
fn kougeki(bl: &mut Bl, actor: &mut Actor, player: &Player, _solid: Option<&Collision>) {
    match bl.mode {
        0x0A => {
            bl.bob = 0;
            actor.speed_f = 0.0;
            bl.mode += 1;
        }
        0x0B => {
            bl.mode += 1;
        }
        0x0C => {
            actor.speed_f = 10.0;
            bl.mode += 1;
        }
        0x0D => {
            if (actor.pos - player.pos).length() > 700.0 {
                actor.speed_f = 4.0;
                bl.mode = 5;
                return;
            }
        }
        0x0E => {
            walk::add_calc(&mut actor.speed_f, 0.0, 0.5, 1.0, 1.0);
            if actor.speed_f.abs() < 0.2 {
                actor.speed_f = 0.0;
                bl.mode = 0x0F;
            }
        }
        0x0F => {
            bl.mode = 0x0C;
        }
        _ => {}
    }
    bl.aim = walk::to_s16((player.pos.x - actor.pos.x).atan2(player.pos.z - actor.pos.z));
    actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], bl.aim, 1, 0x1000, 0x1000);
    actor.shape_angle[1] =
        walk::add_calc_angle_s(actor.shape_angle[1], actor.angle[1], 1, 0x400, 0x400);
    bl.hover_hover(actor, player);
}

/// `action_normal_skull` (`d_a_bl.cpp:1589-1694`): the skull form is carried,
/// thrown and spent.
const SKULL_WAIT: u16 = 0x64;
const SKULL_CARRIED: u16 = 0x65;
const SKULL_THROWN: u16 = 0x66;
const SKULL_SPENT: u16 = 0x68;

fn skull(
    bl: &mut Bl,
    actor: &mut Actor,
    player: &Player,
    carry: &Carry,
    entity: bevy_ecs::entity::Entity,
) {
    match bl.skull_mode {
        SKULL_WAIT => {
            actor.gravity = -3.0;
            if carry.held == Some(entity) {
                actor.gravity = 0.0;
                bl.skull_mode = SKULL_CARRIED;
            }
        }
        SKULL_CARRIED => {
            actor.pos = player.pos + Vec3::new(0.0, 80.0, 0.0);
            actor.speed = Vec3::ZERO;
            if carry.held != Some(entity) {
                bl.skull_mode = SKULL_THROWN;
                if actor.speed_f > 0.0 {
                    actor.speed.y = 25.0;
                    actor.speed_f = 35.0;
                } else {
                    actor.speed = Vec3::ZERO;
                    actor.gravity = -3.0;
                    bl.skull_mode = SKULL_WAIT;
                }
            }
        }
        SKULL_THROWN => {
            actor.speed.y = (actor.speed.y + actor.gravity).max(-55.0);
            actor.pos += actor.speed;
            if actor.speed.y < 0.0 && actor.pos.y <= 0.0 {
                actor.speed = Vec3::ZERO;
                bl.skull_mode = SKULL_SPENT;
            }
        }
        SKULL_SPENT => {
            bl.skull_mode = SKULL_SPENT;
        }
        _ => {}
    }
}

/// `action_sagarimasu` (`:1199-1241`): the recoil after a hit.
fn sagarimasu(bl: &mut Bl, actor: &mut Actor) {
    match bl.mode {
        0x14 => {
            actor.speed_f = 20.0;
            if bl.hit_type == 4 || bl.hit_type == 5 {
                actor.speed_f = 60.0;
            }
            bl.mode += 1;
        }
        0x15 => {
            walk::add_calc(&mut actor.speed_f, 0.0, 0.8, 5.0, 5.0);
            if actor.speed_f < 0.1 {
                bl.state = ACT_DOUSA;
                bl.mode = 0x0A;
            }
        }
        _ => {}
    }
}

/// `action_itaiyo_ne_san` (`:1397-1532`): the death tumble.
fn itai(bl: &mut Bl, actor: &mut Actor, solid: Option<&Collision>) {
    match bl.mode {
        0x28 => {
            bl.scale_target = 1.0;
            actor.gravity = -3.0;
            bl.mode = 0x2A;
            actor.speed.y = 30.0;
            actor.speed_f = 20.0;
        }
        0x2A => {
            if ground::grounded(solid, actor.pos) {
                actor.speed.y = 15.0;
                if bl.flight_timer == 0 {
                    actor.scale = Vec3::ZERO;
                    bl.scale_target = 0.0;
                    bl.mode += 1;
                }
            }
        }
        0x2B => {
            actor.scale = Vec3::ZERO;
        }
        _ => {}
    }
}

fn chase(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else if value < target {
        value + step
    } else {
        value - step
    }
}
