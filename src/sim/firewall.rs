//! `daObjFirewall_c` (`tww/src/d/actor/d_a_obj_firewall.cpp`): the fire wall
//! across the sword chamber's door.
//!
//! Ported: the create-time branch on event bit `0x3520` (`_create` `:397-437`),
//! the two event names (`l_ev_name`/`l_ev_name2` `:23-25`), the burn-up and
//! put-out setups (`setup_burn_up` `:330-352`, `setup_put_the_fire_out`
//! `:353-386`) including the 64 point lights' ring placement, the collision
//! cylinder with its angular inset (`registCollisionTable` `:141-186`), the seven
//! actions (`wait_act_proc` `:439-461` .. `retire_act_proc` `:551-557`) and the
//! per-frame execute (`:558-580`).
//!
//! Dropped, each needing a system the port lacks: the model, its `btk`/`brk`
//! texture stages, the `dBgW` and the shadow; the particles and the player's
//! voice lines; all sounds; and the point light itself, whose `dKy_plight` ring
//! has no renderer consumer here. `mBrk.isStop` is modelled as the animation
//! reaching its length, read from the archive's own `brk` frame count.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList, Stage as EventStage};
use super::flags::{StoryBits, Switches};
use super::jnt_hit::{scos, ssin};
use super::player::Player;

pub const FIREWALL_ACTOR: &str = "Yswdr00";

const ACT_WAIT: u8 = 0;
const ACT_WAIT2: u8 = 1;
const ACT_WAIT3: u8 = 2;
const ACT_APPEAR: u8 = 3;
const ACT_DEMO_END_WAIT: u8 = 4;
const ACT_BURN_WAIT: u8 = 5;
const ACT_RETIRE: u8 = 6;

const EV_BURNED: u16 = 0x3520;
const EV_EXTINGUISHED: u16 = 0x2C01;

const EVENT_SECOND: &str = "btl_of_swroom2";
const STAFF: &str = "Yswdr00";
const CUT_BURN_UP: &str = "BurnUp";

/// `l_enter_angl_band` (`:28`).
const ENTER_ANGLE_BAND: i32 = 0xE00;
/// `zou_chk_angl` (`:172`).
const ZOU_CHECK_ANGLE: [i16; 5] = [-0x2AAA, 0x2AAA, 0x5555, -0x5555, -0x8000];
/// The wall's radius and height rows (`:16-19`, `registCollisionTable` `:186-196`).
const WALL_RADIUS: f32 = 1000.0;
const WALL_HEIGHT: f32 = 10000.0;
const WALL_HEIGHT_OFFSET: f32 = 300.0;
/// `wait2_act_proc`'s approach box (`:479-480`).
const EVENT_RANGE: f32 = 950.0;
const EVENT_Z: f32 = -7000.0;
/// `setup_burn_up`'s ring step and count (`:339-347`).
const LIGHT_STEP: i16 = 0x3FF;
const LIGHT_COUNT: usize = 64;
/// The fallback appearance window when the `brk` length cannot be read from
/// the archive (no asset tree at hand).
const APPEAR_FRAMES: f32 = 30.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Firewall {
    pub entered: bool,
    /// `PRM_SWSAVE` (`:8-9`): the switch that puts the fire out.
    pub switch_no: u8,
    pub action: u8,
    /// `mEventType`: `0` for the first event, `1` for the second (`:421-432`).
    pub event_type: u8,
    pub event_index: Option<usize>,
    pub burning: bool,
    /// `mBurning` and `mBrk`'s own play head as a frame count.
    pub brk_frame: f32,
    pub brk_length: f32,
    pub light_strength: f32,
    /// The ring the lights sit on, kept so the set-up stays observable.
    pub lights: [Vec3; LIGHT_COUNT],
    /// `mSoundOn`.
    pub sound_on: bool,
}

