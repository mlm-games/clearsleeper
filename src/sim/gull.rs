//! `kamome_class` (`tww/src/d/actor/d_a_kamome.cpp`): the ambient seagull.
//!
//! Ported: the parameter decode (`daKamome_Create` `:1463-1470`), the path set
//! up (`:1476-1486`), the switch gate and per-frame order (`daKamome_Execute`
//! `:1338-1402`), the shared motion (`kamome_pos_move` `:178-216`), the ground
//! motion (`kamome_ground_pos_move` `:227-257`) with its ground query
//! (`kamome_bgcheck` `:217-226`), the point walk (`kamome_path_move` `:423-704`:
//! point advance, the `mArg3` rows 1/2/3/6, the turn-rate formula, the fish dive
//! and the landing), the free-flight picker (`kamome_auto_move` `:705-1013`),
//! the ship-riding spawner (`heisou_control` `:275-293`) with `ko_check`
//! `:268-274` and `search_master` `:304-311`, and the joint sway
//! (`:1381-1393`).
//!
//! Documented substitutions, each because the port has no model animation:
//! `mAnimState`'s frame gates (`frame == REG0_S(0) + 9`, `frame == 8`,
//! `mpMorf->isStop()`) cannot be reproduced, so `anm_init` calls are dropped and
//! the states that only waited on them no longer gate the move machine. The
//! fish's deletion at `frame == 9` (`:918-923`) is dropped with them, so a
//! targeted fish survives the dive; the dive's `frame > 0xf` gravity gate
//! (`:831-834`) uses the dive timer instead.
//!
//! The `"Kamome"` row in [`super::bodies`] carries the type-4 sphere
//! (`daKamome_Create` `:1530-1533`, `co_sph_src` `:1446-1473`). The reference
//! registers it only when `mType == 4`; the name-keyed row gives the same
//! sphere to every gull, which is the documented type-dependent exception.
//!
//! Dropped, each needing a system the port lacks: the model, the morph player
//! and the joint callback; the shadow and `dSnap_RegistFig`; every sound and the
//! `BAS` sound table; the wall-hit flag (`mAcch.ChkWallHit`, `:884`); and the
//! HIO.

use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::collision::Collision;
use super::daynight::DayNight;
use super::esa::Esa;
use super::flags::Switches;
use super::ground;
use super::path::StagePaths;
use super::player::Player;
use super::ship::Ship;
use super::stream::add_calc_angle_s2;
use super::walk::{from_s16, to_s16};

pub const GULL_ACTOR: &str = "Kamome";

/// `fopAcM_GetParam` rows (`:1463-1470`).
const PRM_TYPE_MASK: u32 = 0xF;
const PRM_TYPE_NONE: u32 = 0xFF;
const PRM_KO_SHIFT: u32 = 8;
const PRM_PATH_SHIFT: u32 = 0x10;
const PRM_SWITCH_SHIFT: u32 = 0x18;
const PRM_SWITCH_NONE: u32 = 0xFF;

/// The types `daKamome_Execute` branches on (`:1349-1373`).
const TYPE_IMOUTO: u8 = 4;
const TYPE_IMOUTO2: u8 = 5;
const TYPE_HEISOU: u8 = 6;
const TYPE_KO: u8 = 7;

/// HIO defaults (`:19-26`).
pub const HIO_M0C: f32 = 400.0;
/// `l_kamomeHIO.m06`/`m08` (`:20-21`), the eat animation's speed window.
const HIO_M06: i16 = 1;
const HIO_M08: i16 = 8;

const TIMER_COUNT: usize = 6;
const TIMER_WAIT: usize = 0;
const TIMER_TARGET: usize = 1;
const TIMER_DIVE: usize = 2;
const TIMER_FISH: usize = 3;
const TIMER_JOINT: usize = 5;

/// Move states shared by the two machines (`:497-704`, `:744-1013`).
const MOVE_IDLE: i16 = 0;
const MOVE_PATH_WALK: i16 = 1;
const MOVE_FISH_APPROACH: i16 = 10;
const MOVE_DIVE: i16 = 0x14;
const MOVE_FISH_CIRCLE: i16 = 0x15;
const MOVE_FISH_HOVER: i16 = 0x16;
const MOVE_EAT: i16 = 0x17;
const MOVE_EAT_BITE: i16 = 0x18;
const MOVE_TAKEOFF: i16 = 0x19;
const MOVE_SING: i16 = 0x13;

/// The fish search's growing radius (`:96-111`).
const FISH_START: f32 = 50.0;
const FISH_MAX: f32 = 10000.0;
const FISH_STEP: f32 = 50.0;

/// The `Kamome` archive's `bck` ids in its own order, and their frame counts
/// read from the disc archive's `ANK1` blocks.
const KA_WAIT1: u8 = 0;
const KA_WAIT2: u8 = 1;
const KA_WAIT3: u8 = 2;
const KA_FLY1: u8 = 3;
const KA_LAND1: u8 = 4;
const KA_MOVE1: u8 = 5;
const KA_EAT1: u8 = 6;
const KA_SING1: u8 = 7;
const KA_SING2: u8 = 8;

