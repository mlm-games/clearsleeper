//! `pt_class` (`tww/src/d/actor/d_a_pt.cpp`): the Miniblin.
//!
//! Ported: the parameter decode (`daPt_Create` `:1310-1322`), the spawn gate with
//! the camera line of sight (`pt_wait` `:703-770`), the line-probed hop path
//! (`next_pos_set` `:292-384`, `pt_move` `:384-477`), the chase with the fork
//! window (`pt_attack` `:602-702`), the post-hit tumble (`pt_koke` `:770-851`),
//! the two death flights (`pt_ples` `:851-880`, `pt_bat` `:880-925`), the water
//! check (`:925-960`) and the knockback slide of `action` (`:1041-1060`).
//!
//! Dropped, each needing a system the port lacks: the model and its btp blink,
//! brk colour and smoke emitter; the enemy ice/fire wrappers (`:1069-1090`,
//! `:1173`); the `Esa` seagull search (`:971-1010`, the actor the Miniblin aims
//! at when it exists); the HIO debug child; and the fork's frame window, which
//! needs the BCK frame the sim has no clip data for - the hit lands when the
//! attack timer runs out instead, the same outer condition (`:1121-1130`).

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::combat::HitPoints;
use super::events::{SimEvent, SimEvents};
use super::flags::Switches;
use super::ground;
use super::health::Health;
use super::player::Player;
use super::sea::Sea;
use super::walk;

pub const PT_ACTORS: [&str; 1] = ["Puti"];

/// The states `m2D2` selects (`action`, `:1018-1065`).
const ST_WAIT: i16 = 0;
const ST_MOVE: i16 = 1;
const ST_ATTACK: i16 = 2;
const ST_KOKE: i16 = 3;
const ST_PLES: i16 = 4;
const ST_BAT: i16 = 5;

/// `speed.y -= 7.0f` in the tumble and death flights (`:839`, `:895`).
const FALL_STEP: f32 = 7.0;
const MAX_FALL: f32 = -120.0;

/// `mAcchCir.SetWall(50.0f, 50.0f)` (`:1349`).
const WALL: f32 = 50.0;

const SE_PT_ATTACK: u32 = 0x592E; // <- JA_SE_CM_PT_ATTACK
const SE_PT_JUMP: u32 = 0x592D; // <- JA_SE_CM_PT_JUMP
const SE_PT_TUMBLE: u32 = 0x592F; // <- JA_SE_CM_PT_TUMBLE
const SE_PT_DAMAGE: u32 = 0x48F9; // <- JA_SE_CV_PT_DAMAGE
const SE_PT_DIE: u32 = 0x48FA; // <- JA_SE_CV_PT_DIE

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Pt {
    /// `mBehaviorType` (`:1311`), the parameter's low nibble.
    pub behavior_type: u8,
    /// `mNoticeRange` (`:1313`), the notice distance in hundreds.
    pub notice_range: u8,
    pub enable_spawn_switch: u8,
    pub disable_respawn_switch: u8,
    /// `mHide` (`:1315`).
    pub hide: bool,
    /// `mInitialSpawnDelay` from the placement's X angle (`:1316-1317`).
    pub initial_spawn_delay: i16,
    /// `m2D2` and `mMode`: the state and its step.
    pub state: i16,
    pub mode: i16,
    /// `mTimers[0..3]` (`:308-30A`).
    pub timers: [i16; 3],
    /// `m30E`: the damage cooldown (`:30E`).
    pub damage_wait: i16,
    /// `m320`/`m324`: the knockback slide and its direction (`:320-324`).
    pub knock: f32,
    pub knock_angle: i16,
    /// `m2E8`: the point the hop aims at.
    pub next_pos: Vec3,
    /// `m2CC`: the hit reaction the attack timing reads.
    pub hit_reaction: i16,
    /// The last `HitPoints` value seen, so a drop is a hit.
    pub seen_hp: i32,
    /// `m326`: the tick moved the actor, so the ground pass applies.
    pub moved: bool,
}

impl Pt {
    /// `daPt_Create`'s parameter decode (`:1310-1322`).
    pub fn spawn(parameters: u32, angle_x: i16) -> Self {
        Self {
            behavior_type: (parameters & 0xF) as u8,
            notice_range: ((parameters >> 8) & 0xFF) as u8,
            enable_spawn_switch: (parameters >> 24) as u8,
            disable_respawn_switch: ((parameters >> 16) & 0xFF) as u8,
            hide: parameters & 0x10 != 0,
            initial_spawn_delay: angle_x,
            state: ST_WAIT,
            mode: 0,
            timers: [0; 3],
            damage_wait: 0,
            knock: 0.0,
            knock_angle: 0,
            next_pos: Vec3::ZERO,
            hit_reaction: 0,
            seen_hp: 2,
            moved: false,
        }
    }