impl Firewall {
    pub fn spawn(parameters: u32, brk_frames: Option<u16>) -> Self {
        Self {
            entered: false,
            switch_no: (parameters & 0xFF) as u8,
            action: ACT_WAIT,
            event_type: 0,
            event_index: None,
            burning: false,
            brk_frame: 0.0,
            brk_length: brk_frames.map_or(APPEAR_FRAMES, f32::from),
            light_strength: 0.0,
            lights: [Vec3::ZERO; LIGHT_COUNT],
            sound_on: false,
        }
    }

    /// `_create`'s action choice (`:421-432`).
    fn create_init(&mut self, stories: &StoryBits, list: &EventList) {
        if stories.test(EV_BURNED) {
            self.event_type = 1;
            self.event_index = list.event_index(EVENT_SECOND);
            self.action = ACT_WAIT2;
        } else {
            self.event_type = 0;
            self.event_index = None;
            self.action = ACT_WAIT;
        }
        self.brk_frame = self.brk_length;
    }

    /// `setup_burn_up` (`:330-352`): the ring of lights and the appear window.
    fn setup_burn_up(&mut self, pos: Vec3, scale: f32) {
        let radius = WALL_RADIUS * scale;
        for index in 0..LIGHT_COUNT {
            let angle = (index as i16).wrapping_mul(LIGHT_STEP);
            self.lights[index] = Vec3::new(
                pos.x + radius * ssin(angle),
                pos.y,
                pos.z + radius * scos(angle),
            );
        }
        self.brk_frame = 0.0;
        self.action = ACT_APPEAR;
        self.burning = true;
    }

    /// `setup_put_the_fire_out` (`:353-386`).
    fn setup_put_out(&mut self) {
        if self.burning {
            self.brk_frame = self.brk_length;
            self.burning = false;
            self.sound_on = false;
        }
    }

    /// `registCollisionTable` (`:141-186`): the wall's radius shrinks by an inset
    /// that depends on where the player stands, so the door stays open from the
    /// approach angle the designers allowed.
    pub fn collision(&self, pos: Vec3, scale: Vec3, player: Vec3) -> (Vec3, f32, f32) {
        let angle = atan2s(player.x - pos.x, player.z - pos.z);
        let magnitude = i32::from(angle.wrapping_abs());
        let mut inset = 100.0;
        if magnitude < ENTER_ANGLE_BAND {
            inset = 100.0
                + 30.0 * scos((16384.0 * (magnitude as f32 / ENTER_ANGLE_BAND as f32)) as i16);
        } else {
            for candidate in ZOU_CHECK_ANGLE {
                let diff = i32::from(angle.wrapping_sub(candidate).wrapping_abs());
                if diff < 0x1A00 {
                    inset = 100.0 + 115.0 * scos((16384.0 * (diff as f32 / 6656.0)) as i16);
                    break;
                }
            }
        }
        let centre = pos - Vec3::Y * WALL_HEIGHT_OFFSET;
        let radius = WALL_RADIUS * scale.x - inset;
        let height = WALL_HEIGHT_OFFSET + WALL_HEIGHT * scale.y;
        (centre, radius, height)
    }

    /// `setPointLight` (`:188-207`): the light strength the burning actions keep
    /// flickering, so the ring stays fed.
    fn light_step(&mut self, active: bool, seed: &mut u32) {
        if active {
            let target = 1.0 + rnd(seed) * 0.5;
            let delta = (target - self.light_strength) * 0.5;
            let step = delta.clamp(-0.04, 0.04);
            self.light_strength += step;
        } else {
            self.light_strength = 0.0;
        }
    }

    /// The `brk` play head (`:551-557`, `:558-580`).
    fn play_brk(&mut self, backwards: bool) -> bool {
        if self.brk_frame <= 0.0 && backwards {
            return true;
        }
        if self.brk_frame >= self.brk_length && !backwards {
            return true;
        }
        self.brk_frame += if backwards { -1.0 } else { 1.0 };
        self.brk_frame >= self.brk_length || (backwards && self.brk_frame <= 0.0)
    }