fn bck_end(bck: u8) -> f32 {
    match bck {
        KA_WAIT1 => 60.0,
        KA_WAIT2 => 34.0,
        KA_WAIT3 => 60.0,
        KA_FLY1 => 34.0,
        KA_LAND1 => 45.0,
        KA_MOVE1 => 12.0,
        KA_EAT1 => 20.0,
        KA_SING1 => 31.0,
        KA_SING2 => 31.0,
        _ => 60.0,
    }
}

/// `mDoExt_McaMorf`'s frame control (`J3DFrameCtrl`): the small model the two
/// seagull machines read through `getFrame()` and `isStop()`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Morph {
    pub bck: u8,
    pub frame: f32,
    pub end: f32,
    pub speed: f32,
    /// `J3DFrameCtrl::EMode_LOOP`; `false` is `EMode_NONE`.
    pub looping: bool,
    pub stop: bool,
}

impl Morph {
    fn new(bck: u8) -> Self {
        Self {
            bck,
            frame: 0.0,
            end: bck_end(bck),
            speed: 1.0,
            looping: true,
            stop: false,
        }
    }

    /// `anm_init`: `setAnm(bck, loopMode, morf, speed, ...)`.
    fn init(&mut self, bck: u8, looping: bool, speed: f32) {
        self.bck = bck;
        self.end = bck_end(bck);
        self.frame = 0.0;
        self.speed = speed;
        self.looping = looping;
        self.stop = false;
    }

    /// `J3DFrameCtrl::update`.
    fn play(&mut self) {
        self.stop = false;
        if self.speed == 0.0 {
            return;
        }
        self.frame += self.speed;
        if self.looping {
            if self.frame >= self.end {
                self.frame -= self.end;
            }
            if self.frame < 0.0 {
                self.frame += self.end;
            }
        } else if self.frame >= self.end {
            self.frame = self.end - 0.001;
            self.speed = 0.0;
            self.stop = true;
        } else if self.frame < 0.0 {
            self.frame = 0.0;
            self.speed = 0.0;
            self.stop = true;
        }
    }

    fn frame(&self) -> i32 {
        self.frame as i32
    }
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Gull {
    pub entered: bool,
    /// The path parameter named a path the room does not have (`:1479-1482`).
    pub refused: bool,
    pub kind: u8,
    pub ko_max: u8,
    pub path_idx: u8,
    /// `mSwitchNo`: the parameter's byte plus one, `0` when absent (`:1488-1490`).
    pub switch_no: u8,
    pub home: Vec3,
    pub global_timer: i32,
    pub anim_state: i8,
    pub morph: Morph,
    /// The fish the eat animation's ninth frame bites, dropped by `control`.
    pub fish_to_delete: Option<Entity>,
    pub move_state: i16,
    pub target: Vec3,
    pub vel_fwd: f32,
    pub vel_fwd_max: f32,
    pub rot_fade: f32,
    pub rot_vel: f32,
    pub timers: [i16; TIMER_COUNT],
    pub rise_timer: i16,
    pub scale: f32,
    /// The fish this gull is after, `mEsaProcID`.
    pub fish: Option<Entity>,
    pub path_point: i8,
    pub path_incr: i8,
    pub use_path: bool,
    /// `m308`: the first path leg after a landing.
    pub path_landed: bool,
    pub m2ab: u8,
    /// `m2FC`: the heading a landing settles on.
    pub land_yaw: i16,
    pub ground_h: f32,
    pub ground_hit: bool,
    pub joint_y: i16,
    pub joint_z: i16,
    pub joint_y_target: i16,
    pub joint_z_target: i16,
    /// The path point's `mArg3` asked for a delete (`:550-551`).
    pub delete: bool,
    pub seed: u32,
}

impl Gull {
    pub fn spawn(parameters: u32, actor: &Actor) -> Self {
        let mut kind = (parameters & PRM_TYPE_MASK) as u8;
        if u32::from(kind) == PRM_TYPE_NONE {
            kind = 0;
        }
        let switch_prm = (parameters >> PRM_SWITCH_SHIFT) as u8;
        let switch_no = if u32::from(switch_prm) != PRM_SWITCH_NONE {
            switch_prm.wrapping_add(1)
        } else {
            0
        };
        let seed = (actor.pos.x.to_bits() ^ actor.pos.z.to_bits() ^ parameters) | 1;
        let mut gull = Self {
            entered: false,
            refused: false,
            kind,
            ko_max: ((parameters >> PRM_KO_SHIFT) & 0xFF) as u8,
            path_idx: ((parameters >> PRM_PATH_SHIFT) & 0xFF) as u8,
            switch_no,
            home: actor.pos,
            global_timer: 0,
            anim_state: 0,
            morph: Morph::new(KA_WAIT2),
            fish_to_delete: None,
            move_state: MOVE_IDLE,
            target: actor.pos,
            vel_fwd: 0.0,
            vel_fwd_max: 0.5,
            rot_fade: 0.0,
            rot_vel: 0.0,
            timers: [0; TIMER_COUNT],
            rise_timer: 0,
            scale: 1.0,
            fish: None,
            path_point: 0,
            path_incr: 1,
            use_path: false,
            path_landed: false,
            m2ab: 0,
            land_yaw: 0,
            ground_h: 0.0,
            ground_hit: false,
            joint_y: 0,
            joint_z: 0,
            joint_y_target: 0,
            joint_z_target: 0,
            delete: false,
            seed,
        };
        // `_create` (`:1504-1512`): the scale is one (REG0 rows are zero), and
        // the little sisters take three quarters of it.
        if kind == TYPE_IMOUTO || kind == TYPE_IMOUTO2 {
            gull.scale *= 0.75;
        }
        gull.global_timer = gull.rnd(10000.0) as i32;
        if gull.path_idx != 0xFF {
            gull.use_path = true;
        }
        gull
    }

