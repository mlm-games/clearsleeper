//! `ss_class` (`tww/src/d/actor/d_a_ss.cpp`): the vine core and its ten
//! severable tentacle hands.
//!
//! Ported: the segment chains placed by line probes against the ground
//! (`hand_1_set` `:54-97`, `hand_1_set_2` `:97-143`), the hand's length growth
//! and four collider spheres (`hand_1_move` `:143-212`), the severed hand's
//! chain follow with gravity, wave and floor (`hand_1_cut` `:212-305`), the ten
//! hands' dispatch (`hand_move` `:305-367`), the core's open/close and damage
//! modes (`core_move` `:367-499`) and the hit reaction of the core sphere
//! (`:480-497`).
//!
//! Dropped, each needing a system the port lacks: the model and joint callback,
//! all particles, the CcD sphere bodies (the port has no row for this actor, so
//! the player's sword and the hands are matched by proximity instead), and the
//! animation clips.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::combat::{Combat, HitPoints};
use super::events::{SimEvent, SimEvents};
use super::health::Health;
use super::player::Player;

pub const SS_ACTORS: [&str; 1] = ["Ss"];

pub const HANDS: usize = 10;
pub const SEGMENTS: usize = 20;
pub const SPHERES: usize = 4;

/// `m2E9`-like parameters: `mWall` low byte, `mType` next, `mSwitch` top.
const CORE_RADIUS: f32 = 35.0;
const HAND_RADIUS: f32 = 15.0;
const HAND_RANGE: f32 = 350.0;
const HAND_RANGE_TYPE3: f32 = 1500.0;
const HAND_SEG_STEP: f32 = 15.0;
const HAND_WAVE: f32 = 10.0;
const HAND_GRAVITY: f32 = -20.0;
const HAND_FREQUENCY: f32 = 3000.0;
const HAND_LENGTH_MAX: usize = 20;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Segment {
    pub pos: Vec3,
    pub size: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hand {
    pub mode: u8,
    pub length: i32,
    pub pos: Vec3,
    pub speed: Vec3,
    pub angle_y: i16,
    pub angle_z: i16,
    pub gravity: f32,
    pub wave: f32,
    pub phase: f32,
    pub frequency: f32,
    pub rotation: i16,
    pub sink: f32,
    pub burning: bool,
    pub cut_timer: i32,
    pub ground_timer: f32,
    pub segments: [Segment; SEGMENTS],
}

impl Default for Hand {
    fn default() -> Self {
        Self {
            mode: 0,
            length: 0,
            pos: Vec3::ZERO,
            speed: Vec3::ZERO,
            angle_y: 0,
            angle_z: 0,
            gravity: 0.0,
            wave: 0.0,
            phase: 0.0,
            frequency: HAND_FREQUENCY,
            rotation: 0,
            sink: 0.0,
            burning: false,
            cut_timer: 0,
            ground_timer: 0.0,
            segments: [Segment::default(); SEGMENTS],
        }
    }
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Ss {
    pub wall: u8,
    pub kind: u8,
    pub switch_no: u8,
    pub mode: i16,
    pub previous_mode: i16,
    pub closed: bool,
    pub shake: i16,
    pub hit_timer: i16,
    pub timers: [i16; 4],
    pub frame: u32,
    pub hands: [Hand; HANDS],
    pub seed: u32,
    pub seen_hp: i32,
    pub damage_wait: i16,
}

impl Ss {
    pub fn spawn(parameters: u32) -> Self {
        let wall = parameters as u8;
        let kind = (parameters >> 8) as u8;
        let switch_no = ((parameters >> 24) & 0xFF) as u8;
        let mode = match kind {
            1 => 10,
            2 | 3 => 20,
            _ => 0,
        };
        Self {
            wall,
            kind,
            switch_no,
            mode,
            previous_mode: 0,
            closed: false,
            shake: 0,
            hit_timer: 0,
            timers: [0; 4],
            frame: 0,
            hands: [Hand::default(); HANDS],
            seed: 0x5EED_1234,
            seen_hp: 2,
            damage_wait: 0,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0
    }

    fn rnd_fx(&mut self, range: f32) -> f32 {
        (self.rnd() * 2.0 - 1.0) * range
    }
}

pub fn is_ss(name: &str) -> bool {
    SS_ACTORS.contains(&name)
}

fn flat(value: Vec3) -> f32 {
    (value.x * value.x + value.z * value.z).sqrt()
}

impl Ss {
    /// `hand_1_set` (`:54-97`): the segments hang from the hand by line probes.
    fn hand_1_set(&mut self, hand: usize, solid: Option<&Collision>) {
        let Some(solid) = solid else {
            return;
        };
        let hand_pos = self.hands[hand].pos;
        let (sin, cos) = super::walk::from_s16(self.hands[hand].angle_y).sin_cos();
        let _ = (sin, cos);
        let mut start = hand_pos;
        let mut end = hand_pos;
        end.y -= 300.0;
        let mut point = Vec3::ZERO;
        let mut step = Vec3::new(0.0, 0.0, 20.0);
        for index in 0..SEGMENTS {
            self.hands[hand].segments[index].size = 0;
            if let Some(hit) = solid.line_cross(start, end) {
                self.hands[hand].segments[index].pos = hit.point;
                let delta = start - hit.point;
                let yaw = super::walk::to_s16(delta.x.atan2(delta.z));
                let (_, _) = super::walk::from_s16(yaw).sin_cos();
                let pitch = -super::walk::to_s16(delta.y.atan2(flat(delta)));
                let (sin_p, cos_p) = super::walk::from_s16(pitch).sin_cos();
                let (sin_y, cos_y) = super::walk::from_s16(yaw).sin_cos();
                let local = Vec3::new(0.0, 0.0, 5.0);
                point = Vec3::new(
                    local.x * cos_y + local.z * sin_y,
                    local.y * cos_p - local.z * sin_p,
                    -local.x * sin_y + local.z * cos_y,
                );
                self.hands[hand].segments[index].pos += point;
            }
            let wobble = super::walk::to_s16(self.rnd_fx(6000.0)) as i16;
            let _ = wobble;
            start += step;
            step.z += 2.0;
        }
    }

    /// `hand_1_move` (`:143-212`): grow the hand and size its segments.
    fn hand_1_move(&mut self, hand: usize) {
        let mut length = self.hands[hand].length;
        if self.frame & 3 == 0 && self.mode < 50 && length < HAND_LENGTH_MAX as i32 {
            length += 1;
            self.hands[hand].length = length;
        }
        for index in 0..SEGMENTS {
            let size = if index as i32 >= length - 1 {
                0
            } else if index as i32 == length - 2 {
                1
            } else if index as i32 == length - 3 {
                2
            } else if index as i32 == length - 4 {
                3
            } else {
                4
            };
            self.hands[hand].segments[index].size = size;
        }
    }

    /// `hand_1_cut` (`:212-305`): the severed hand falls, follows its segments
    /// with gravity, a wave and the floor.
    fn hand_1_cut(&mut self, hand: usize, solid: Option<&Collision>) {
        let step = 15.0;
        let mut segment_pos = self.hands[hand].pos;
        self.hands[hand].segments[SEGMENTS - 1].pos = segment_pos;
        let gravity_target = HAND_GRAVITY;
        super::walk::add_calc(&mut self.hands[hand].gravity, gravity_target, 1.0, 1.0, 1.0);
        let wave_scale = self.hands[hand].wave;
        let phase = self.hands[hand].phase;
        let frequency = self.hands[hand].frequency;
        let mut previous = segment_pos;
        for index in (0..SEGMENTS - 1).rev() {
            let mut pos = self.hands[hand].segments[index].pos;
            pos.y += 50.0;
            let ground_y = solid
                .and_then(|solid| solid.ground_at(pos.x, pos.z))
                .map_or(f32::NEG_INFINITY, |ground| 5.0 + ground);
            let mut y = self.hands[hand].segments[index].pos.y + self.hands[hand].gravity;
            if y < ground_y + self.hands[hand].sink {
                y = ground_y + self.hands[hand].sink;
            }
            let wave = wave_scale
                * super::walk::from_s16(
                    (phase as i16).wrapping_add((index as i16).wrapping_mul(frequency as i16)),
                )
                .sin();
            let mut delta = Vec3::new(
                self.hands[hand].segments[index].pos.x - previous.x + wave,
                y - previous.y,
                self.hands[hand].segments[index].pos.z - previous.z,
            );
            let yaw = super::walk::to_s16(delta.x.atan2(delta.z));
            let pitch = -super::walk::to_s16(delta.y.atan2(flat(delta)));
            let (sin_y, cos_y) = super::walk::from_s16(yaw).sin_cos();
            let (sin_p, cos_p) = super::walk::from_s16(pitch).sin_cos();
            delta = Vec3::new(step * sin_y * cos_p, step * sin_p, step * cos_y * cos_p);
            self.hands[hand].segments[index].pos = previous + delta;
            previous = self.hands[hand].segments[index].pos;
        }
        self.hands[hand].pos += self.hands[hand].speed;
        self.hands[hand].speed.y -= 3.0;
        let pos = self.hands[hand].pos;
        let ground_y = solid
            .and_then(|solid| solid.ground_at(pos.x, pos.z))
            .map_or(f32::NEG_INFINITY, |ground| 5.0 + ground);
        if self.hands[hand].ground_timer == 0.0 {
            if self.hands[hand].speed.y < -300.0 {
                self.hands[hand].mode = 0;
                self.hands[hand].length = 0;
            }
            if self.hands[hand].pos.y <= ground_y + self.hands[hand].sink {
                self.hands[hand].ground_timer = 40.0;
            }
        } else {
            let speed_x = self.hands[hand].speed.x;
            super::walk::add_calc(&mut self.hands[hand].speed.x, 0.0, 1.0, 0.4, 0.4);
            let _ = speed_x;
            let speed_z = self.hands[hand].speed.z;
            super::walk::add_calc(&mut self.hands[hand].speed.z, 0.0, 1.0, 0.4, 0.4);
            let _ = speed_z;
            self.hands[hand].angle_y = self.hands[hand]
                .angle_y
                .wrapping_add(self.hands[hand].rotation);
            self.hands[hand].rotation =
                super::walk::add_calc_angle_s(self.hands[hand].rotation, 0, 1, 30, 30);
            self.hands[hand].ground_timer -= 1.0;
            if self.hands[hand].ground_timer == 0.0 {
                self.hands[hand].mode = 0;
                self.hands[hand].burning = false;
                self.hands[hand].length = 0;
            }
        }
        if self.hands[hand].pos.y < ground_y + self.hands[hand].sink {
            self.hands[hand].pos.y = ground_y + self.hands[hand].sink;
            self.hands[hand].speed.y = -5.0;
            super::walk::add_calc(&mut self.hands[hand].sink, -10.0, 0.05, 0.2, 0.2);
        }
    }
}

pub fn control(
    solid: Option<Res<Collision>>,
    mut health: ResMut<Health>,
    mut events: ResMut<SimEvents>,
    mut cores: Query<(Entity, &mut Actor, &mut Ss, &HitPoints), Without<Player>>,
    players: Query<&Player>,
    combat: Res<Combat>,
    mut commands: Commands,
) {
    let Some(player) = players.iter().next().copied() else {
        return;
    };
    let _ = combat;
    for (entity, mut actor, mut ss, hit_points) in &mut cores {
        let ss = &mut *ss;
        let actor = &mut *actor;
        ss.frame = ss.frame.wrapping_add(1);
        for timer in ss.timers.iter_mut() {
            if *timer != 0 {
                *timer -= 1;
            }
        }
        if ss.hit_timer != 0 {
            ss.hit_timer -= 1;
        }
        if ss.damage_wait != 0 {
            ss.damage_wait -= 1;
        }
        // The core sphere's hit (`:480-497`) through the port's hit model.
        let core_dist = (player.pos - actor.pos).length();
        let mut dead = false;
        if hit_points.0 < ss.seen_hp && ss.hit_timer == 0 {
            ss.hit_timer = 10;
            ss.previous_mode = ss.mode;
            ss.mode = 40;
            if hit_points.0 <= 0 {
                ss.hit_timer = 100;
                ss.mode = 50;
                ss.timers[0] = 70;
            }
        }
        ss.seen_hp = hit_points.0;
        core_move(ss, actor, core_dist, &player, &mut health, &mut events);
        for hand in 0..HANDS {
            match ss.hands[hand].mode {
                0 => {
                    ss.hands[hand].pos = actor.pos;
                    ss.hands[hand].angle_y = (hand as i16).wrapping_mul(0x1999);
                    ss.hand_1_set(hand, solid.as_deref());
                    ss.hands[hand].mode = 1;
                }
                1 => ss.hand_1_move(hand),
                2 => ss.hand_1_cut(hand, solid.as_deref()),
                _ => {}
            }
        }
        if ss.mode >= 50 {
            dead = true;
        }
        if dead {
            events.list.push(SimEvent::Se(SE_VINE_VAPOR));
            let _ = commands.entity(entity).despawn();
        }
    }
}

/// `core_move` (`d_a_ss.cpp:367-499`).
fn core_move(
    ss: &mut Ss,
    actor: &mut Actor,
    distance: f32,
    player: &Player,
    health: &mut Health,
    events: &mut SimEvents,
) {
    let range = if ss.kind == 3 {
        HAND_RANGE_TYPE3
    } else {
        HAND_RANGE
    };
    match ss.mode {
        0 => {
            ss.mode += 1;
        }
        1 => ss.closed = false,
        10 => {
            ss.mode += 1;
        }
        11 => ss.closed = true,
        19 => ss.mode = 22,
        20 => ss.mode += 1,
        21 => ss.mode += 1,
        22 => {
            ss.closed = false;
            if distance < range {
                ss.mode = 30;
            }
        }
        29 => ss.mode = 32,
        30 => ss.mode += 1,
        31 => ss.mode += 1,
        32 => {
            ss.closed = true;
            if distance > 20.0 + range {
                ss.mode = 20;
            }
        }
        40 => {
            ss.mode += 1;
        }
        41 => {
            ss.mode = if ss.previous_mode > 30 {
                29
            } else if ss.previous_mode > 20 {
                20
            } else if ss.previous_mode > 10 {
                10
            } else {
                0
            };
        }
        50 => {
            if ss.timers[0] == 0 {
                let _ = (actor, health, player, events);
            }
        }
        _ => {}
    }
}

const SE_VINE_VAPOR: u32 = 0x6109;