    /// `wait_act_proc` (`:439-461`) and `wait3_act_proc` (`:484-495`): the cut
    /// name arms the fire.
    fn wait_for_cut(&mut self, active: &ActiveEvent, list: &EventList) -> bool {
        let Some((cut, _)) = active.staff_cut(list, STAFF) else {
            return false;
        };
        list.cut_name(cut).is_some_and(|name| name == CUT_BURN_UP)
    }

    /// `burn_wait_act_proc` (`:517-549`): the switch extinguishes the wall, and
    /// the out animation runs backward to nothing.
    fn burn_wait(&mut self, switches: &Switches) {
        if self.switch_no != 0xFF && switches.test(self.switch_no) {
            self.setup_put_out();
            self.brk_frame = self.brk_length;
            self.action = ACT_RETIRE;
        }
    }
}

pub fn is_firewall(name: &str) -> bool {
    name == FIREWALL_ACTOR
}

pub fn control(
    mut walls: Query<(Entity, &mut Actor, &mut Firewall), Without<Player>>,
    players: Query<&Actor, With<Player>>,
    mut stories: ResMut<StoryBits>,
    switches: Res<Switches>,
    list: Res<EventList>,
    mut active: ResMut<ActiveEvent>,
    mut seed: Local<u32>,
    mut commands: Commands,
) {
    let player = players.iter().next().map(|actor| actor.pos);
    let demo_accepted = active
        .running_front()
        .is_some_and(|(_, stage)| stage == EventStage::Play);
    if *seed == 0 {
        *seed = 0x9E37_79B9;
    }
    for (entity, mut actor, mut wall) in &mut walls {
        let wall = &mut *wall;
        let actor = &mut *actor;
        if !wall.entered {
            wall.entered = true;
            wall.create_init(&stories, &list);
        }
        let burn_active = matches!(
            wall.action,
            ACT_WAIT | ACT_APPEAR | ACT_DEMO_END_WAIT | ACT_BURN_WAIT
        );
        wall.light_step(burn_active, &mut seed);
        match wall.action {
            ACT_WAIT | ACT_WAIT3 => {
                if wall.wait_for_cut(&active, &list) {
                    stories.set(EV_BURNED);
                    wall.setup_burn_up(actor.pos, actor.scale.x);
                }
            }
            ACT_WAIT2 => {
                if let Some(player) = player {
                    let flat =
                        Vec3::new(player.x - actor.pos.x, 0.0, player.z - actor.pos.z).length();
                    if flat < EVENT_RANGE && player.z < EVENT_Z {
                        if demo_accepted {
                            wall.action = ACT_WAIT3;
                        } else if let Some(index) = wall.event_index
                            && active.stage_of(index).is_none()
                        {
                            active.order(&list, index, entity);
                        }
                    }
                }
            }
            ACT_APPEAR => {
                if wall.play_brk(false) {
                    wall.light_strength = 1.0;
                    wall.action = if wall.event_index.is_some() {
                        ACT_DEMO_END_WAIT
                    } else {
                        ACT_BURN_WAIT
                    };
                }
            }
            ACT_DEMO_END_WAIT => {
                if let Some(index) = wall.event_index
                    && active.end_check(index)
                {
                    active.end(index);
                    wall.action = ACT_BURN_WAIT;
                }
            }
            ACT_BURN_WAIT => wall.burn_wait(&switches),
            ACT_RETIRE => {
                if wall.play_brk(true) {
                    stories.set(EV_EXTINGUISHED);
                    let _ = commands.entity(entity).despawn();
                }
            }
            _ => {}
        }
    }
}

/// `cM_atan2s` (`c_lib.cpp`): the 16-bit angle of `(x, z)`.
fn atan2s(x: f32, z: f32) -> i16 {
    let angle = x.atan2(z);
    (angle * (32768.0 / core::f32::consts::PI)) as i16
}

fn rnd(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*seed >> 8) & 0xFFFF) as f32 / 65536.0
}