    fn rnd(&mut self, range: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) & 0xFFFF) as f32 / 65536.0 * range
    }

    fn rnd_fx(&mut self, range: f32) -> f32 {
        (self.rnd(1.0) * 2.0 - 1.0) * range
    }

    /// `kamome_bgcheck` (`:217-226`): the ground query runs `mScale * 40` below
    /// the actor, so its foot point is what touches.
    fn bgcheck(&mut self, actor: &mut Actor, collision: Option<&Collision>) {
        let foot = self.scale * 40.0;
        let probe = actor.pos - Vec3::Y * foot;
        self.ground_hit = false;
        match ground::surface(collision, probe) {
            Some(surface) => {
                self.ground_h = surface + foot;
                if probe.y <= surface {
                    actor.pos.y += surface - probe.y;
                    self.ground_hit = true;
                }
            }
            None => self.ground_h = f32::MIN,
        }
    }

    /// `kamome_pos_move` (`:178-216`): free flight, yaw then pitch, banked by
    /// the yaw change.
    fn pos_move(&mut self, actor: &mut Actor) {
        let delta = self.target - actor.pos;
        let target_yaw = to_s16(delta.x.atan2(delta.z));
        let flat = (delta.x * delta.x + delta.z * delta.z).sqrt();
        let target_pitch = -to_s16(delta.y.atan2(flat));
        let previous_yaw = actor.angle[1];
        let max_step = (self.rot_vel * self.rot_fade) as i16;
        add_calc_angle_s2(&mut actor.angle[1], target_yaw, 10, max_step);
        let bank =
            (i32::from(previous_yaw.wrapping_sub(actor.angle[1])) * 0x20).clamp(-5500, 5500) as i16;
        add_calc_angle_s2(
            &mut actor.angle[2],
            bank,
            10,
            (self.rot_vel * self.rot_fade * 0.5) as i16,
        );
        add_calc_angle_s2(&mut actor.angle[0], target_pitch, 10, max_step);
        add_calc2(&mut self.rot_fade, 1.0, 1.0, 0.04);
        add_calc2(&mut actor.speed_f, self.vel_fwd, 1.0, self.vel_fwd_max);
        let mut forward = Vec3::new(0.0, 0.0, actor.speed_f);
        forward = yrot_s(forward, actor.angle[1]);
        forward = xrot_m(forward, actor.angle[0]);
        actor.speed = forward;
        actor.pos += actor.speed;
        if self.rise_timer != 0 {
            self.rise_timer -= 1;
            actor.pos.y += 5.0;
        }
    }

    /// `kamome_ground_pos_move` (`:227-257`).
    fn ground_pos_move(&mut self, actor: &mut Actor, collision: Option<&Collision>) {
        let target_yaw = to_s16((self.target.x - actor.pos.x).atan2(self.target.z - actor.pos.z));
        add_calc_angle_s2(
            &mut actor.angle[1],
            target_yaw,
            2,
            (self.rot_vel * self.rot_fade) as i16,
        );
        add_calc2(&mut self.rot_fade, 1.0, 1.0, 0.1);
        add_calc2(&mut actor.speed_f, self.vel_fwd, 1.0, self.vel_fwd_max);
        let forward = yrot_s(Vec3::new(0.0, 0.0, actor.speed_f), actor.angle[1]);
        actor.speed.x = forward.x;
        actor.speed.z = forward.z;
        actor.pos.x += actor.speed.x;
        actor.pos.y += actor.speed.y;
        actor.pos.z += actor.speed.z;
        actor.speed.y -= 3.0;
        self.bgcheck(actor, collision);
        if self.ground_hit {
            actor.speed.y = -0.5;
        }
    }

    fn move_finish(&mut self, actor: &mut Actor, collision: Option<&Collision>, move_type: i8) {
        match move_type {
            0 => self.pos_move(actor),
            1 => self.ground_pos_move(actor, collision),
            _ => {}
        }
    }

    /// The dive both machines share (`:0x14`, `:572-590`, `:823-850`): fall,
    /// turn to the landing heading, settle on the ground or over the target.
    fn dive(&mut self, actor: &mut Actor, collision: Option<&Collision>) {
        actor.pos.y += actor.speed.y;
        if self.morph.frame() > 15 {
            actor.speed.y -= 0.8;
            add_calc_angle_s2(&mut actor.angle[1], self.land_yaw, 2, 1000);
        }
        add_calc_angle_s2(&mut actor.angle[0], 0, 5, 0x800);
        add_calc_angle_s2(&mut actor.angle[2], 0, 5, 0x800);
        self.bgcheck(actor, collision);
        if self.ground_hit {
            actor.speed.y = -0.5;
        } else {
            add_calc2(&mut actor.pos.x, self.target.x, 0.1, actor.speed.x.abs());
            add_calc2(&mut actor.pos.z, self.target.z, 0.1, actor.speed.z.abs());
        }
    }

    /// The take-off both machines share (`:626-651`, `:947-972`).
    fn takeoff(&mut self, actor: &mut Actor) {
        actor.speed.y = 0.0;
        // `:626-641` / `:947-961`: the flap's first frames only slow it down.
        if self.morph.frame() < 5 {
            self.vel_fwd = 0.0;
            self.vel_fwd_max = 1.0;
            return;
        }
        self.move_state = MOVE_IDLE;
        self.anim_state = 20;
        self.timers[TIMER_FISH] = self.rnd(100.0) as i16 + 100;
        self.rise_timer = 10;
        if self.path_idx != 0xFF {
            self.use_path = true;
            self.path_landed = true;
        } else {
            self.timers[TIMER_TARGET] = 0x32;
            self.rot_vel = 1000.0;
            self.vel_fwd = 25.0;
            self.vel_fwd_max = 2.0;
            actor.speed_f = 0.0;
            let offset = yrot_s(Vec3::new(0.0, 1000.0, 2000.0), actor.angle[1]);
            self.target = actor.pos + offset;
        }
    }

    /// The landing start (`:558-567`, `:816-822`).
    fn start_dive(&mut self, actor: &mut Actor) {
        // `anm_init(BCK_KA_LAND1_e, 5.0f, EMode_NONE, 1.0f, BAS_KA_LAND1_e)`.
        self.morph.init(KA_LAND1, false, 1.0);
        self.move_state = MOVE_DIVE;
        self.anim_state = 10;
        actor.speed.y = 0.0;
        self.land_yaw = actor.angle[1].wrapping_add(self.rnd_fx(15000.0) as i16);
        self.timers[TIMER_DIVE] = 0x3C;
    }

    /// `search_esa` (`:84-112`): the nearest fish, the radius growing by fifty
    /// until ten thousand.
    fn search_fish(&mut self, pos: Vec3, fishes: &[(Entity, Vec3)]) -> Option<Entity> {
        let mut radius = FISH_START;
        while radius <= FISH_MAX {
            for (entity, fish_pos) in fishes {
                let dx = fish_pos.x - pos.x;
                let dz = fish_pos.z - pos.z;
                if (dx * dx + dz * dz).sqrt() < radius {
                    return Some(*entity);
                }
            }
            radius += FISH_STEP;
        }
        None
    }

    fn fish_pos(&self, fishes: &[(Entity, Vec3)]) -> Option<Vec3> {
        let fish = self.fish?;
        fishes
            .iter()
            .find(|(entity, _)| *entity == fish)
            .map(|(_, pos)| *pos)
    }

    /// `kamome_path_move` (`:423-704`): the point walk.
    fn path_move(
        &mut self,
        actor: &mut Actor,
        collision: Option<&Collision>,
        points: &[(Vec3, u8)],
        closed: bool,
        fishes: &[(Entity, Vec3)],
    ) {
        if points.is_empty() {
            return;
        }
        // `mAnimState` (`:432-495`).
        match self.anim_state {
            0 => {
                if actor.pos.y > self.target.y && self.morph.frame() == 9 {
                    self.anim_state = 1;
                    self.timers[TIMER_WAIT] = self.rnd(200.0) as i16 + 50;
                    self.morph.init(KA_WAIT1, true, 1.0);
                }
            }
            1 => {
                if self.global_timer & 0x3F == 0 && self.rnd(1.0) < 0.5 {
                    self.global_timer = self.rnd(10000.0) as i32;
                    self.anim_state = 2;
                    self.morph.init(KA_SING1, false, 1.0);
                } else if actor.pos.y <= self.target.y {
                    self.anim_state = 0;
                    self.morph.init(KA_WAIT2, true, 1.0);
                }
            }
            2 => {
                if self.morph.stop {
                    self.anim_state = 1;
                    self.timers[TIMER_WAIT] = self.rnd(100.0) as i16 + 20;
                    self.morph.init(KA_WAIT1, true, 1.0);
                }
            }
            20 => {
                if self.morph.stop {
                    self.anim_state = 0;
                    self.morph.init(KA_WAIT2, true, 1.0);
                }
            }
            _ => {}
        }
        let mut move_type = 0_i8;
        match self.move_state {
            MOVE_IDLE => {
                self.path_advance(points.len(), closed);
                self.path_enter_point(points, actor, fishes);
                self.move_state = MOVE_PATH_WALK;
            }
            MOVE_PATH_WALK => {
                add_calc2(&mut self.rot_fade, 1.0, 1.0, 0.04);
                let distance = (self.target - actor.pos).length();
                self.rot_vel = (100.0 + 500000.0 / distance.max(1.0)).min(5000.0);
                if distance < 300.0 {
                    self.move_state = MOVE_IDLE;
                    if points
                        .get(self.path_point.max(0) as usize)
                        .is_some_and(|(_, arg3)| *arg3 == 6)
                    {
                        self.delete = true;
                    }
                }
            }
            MOVE_FISH_APPROACH => {
                self.vel_fwd = 20.0;
                if let Some(pos) = self.fish_pos(fishes) {
                    let side = yrot_s(Vec3::new(0.0, 0.0, -100.0), actor.angle[1]);
                    self.target = Vec3::new(pos.x + side.x, pos.y + 80.0, pos.z + side.z);
                    if self.target.distance(actor.pos) < 300.0 {
                        self.start_dive(actor);
                        move_type = -1;
                    }
                } else {
                    self.move_state = MOVE_IDLE;
                }
            }
            MOVE_DIVE => {
                move_type = -1;
                self.dive(actor, collision);
                // `if (mpMorf->isStop()) anm_init(BCK_KA_WAIT3_e, 5, LOOP, 1.0, 0)`.
                if self.morph.stop {
                    self.morph.init(KA_WAIT3, true, 1.0);
                }
                if self.timers[TIMER_DIVE] == 0 {
                    self.move_state = MOVE_FISH_HOVER;
                }
            }
            MOVE_FISH_HOVER => {
                move_type = 1;
                self.m2ab = 1;
                if self.timers[TIMER_DIVE] == 0 {
                    self.path_advance(points.len(), closed);
                    if let Some((pos, arg3)) = points.get(self.path_point.max(0) as usize).copied()
                    {
                        self.target = pos;
                        if arg3 == 2 {
                            self.move_state = MOVE_TAKEOFF;
                            self.morph.init(KA_FLY1, false, 1.0);
                        } else {
                            self.move_state = MOVE_EAT;
                            self.rot_vel = 2500.0;
                            self.rot_fade = 1.0;
                        }
                    }
                }
                self.vel_fwd = 0.0;
                actor.speed_f = 0.0;
            }
            MOVE_SING => {
                move_type = 1;
                if self.morph.stop {
                    self.move_state = MOVE_FISH_HOVER;
                }
                self.vel_fwd = 0.0;
                actor.speed_f = 0.0;
            }
            MOVE_EAT => {
                move_type = 1;
                let frame = self.morph.frame();
                if (i32::from(HIO_M06)..=i32::from(HIO_M08)).contains(&frame) {
                    self.vel_fwd = self.scale * 5.0;
                    actor.speed_f = self.scale * 5.0;
                } else {
                    self.vel_fwd = 0.0;
                    actor.speed_f = 0.0;
                    let flat = Vec3::new(
                        self.target.x - actor.pos.x,
                        0.0,
                        self.target.z - actor.pos.z,
                    )
                    .length();
                    if flat < 50.0 {
                        let arg3 = points
                            .get(self.path_point.max(0) as usize)
                            .map(|(_, arg3)| *arg3)
                            .unwrap_or(0);
                        if self.rnd(1.0) < 0.5 {
                            self.move_state = MOVE_SING;
                            self.morph.init(KA_SING2, false, 1.0);
                        } else {
                            self.move_state = MOVE_FISH_HOVER;
                            if arg3 == 3 {
                                self.morph.init(KA_WAIT3, true, 1.0);
                                self.timers[TIMER_DIVE] = self.rnd(50.0) as i16 + 50;
                            }
                        }
                    }
                }
            }
            MOVE_TAKEOFF => {
                move_type = 1;
                self.takeoff(actor);
            }
            _ => {}
        }
        self.move_finish(actor, collision, move_type);
    }

    /// The point index step both path branches share (`:500-513`, `:605-618`).
    fn path_advance(&mut self, count: usize, closed: bool) {
        self.path_point += self.path_incr;
        if usize::from(self.path_point as u8) >= count {
            if closed {
                self.path_point = 0;
            } else {
                self.path_incr = -1;
                self.path_point = count as i8 - 2;
            }
        } else if self.path_point < 0 {
            self.path_incr = 1;
            self.path_point = 1;
        }
    }

    /// The `case -1` tail (`:514-546`): speeds and the next target.
    fn path_enter_point(
        &mut self,
        points: &[(Vec3, u8)],
        actor: &Actor,
        fishes: &[(Entity, Vec3)],
    ) {
        let Some((pos, arg3)) = points.get(self.path_point.max(0) as usize).copied() else {
            return;
        };
        if self.path_landed {
            self.vel_fwd = 25.0;
            self.vel_fwd_max = 2.0;
            self.path_landed = false;
        } else if actor.pos.y < self.target.y {
            self.vel_fwd = self.rnd(5.0) + 20.0;
            self.vel_fwd_max = 1.0;
        } else {
            self.vel_fwd = self.rnd(5.0) + 30.0;
            self.vel_fwd_max = 1.0;
        }
        self.rot_fade = 0.0;
        if arg3 == 1 {
            self.move_state = MOVE_FISH_APPROACH;
            self.target = pos;
        } else {
            self.target =
                pos + Vec3::new(self.rnd_fx(150.0), self.rnd_fx(150.0), self.rnd_fx(150.0));
        }
        if self.timers[TIMER_FISH] == 0
            && let Some(fish) = self.search_fish(actor.pos, fishes)
        {
            self.fish = Some(fish);
            self.move_state = MOVE_FISH_APPROACH;
            self.rot_vel = 1000.0;
            self.use_path = false;
        }
    }

    /// `kamome_auto_move` (`:705-1013`): free flight's target picker and fish
    /// states.
    fn auto_move(
        &mut self,
        actor: &mut Actor,
        collision: Option<&Collision>,
        fishes: &[(Entity, Vec3)],
        player: Option<Vec3>,
    ) {
        // `mAnimState` (`:714-765`).
        match self.anim_state {
            0 => {
                if self.timers[TIMER_WAIT] == 0 && self.morph.frame() == 9 {
                    self.anim_state = 1;
                    self.morph.init(KA_WAIT1, true, 1.0);
                }
            }
            1 => {
                if self.global_timer & 0x3F == 0 && self.rnd(1.0) < 0.5 {
                    self.global_timer = self.rnd(10000.0) as i32;
                    self.anim_state = 2;
                    self.morph.init(KA_SING1, false, 1.0);
                } else if self.timers[TIMER_WAIT] == 0 && actor.pos.y < self.target.y {
                    self.anim_state = 0;
                    self.timers[TIMER_WAIT] = self.rnd(60.0) as i16 + 20;
                    self.morph.init(KA_WAIT2, true, 1.0);
                }
            }
            2 => {
                if self.morph.stop {
                    self.anim_state = 1;
                    self.morph.init(KA_WAIT1, true, 1.0);
                }
            }
            20 => {
                if self.morph.stop {
                    self.anim_state = 0;
                    self.timers[TIMER_WAIT] = self.rnd(60.0) as i16 + 20;
                    self.morph.init(KA_WAIT2, true, 0.0);
                }
            }
            _ => {}
        }
        let mut move_type = 0_i8;
        match self.move_state {
            MOVE_IDLE => {
                if self.timers[TIMER_TARGET] == 0 {
                    let x = (self.home.x + self.rnd_fx(1000.0)) - actor.pos.x;
                    let z = (self.home.z + self.rnd_fx(1000.0)) - actor.pos.z;
                    if (x * x + z * z).sqrt() > 200.0 {
                        self.timers[TIMER_TARGET] = self.rnd(150.0) as i16 + 50;
                        self.target.x = actor.pos.x + x;
                        self.target.y = self.home.y + self.rnd(500.0);
                        self.target.z = actor.pos.z + z;
                        self.rot_fade = 0.0;
                        if actor.pos.y < self.target.y {
                            self.vel_fwd = 20.0;
                            self.vel_fwd_max = 0.2;
                        } else {
                            self.vel_fwd = 36.0;
                            self.vel_fwd_max = 0.5;
                        }
                        self.rot_vel = self.rnd(300.0) + 200.0;
                        if self.timers[TIMER_FISH] == 0
                            && let Some(fish) = self.search_fish(actor.pos, fishes)
                        {
                            self.fish = Some(fish);
                            self.move_state = MOVE_FISH_APPROACH;
                            self.rot_vel = 1000.0;
                        }
                    }
                }
            }
            MOVE_FISH_APPROACH => {
                if let Some(pos) = self.fish_pos(fishes) {
                    let side = yrot_s(Vec3::new(0.0, 0.0, -100.0), actor.angle[1]);
                    self.target = Vec3::new(pos.x + side.x, pos.y + 80.0, pos.z + side.z);
                    self.vel_fwd = 20.0;
                    if self.target.distance(actor.pos) < 300.0 {
                        self.start_dive(actor);
                        move_type = -1;
                    }
                } else {
                    self.move_state = MOVE_IDLE;
                }
            }
            MOVE_DIVE => {
                move_type = -1;
                self.dive(actor, collision);
                // `if (mpMorf->isStop()) anm_init(BCK_KA_WAIT3_e, 5, LOOP, 1.0, 0)`.
                if self.morph.stop {
                    self.morph.init(KA_WAIT3, true, 1.0);
                }
                if self.timers[TIMER_DIVE] == 0 {
                    self.move_state = MOVE_FISH_HOVER;
                }
            }
            MOVE_FISH_CIRCLE => {
                move_type = 1;
                self.move_state = MOVE_FISH_HOVER;
                self.timers[TIMER_DIVE] = self.rnd(30.0) as i16 + 20;
            }
            MOVE_FISH_HOVER => {
                move_type = 1;
                self.vel_fwd = 0.0;
                actor.speed_f = 0.0;
                if self.timers[TIMER_DIVE] == 0 {
                    self.move_state = MOVE_EAT;
                    if let Some(pos) = self.fish_pos(fishes) {
                        self.target = Vec3::new(pos.x, self.target.y, pos.z);
                    } else {
                        self.move_state = MOVE_TAKEOFF;
                    }
                }
            }
            MOVE_EAT => {
                move_type = 1;
                self.m2ab = 1;
                let frame = self.morph.frame();
                if (i32::from(HIO_M06)..=i32::from(HIO_M08)).contains(&frame) {
                    self.vel_fwd = self.scale * 5.0;
                    actor.speed_f = self.scale * 5.0;
                    self.rot_vel = 4000.0;
                    self.rot_fade = 1.0;
                } else {
                    self.vel_fwd = 0.0;
                    actor.speed_f = 0.0;
                    self.rot_vel = 0.0;
                    let flat = Vec3::new(
                        self.target.x - actor.pos.x,
                        0.0,
                        self.target.z - actor.pos.z,
                    )
                    .length();
                    if flat < 85.0 {
                        self.morph.init(KA_EAT1, false, 1.0);
                        self.move_state = MOVE_EAT_BITE;
                    }
                }
            }
            MOVE_EAT_BITE => {
                move_type = 1;
                self.vel_fwd = 0.0;
                actor.speed_f = 0.0;
                // `:918-923`: the ninth frame bites the fish.
                if self.morph.frame() == 9 {
                    self.fish_to_delete = self.fish.take();
                }
                if self.morph.stop {
                    if self.rnd(1.0) < 0.2 {
                        self.move_state = MOVE_SING;
                        self.morph.init(KA_SING2, false, 1.0);
                    } else {
                        self.move_state = MOVE_FISH_CIRCLE;
                        self.timers[TIMER_DIVE] = self.rnd(20.0) as i16;
                        self.morph.init(KA_WAIT3, true, 1.0);
                    }
                }
            }
            MOVE_TAKEOFF => {
                move_type = 1;
                self.takeoff(actor);
            }
            _ => {}
        }
        // `:990-1012`: too high over the ground, or the player too near,
        // breaks off into a fresh flight.
        if move_type == 1 && self.move_state != MOVE_TAKEOFF {
            let too_high = actor.pos.y - self.ground_h > 200.0;
            let near_player = player.is_some_and(|player| player.distance(actor.pos) < HIO_M0C);
            if too_high || near_player {
                self.move_state = MOVE_IDLE;
                self.anim_state = 0;
                // `anm_init(BCK_KA_WAIT2_e, 3.0f, LOOP, 1.5f, BAS_KA_WAIT2_e)`.
                self.morph.init(KA_WAIT2, true, 1.5);
                self.timers[TIMER_WAIT] = self.rnd(60.0) as i16 + 20;
                if self.path_idx != 0xFF {
                    self.use_path = true;
                    self.timers[TIMER_FISH] = self.rnd(250.0) as i16 + 250;
                    self.path_landed = true;
                } else {
                    self.timers[TIMER_TARGET] = 0x32;
                    self.rot_vel = 5000.0;
                    self.vel_fwd = 30.0;
                    self.vel_fwd_max = 3.0;
                    actor.speed_f = 0.0;
                    let offset = yrot_s(Vec3::new(0.0, 1000.0, 2000.0), actor.angle[1]);
                    self.target = actor.pos + offset;
                    self.timers[TIMER_FISH] = self.rnd(250.0) as i16 + 250;
                }
            }
        }
        self.move_finish(actor, collision, move_type);
    }
}