    fn notice(&self) -> f32 {
        f32::from(self.notice_range) * 100.0
    }
}

pub fn is_pt(name: &str) -> bool {
    PT_ACTORS.contains(&name)
}

fn flat(value: Vec3) -> f32 {
    (value.x * value.x + value.z * value.z).sqrt()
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

fn sea_height(sea: Option<&Sea>, pos: Vec3) -> Option<f32> {
    let sea = sea?;
    let (inside, height) = super::water::probe(Some(sea), pos.x, pos.z);
    inside.then_some(height)
}

pub fn control(
    switches: Res<Switches>,
    collision: Option<Res<Collision>>,
    sea: Option<Res<Sea>>,
    mut health: ResMut<Health>,
    mut events: ResMut<SimEvents>,
    mut miniblins: Query<(Entity, &mut Actor, &mut Pt, &HitPoints), Without<Player>>,
    players: Query<&Player>,
    mut commands: Commands,
) {
    let Some(player) = players.iter().next().copied() else {
        return;
    };
    let solid = collision.as_deref();
    for (entity, mut actor, mut pt, hit_points) in &mut miniblins {
        let pt = &mut *pt;
        let actor = &mut *actor;
        pt.moved = false;
        for timer in pt.timers.iter_mut() {
            if *timer != 0 {
                *timer -= 1;
            }
        }
        if pt.damage_wait != 0 {
            pt.damage_wait -= 1;
        }
        // `damage_check` (`:136-251`): a HitPoints drop is the hit the sphere would report.
        if hit_points.0 < pt.seen_hp && pt.damage_wait == 0 {
            pt.damage_wait = 6;
            pt.hit_reaction += 1;
            pt.knock = 110.0;
            pt.knock_angle =
                walk::to_s16((actor.pos.x - player.pos.x).atan2(actor.pos.z - player.pos.z));
            pt.state = ST_KOKE;
            pt.mode = 0;
            events.list.push(SimEvent::Se(SE_PT_DAMAGE));
        }
        pt.seen_hp = hit_points.0;

        let mut dead = false;
        match pt.state {
            ST_WAIT => wait(pt, actor, &player, &switches, solid),
            ST_MOVE => hop(pt, actor, &switches, solid),
            ST_ATTACK => attack(pt, actor, &player, &mut health, solid, &mut events),
            ST_KOKE => dead |= koke(pt, actor),
            ST_PLES => dead = ples(pt, actor),
            ST_BAT => dead = bat(pt, actor, solid),
            _ => {}
        }
        if !dead {
            dead |= water_check(pt, actor, sea.as_deref());
        }
        // The knockback slide (`action` `:1041-1060`).
        if pt.knock > 0.01 {
            let (sin, cos) = walk::from_s16(pt.knock_angle).sin_cos();
            actor.pos.x -= sin * pt.knock;
            actor.pos.z -= cos * pt.knock;
            walk::add_calc(&mut pt.knock, 0.0, 1.0, 7.0, 7.0);
        }
        // `daPt_Execute`'s ground pass (`:1105-1145`).
        if pt.moved {
            if let Some(floor) = solid.and_then(|solid| solid.ground_at(actor.pos.x, actor.pos.z))
                && actor.pos.y < floor
            {
                actor.pos.y = floor;
                actor.speed.y = 0.0;
            }
        }
        actor.shape_angle = actor.angle;
        if dead {
            events.list.push(SimEvent::Se(SE_PT_DIE));
            let _ = commands.entity(entity).despawn();
        }
    }
}

/// `pt_wait` (`:703-770`): the spawn gate and the notice line of sight.
fn wait(
    pt: &mut Pt,
    actor: &mut Actor,
    player: &Player,
    switches: &Switches,
    solid: Option<&Collision>,
) {
    if pt.initial_spawn_delay != 0 {
        pt.initial_spawn_delay -= 1;
        return;
    }
    if pt.enable_spawn_switch != 0xFF && !switches.test(pt.enable_spawn_switch) {
        return;
    }
    if pt.disable_respawn_switch != 0xFF && switches.test(pt.disable_respawn_switch) {
        return;
    }
    if (player.pos - actor.pos).length() >= pt.notice() {
        return;
    }
    let mut pos = actor.pos;
    pos.y += 100.0;
    let eye = player.pos + Vec3::Y * 60.0;
    let unseen = solid.is_some_and(|solid| solid.line_cross(eye, pos).is_some());
    if !pt.hide || unseen {
        pt.state = ST_MOVE;
        pt.mode = 0;
        pt.hide = false;
    }
}

/// `next_pos_set` (`:292-384`): three probes out of the actor's angles pick the hop target.
fn next_pos_set(
    pt: &mut Pt,
    actor: &mut Actor,
    switches: &Switches,
    solid: Option<&Collision>,
) -> bool {
    let Some(solid) = solid else {
        return false;
    };
    let mut angle_y = actor.angle[1];
    if actor.angle[0] < 0x2000 && actor.angle[0] > -0x2000 {
        if pt.timers[1] != 0
            || (pt.enable_spawn_switch != 0xFF && !switches.test(pt.enable_spawn_switch))
            || (pt.disable_respawn_switch != 0xFF && switches.test(pt.disable_respawn_switch))
        {
            angle_y = angle_y.wrapping_add(-0x8000);
        }
    }
    let rotate = |local: Vec3| -> Vec3 {
        let (sin_y, cos_y) = walk::from_s16(angle_y).sin_cos();
        let (sin_x, cos_x) = walk::from_s16(actor.angle[0]).sin_cos();
        let y = local.y * cos_x - local.z * sin_x;
        let z = local.y * sin_x + local.z * cos_x;
        Vec3::new(local.x * cos_y + z * sin_y, y, -local.x * sin_y + z * cos_y)
    };
    let p0 = actor.pos + rotate(Vec3::new(0.0, 200.0, 200.0));
    if let Some(hit) = solid.line_cross(actor.pos, p0) {
        pt.next_pos = hit.point + rotate(Vec3::new(0.0, -2.0, -2.0));
        return true;
    }
    let p1 = actor.pos + rotate(Vec3::new(0.0, -400.0, 200.0));
    if let Some(hit) = solid.line_cross(p0, p1) {
        pt.next_pos = hit.point + rotate(Vec3::new(0.0, 2.0, 0.0));
        return true;
    }
    let p2 = actor.pos + rotate(Vec3::new(0.0, -50.0, -50.0));
    if let Some(hit) = solid.line_cross(p1, p2) {
        pt.next_pos = hit.point + rotate(Vec3::new(0.0, 0.0, 2.0));
        return true;
    }
    false
}

/// `pt_move` (`:384-477`): hop to the next point.
fn hop(pt: &mut Pt, actor: &mut Actor, switches: &Switches, solid: Option<&Collision>) {
    match pt.mode {
        0 => {
            if next_pos_set(pt, actor, switches, solid) {
                pt.mode = 1;
                let delta = pt.next_pos - actor.pos;
                pt.timers[0] = (0.1 * delta.length()).min(50.0) as i16;
            } else {
                pt.state = ST_ATTACK;
                pt.mode = 0;
            }
        }
        1 => {
            let delta = pt.next_pos - actor.pos;
            actor.angle[1] = walk::to_s16(delta.x.atan2(delta.z));
            actor.angle[0] = walk::to_s16(-delta.y.atan2(flat(delta)));
            if delta.length() < 30.0 {
                pt.mode = 2;
                pt.timers[0] = 2;
            } else {
                let (sin, cos) = walk::from_s16(actor.angle[1]).sin_cos();
                let (sin_p, cos_p) = walk::from_s16(actor.angle[0]).sin_cos();
                actor.pos += Vec3::new(20.0 * sin * cos_p, 20.0 * sin_p, 20.0 * cos * cos_p);
            }
        }
        2 => {
            actor.pos.x = chase(actor.pos.x, pt.next_pos.x, actor.speed.x.abs());
            actor.pos.y = chase(actor.pos.y, pt.next_pos.y, actor.speed.y.abs());
            actor.pos.z = chase(actor.pos.z, pt.next_pos.z, actor.speed.z.abs());
            if pt.timers[0] == 0 {
                pt.mode = 0;
            }
        }
        _ => {}
    }
    pt.moved = true;
}

/// `pt_attack` (`:602-702`): run at the player and swing the fork.
fn attack(
    pt: &mut Pt,
    actor: &mut Actor,
    player: &Player,
    health: &mut Health,
    solid: Option<&Collision>,
    events: &mut SimEvents,
) {
    let delta = player.pos - actor.pos;
    let dist = delta.length();
    let angle = walk::to_s16(delta.x.atan2(delta.z));
    actor.angle[1] = walk::add_calc_angle_s(actor.angle[1], angle, 4, 0x800, 0x800);
    actor.angle[0] = walk::add_calc_angle_s(actor.angle[0], 0, 2, 0x1000, 0x1000);
    actor.angle[2] = walk::add_calc_angle_s(actor.angle[2], 0, 2, 0x1000, 0x1000);
    match pt.mode {
        0 => {
            if pt.timers[0] == 0 {
                pt.mode = 1;
            }
            actor.speed = Vec3::ZERO;
        }
        1 => {
            if ground::grounded(solid, actor.pos) {
                pt.mode = 2;
                actor.speed = Vec3::ZERO;
                actor.speed_f = 0.0;
                events.list.push(SimEvent::Se(SE_PT_JUMP));
            }
        }
        2 => {
            walk::add_calc(&mut actor.speed_f, 20.0, 1.0, 4.0, 4.0);
            let (sin, cos) = walk::from_s16(actor.angle[1]).sin_cos();
            actor.speed.x = sin * actor.speed_f;
            actor.speed.z = cos * actor.speed_f;
            if dist < 300.0 {
                pt.timers[2] = pt.hit_reaction * 3 + 10;
                pt.mode = 3;
            }
        }
        3 => {
            actor.speed.x *= 0.8;
            actor.speed.z *= 0.8;
            if pt.timers[2] == 0 {
                // The fork's frame window (`:1121-1130`) has no clip here; the hit
                // lands as the window's outer condition ends.
                if dist < 80.0 && pt.damage_wait == 0 {
                    health.damage(1);
                    pt.damage_wait = 30;
                }
                events.list.push(SimEvent::Se(SE_PT_ATTACK));
                pt.mode = 1;
            }
        }
        _ => {}
    }
    actor.pos += actor.speed;
    actor.speed.y = (actor.speed.y - FALL_STEP).max(MAX_FALL);
    pt.moved = true;
    if ground::grounded(solid, actor.pos) && dist > 700.0 {
        pt.state = ST_MOVE;
        pt.mode = 0;
    }
}

/// `pt_koke` (`:770-851`): the tumble after a hit.
fn koke(pt: &mut Pt, actor: &mut Actor) -> bool {
    actor.angle[0] = walk::add_calc_angle_s(actor.angle[0], 0, 2, 0x2000, 0x2000);
    actor.angle[2] = walk::add_calc_angle_s(actor.angle[2], 0, 2, 0x2000, 0x2000);
    match pt.mode {
        0 => {
            pt.mode = 4;
            pt.timers[0] = 0;
            actor.speed.y = 25.0;
        }
        4 | 5 => {
            if pt.timers[0] == 1 {
                pt.state = ST_MOVE;
                pt.mode = 0;
            }
        }
        11 => {
            actor.angle[1] = actor.angle[1].wrapping_add(0x400);
            if pt.knock < 0.05 {
                pt.mode = 12;
                pt.timers[0] = 30;
            }
        }
        12 => {
            if pt.timers[0] == 0 {
                pt.state = ST_MOVE;
                pt.mode = 0;
            }
        }
        _ => {}
    }
    actor.pos.y += actor.speed.y;
    actor.speed.y -= FALL_STEP;
    pt.moved = true;
    false
}

/// `pt_ples` (`:851-880`): the shrinking death.
fn ples(pt: &mut Pt, actor: &mut Actor) -> bool {
    actor.angle[2] = 0;
    actor.angle[0] = 0;
    match pt.mode {
        0 => {
            pt.timers[0] = 0x23;
            pt.mode = 1;
        }
        1 if pt.timers[0] == 0 => return true,
        _ => {}
    }
    actor.pos.y += actor.speed.y;
    actor.speed.y -= FALL_STEP;
    pt.moved = true;
    false
}

/// `pt_bat` (`:880-925`): the knock-away death.
fn bat(pt: &mut Pt, actor: &mut Actor, solid: Option<&Collision>) -> bool {
    match pt.mode {
        0 => {
            pt.timers[0] = 0x96;
            pt.mode = 1;
            let angle = walk::to_s16((actor.pos.x - 0.0).atan2(actor.pos.z - 0.0));
            pt.knock_angle = angle.wrapping_add(-0x8000);
            let (sin, cos) = walk::from_s16(pt.knock_angle).sin_cos();
            actor.speed = Vec3::new(0.0, 70.0, 0.0) + Vec3::new(sin, 0.0, cos) * 100.0;
        }
        1 => {
            actor.angle[1] = actor.angle[1].wrapping_add(0x400);
            actor.angle[0] = actor.angle[0].wrapping_add(0x300);
            if pt.timers[0] == 0 {
                return true;
            }
        }
        _ => {}
    }
    actor.pos += actor.speed;
    actor.speed.y = (actor.speed.y - 5.0).max(MAX_FALL);
    let wall = solid.is_some_and(|solid| {
        solid
            .line_cross(actor.pos - actor.speed, actor.pos)
            .is_some()
    });
    let ground = actor.speed.y < 0.0 && ground::grounded(solid, actor.pos);
    wall || ground
}

/// `water_check` (`:925-960`): the sea surface stops the fall and kills it.
fn water_check(pt: &mut Pt, actor: &mut Actor, sea: Option<&Sea>) -> bool {
    let Some(height) = sea_height(sea, actor.pos) else {
        return false;
    };
    if actor.pos.y <= height - 30.0 {
        actor.pos.y = height - 30.0;
        actor.speed.y = 0.0;
        let _ = pt;
        return true;
    }
    false
}