/// `cLib_addCalc2` (`c_lib.cpp`).
fn add_calc2(value: &mut f32, target: f32, scale: f32, max_step: f32) {
    let delta = (target - *value) * scale;
    if delta.abs() <= max_step {
        *value = target;
    } else {
        *value += delta.clamp(-max_step, max_step);
    }
}

/// `cMtx_YrotS` + `MtxPosition`, the convention `esa.rs` established:
/// `x' = x cos + z sin`, `z' = z cos - x sin`.
fn yrot_s(v: Vec3, yaw: i16) -> Vec3 {
    let (s, c) = from_s16(yaw).sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}

/// `cMtx_XrotM` + `MtxPosition`.
fn xrot_m(v: Vec3, pitch: i16) -> Vec3 {
    let (s, c) = from_s16(pitch).sin_cos();
    Vec3::new(v.x, v.y * c - v.z * s, v.y * s + v.z * c)
}

/// The per-frame entry, `daKamome_Execute`'s dispatch (`:1338-1402`).
#[allow(clippy::too_many_arguments)]
pub fn control(
    collision: Option<Res<Collision>>,
    paths: Option<Res<StagePaths>>,
    daynight: Res<DayNight>,
    switches: Res<Switches>,
    players: Query<&Player>,
    ships: Query<&Ship>,
    fishes: Query<(Entity, &Actor), (With<Esa>, Without<Gull>)>,
    mut gulls: Query<(Entity, &mut Actor, &mut Gull), Without<Player>>,
    mut commands: Commands,
) {
    let player = players.iter().next().copied();
    // `ko_check` (`:268-274`) and `search_master` (`:304-311`) count the other
    // gulls, so they read before the mutable pass.
    let mut ko_count = 0_u8;
    for (_, actor, _) in gulls.iter() {
        if (actor.parameters & PRM_TYPE_MASK) as u8 == TYPE_KO {
            ko_count = ko_count.saturating_add(1);
        }
    }
    let ship_ride = ships.iter().any(|ship| ship.riding);
    let fish_list: Vec<(Entity, Vec3)> = fishes.iter().map(|(e, a)| (e, a.pos)).collect();
    for (entity, mut actor, mut gull) in &mut gulls {
        let actor = &mut *actor;
        let gull = &mut *gull;
        if !gull.entered {
            gull.entered = true;
            if gull.path_idx != 0xFF
                && paths
                    .as_deref()
                    .and_then(|p| p.get(usize::from(gull.path_idx), i32::from(actor.room)))
                    .is_none()
            {
                gull.refused = true;
            }
        }
        if gull.refused || gull.delete {
            let _ = commands.entity(entity).despawn();
            continue;
        }
        gull.global_timer = gull.global_timer.wrapping_add(1);
        // The switch gate (`:1353-1367`): the gull waits until its switch is
        // set, then starts once with a fresh timer.
        if gull.switch_no != 0 {
            if !switches.test(gull.switch_no - 1) {
                continue;
            }
            gull.switch_no = 0;
            gull.timers[TIMER_WAIT] = gull.rnd(60.0) as i16 + 40;
            gull.vel_fwd = 30.0;
            actor.speed_f = 30.0;
        }
        for timer in &mut gull.timers {
            if *timer != 0 {
                *timer -= 1;
            }
        }
        gull.morph.play();
        if let Some(fish) = gull.fish_to_delete.take() {
            let _ = commands.entity(fish).despawn();
        }
        if gull.kind == TYPE_HEISOU {
            // `heisou_control` (`:275-293`): in the ship, in daylight with
            // little rain, every 128th frame the master tops the flock up.
            let daylight = (90.0..=270.0).contains(&daynight.time);
            if !daylight || !ship_ride || gull.global_timer & 0x7F != 0 {
                continue;
            }
            if ko_count < gull.ko_max {
                let spot = player.map_or(actor.pos, |player| player.pos) + Vec3::Y * 4000.0;
                let child = Actor {
                    name: GULL_ACTOR.to_owned(),
                    parameters: u32::from(ko_count) << 8 | 0xFFFF_0007,
                    pos: spot,
                    room: actor.room,
                    ..Default::default()
                };
                let state = Gull::spawn(child.parameters, &child);
                let _ = commands.spawn((child, state)).id();
            }
            continue;
        }
        if gull.use_path {
            let path = paths
                .as_deref()
                .and_then(|p| p.get(usize::from(gull.path_idx), i32::from(actor.room)));
            let points: Vec<(Vec3, u8)> = path
                .map(|path| path.points.iter().map(|p| (p.pos, p.arg3)).collect())
                .unwrap_or_default();
            let closed = path.map(|path| path.closed).unwrap_or(false);
            gull.path_move(actor, collision.as_deref(), &points, closed, &fish_list);
        } else {
            gull.auto_move(
                actor,
                collision.as_deref(),
                &fish_list,
                player.map(|player| player.pos),
            );
        }
        add_calc_angle_s2(&mut gull.joint_y, gull.joint_y_target, 4, 0x800);
        add_calc_angle_s2(&mut gull.joint_z, gull.joint_z_target, 4, 0x800);
        if gull.m2ab != 0 {
            if gull.timers[TIMER_JOINT] == 0 {
                gull.timers[TIMER_JOINT] = gull.rnd(20.0) as i16 + 10;
                gull.joint_y_target = gull.rnd_fx(3000.0) as i16;
                gull.joint_z_target = gull.rnd_fx(3000.0) as i16;
            }
            gull.m2ab = 0;
        } else {
            gull.joint_z_target = 0;
            gull.joint_y_target = 0;
        }
        actor.eye = actor.pos;
    }
}
