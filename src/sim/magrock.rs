//! `daObjMagmarock::Act_c` (`tww/src/d/actor/d_a_obj_magmarock.cpp`): the
//! Dragon Roost lava slab.
//!
//! Ported: the create-time state (`CreateInit` `:268-350`), the five process
//! states (`appear`/`wait`/`stay`/`quake`/`vanish` `:100-186`), the float and
//! quake integration (`_execute` `:398-460`), the ground triangle
//! (`calc_ground_quat` `:338-360` with `dLib_get_QuatFromTriangle`
//! `d_lib.cpp:516-524` and `daObj::quat_rotBaseY2` `d_a_obj.cpp:199-220`), the
//! ride callback's tilt (`ride_call_back` `:188-210`) and the two lift requests
//! the flame makes (`LiftUpRequest` `:352-372`, `BeforeLiftRequest` `:374-396`).
//!
//! Dropped, each needing a system the port lacks: the model, its `bck`/`brk`
//! animation and shadow; the smoke, lift and before-lift emitters with their
//! vibration; the two sounds; the `magma_cam` demo; and the effect `tevStr`
//! brightening.

use bevy_ecs::prelude::*;
use glam::{Quat, Vec3};

use super::actor::Actor;
use super::flags::StoryBits;
use super::jnt_hit::{scos, ssin};
use super::magma::Magma;
use super::movebox::{ExtraPlatforms, Platform, RideEvents};
use super::player::Player;
use super::stream::add_calc_angle_s2;

pub const MAGROCK_ACTORS: [&str; 1] = ["Magrock"];

const PROC_APPEAR: u8 = 0;
const PROC_WAIT: u8 = 1;
const PROC_STAY: u8 = 2;
const PROC_QUAKE: u8 = 3;
const PROC_VANISH: u8 = 4;

/// `M_brk`/`M_bck` frame counts (`Kyjim.brk`, `Kyjim.bck`), `play_anim`'s ceilings.
const BRK_FRAME_MAX: f32 = 60.0;
const BCK_FRAME_MAX: f32 = 60.0;

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Magrock {
    pub entered: bool,
    /// `mType`: the parameter's top byte picks the staying slab.
    pub kind: u8,
    pub process: u8,
    pub timer: i32,
    pub anim_timer: i32,
    pub brk_frame: f32,
    pub bck_frame: f32,
    pub quake_amplitude: f32,
    pub quake_speed: i16,
    pub quake_angle: i16,
    /// `mRideAngle` and the ride quaternion pair.
    pub ride_angle: i16,
    pub ride_quat: Quat,
    pub ride_target_quat: Quat,
    pub ground_quat: Quat,
    pub ridden: bool,
    pub has_rider: bool,
    pub lift_requested: bool,
    pub before_lift_requested: bool,
    pub lift_target: Vec3,
    /// `home.pos`, rewritten by the ground query every frame.
    pub home: Vec3,
    /// The slab's half extents from the actor archive's own `dzb`.
    pub half_x: f32,
    pub half_z: f32,
}

impl Magrock {
    pub fn spawn(parameters: u32, background: Option<&super::collision::Collision>) -> Self {
        let (half_x, half_z) = background
            .and_then(super::collision::Collision::model_bounds)
            .map_or((200.0, 200.0), |(min, max)| {
                ((max.x - min.x) * 0.5, (max.z - min.z) * 0.5)
            });
        Self {
            entered: false,
            kind: (parameters >> 24) as u8,
            process: PROC_APPEAR,
            timer: 30,
            anim_timer: 0,
            brk_frame: 0.0,
            bck_frame: 0.0,
            quake_amplitude: 0.0,
            quake_speed: 0,
            quake_angle: 0,
            ride_angle: 0,
            ride_quat: Quat::IDENTITY,
            ride_target_quat: Quat::IDENTITY,
            ground_quat: Quat::IDENTITY,
            ridden: false,
            has_rider: false,
            lift_requested: false,
            before_lift_requested: false,
            lift_target: Vec3::ZERO,
            home: Vec3::ZERO,
            half_x,
            half_z,
        }
    }

    /// `CreateInit` (`:268-350`): the home point fifteen above the actor and
    /// the opening process choice, `mType` choosing the staying slab.
    fn create_init(&mut self, pos: Vec3, parameters: u32) {
        self.home = pos + Vec3::Y * 15.0;
        if self.kind != 0 {
            self.stay_proc_init(parameters);
        } else {
            self.timer = 30;
            self.process = PROC_APPEAR;
        }
    }

    /// `stay_proc_init` (`:112-127`): the parameter's low byte is the stay time
    /// in quarter-seconds, `0xFF` reading as none.
    fn stay_proc_init(&mut self, parameters: u32) {
        let mut time = (parameters & 0xFF) as u8;
        if time == 0xFF {
            time = 0;
        }
        self.brk_frame = 30.0;
        self.bck_frame = 30.0;
        self.timer = i32::from(time) * 15 + 30;
        self.anim_timer = 330;
        self.process = PROC_STAY;
    }

    fn wait_proc_init(&mut self) {
        self.timer = 300;
        self.process = PROC_WAIT;
    }

    fn quake_proc_init(&mut self) {
        self.timer = 45;
        self.process = PROC_QUAKE;
    }

    fn vanish_proc_init(&mut self) {
        self.timer = 90;
        self.process = PROC_VANISH;
    }

    /// `play_anim` (`:88-100`).
    fn play_anim(&mut self) {
        if self.anim_timer > 375 && self.brk_frame > 0.0 {
            self.brk_frame -= 1.0;
        } else if (self.anim_timer < 15 || self.anim_timer > 60) && self.brk_frame < BRK_FRAME_MAX {
            self.brk_frame += 1.0;
        }
        if self.anim_timer < 60 && self.bck_frame < BCK_FRAME_MAX {
            self.bck_frame += 1.0;
        } else if self.anim_timer > 375 && self.bck_frame > 0.0 {
            self.bck_frame -= 1.0;
        }
    }

    /// The process bodies (`:100-186`), answering `true` when `vanish_proc`
    /// deletes the slab.
    fn run_process(&mut self) -> bool {
        match self.process {
            PROC_APPEAR => {
                if self.timer == 0 {
                    self.wait_proc_init();
                }
                false
            }
            PROC_WAIT => {
                if self.timer == 0 {
                    self.quake_proc_init();
                }
                false
            }
            PROC_STAY => {
                if self.has_rider {
                    if self.timer == 0 {
                        self.quake_proc_init();
                    }
                    self.timer -= 1;
                }
                false
            }
            PROC_QUAKE => {
                self.quake_angle = self.quake_angle.wrapping_add(self.quake_speed);
                add_calc_angle_s2(&mut self.quake_speed, 0x1000, 2, 0x100);
                add_calc2(&mut self.quake_amplitude, 750.0, 0.25, 50.0);
                if self.timer == 0 {
                    self.vanish_proc_init();
                }
                false
            }
            PROC_VANISH => {
                self.quake_angle = self.quake_angle.wrapping_add(self.quake_speed);
                add_calc_angle_s2(&mut self.quake_speed, 0, 4, 0x40);
                self.timer < 0
            }
            _ => false,
        }
    }

    /// `_execute`'s float integration and gravity (`:398-436`).
    fn integrate(&mut self, actor: &mut Actor) {
        if self.process != PROC_QUAKE && self.process != PROC_VANISH {
            add_calc2(&mut self.quake_amplitude, 0.0, 0.2, 20.0);
            add_calc_angle_s2(&mut self.quake_speed, 0, 4, 0x100);
        }
        actor.pos.y += actor.speed.y;
        actor.speed.y += -2.5;
        if actor.pos.y < 100.0 + self.home.y {
            if actor.pos.y < self.home.y && actor.pos.y < self.home.y - 30.0 {
                actor.pos.y = self.home.y - 30.0;
            }
            if actor.pos.y < self.home.y {
                actor.speed.y -= 0.4 * (actor.pos.y - self.home.y);
            }
            actor.speed.y *= 0.65;
        }
        if self.process != PROC_STAY {
            self.timer -= 1;
            self.anim_timer += 1;
        }
    }

    /// `LiftUpRequest`/`BeforeLiftRequest` (`:352-396`): the flame's carry keeps
    /// the slab under it every frame and raises the quake.
    fn lift_step(&mut self, actor: &mut Actor) {
        if self.before_lift_requested {
            if self.lift_target.y < 25.0 + self.home.y {
                self.lift_target.y = 25.0 + self.home.y;
            }
            add_calc_pos2(&mut actor.pos, self.lift_target, 0.05, 5.0);
            add_calc2(&mut self.quake_amplitude, 500.0, 0.25, 20.0);
            add_calc_angle_s2(&mut self.quake_speed, 0xA00, 8, 0x100);
            self.quake_angle = self.quake_angle.wrapping_add(self.quake_speed);
            add_calc2(&mut actor.pos.y, self.lift_target.y, 0.25, 150.0);
        } else {
            add_calc_pos2(&mut actor.pos, self.lift_target, 0.05, 5.0);
            add_calc2(&mut self.quake_amplitude, 750.0, 0.5, 40.0);
            add_calc_angle_s2(&mut self.quake_speed, 0x1200, 4, 0x100);
            self.quake_angle = self.quake_angle.wrapping_add(self.quake_speed);
            add_calc2(&mut actor.pos.y, self.lift_target.y, 0.25, 150.0);
        }
    }

    /// `calc_ground_quat` (`:338-360`): home over the slab follows the lava, and
    /// the tilt triangle's three corners are each pulled down to the lava under
    /// them; `dLib_calc_QuatFromTriangle` slerps the ground quat a quarter of
    /// the way to it every frame.
    fn calc_ground_quat(&mut self, pos: Vec3, magma: Option<&Magma>) {
        self.home.x = pos.x;
        self.home.z = pos.z;
        let mut height = magma.map_or(pos.y - 10.0, |magma| magma.check_ypos(pos));
        if height > -99999990.0 {
            self.home.y = 15.0 + (10.0 + height);
        }
        let mut points = [
            Vec3::new(0.0, 0.0, 120.0),
            Vec3::new(103.9, 0.0, -60.0),
            Vec3::new(-103.9, 0.0, -60.0),
        ];
        for point in &mut points {
            *point += self.home;
            height = magma.map_or(pos.y - 10.0, |magma| magma.check_ypos(*point));
            if height > -99999990.0 {
                point.y = 15.0 + height;
            }
        }
        let target = quat_from_triangle(points[0], points[1], points[2]);
        self.ground_quat = self.ground_quat.slerp(target, 0.25);
    }

    /// `ride_call_back` (`:188-210`): the rider's flat offset leans the slab
    /// about the up axis, the height over home shaping the lean's size.
    fn ride_callback(&mut self, pos: Vec3, rider: Vec3) {
        let offset = rider - pos;
        let mut flat = Vec3::new(offset.x, 0.0, offset.z);
        let distance = flat.length();
        if flat.normalize_or_zero() == Vec3::ZERO {
            return;
        }
        let dy = pos.y - self.home.y;
        let h = 0.001 * dy;
        let target = (-distance * (2.0 + 4.0 * h)) as i16;
        add_calc_angle_s2(&mut self.ride_angle, target, 8, 0x200);
        self.ridden = true;
        self.has_rider = true;
        let sine = ssin(self.ride_angle);
        self.ride_target_quat = Quat::from_xyzw(
            flat.x * sine,
            flat.y * sine,
            flat.z * sine,
            scos(self.ride_angle),
        );
    }
}

/// `cLib_addCalc2` (`c_lib.cpp`): the step that lands on the target.
fn add_calc2(value: &mut f32, target: f32, scale: f32, max_step: f32) {
    let delta = (target - *value) * scale;
    if delta.abs() <= max_step {
        *value = target;
    } else {
        *value += delta.clamp(-max_step, max_step);
    }
}

/// `cLib_addCalcPos2` (`c_lib.cpp`): the flat move toward `target`, the vertical
/// taken separately.
fn add_calc_pos2(value: &mut Vec3, target: Vec3, scale: f32, max_step: f32) {
    if *value == target {
        return;
    }
    let mut diff = (*value - target) * scale;
    if diff.length() > max_step {
        let flat = Vec3::new(diff.x, 0.0, diff.z);
        let len = flat.length();
        diff = if len != 0.0 {
            flat * (max_step / len)
        } else {
            Vec3::new(0.0, diff.y, 0.0)
        };
    }
    *value -= diff;
}

/// `daObj::quat_rotBaseY2` (`d_a_obj.cpp:199-220`): the rotation taking `+Y`
/// onto the given direction, the identity when the direction vanishes.
pub fn quat_rot_base_y(vector: Vec3) -> Quat {
    let mut dir = vector;
    if dir.normalize_or_zero() == Vec3::ZERO {
        return Quat::IDENTITY;
    }
    let scale = (2.0 * (Vec3::Y.dot(dir) + 1.0)).sqrt();
    let cross = Vec3::Y.cross(dir);
    if scale.abs() <= 0.0001 {
        return Quat::IDENTITY;
    }
    let inv = 1.0 / scale;
    dir = cross;
    Quat::from_xyzw(dir.x * inv, dir.y * inv, dir.z * inv, 0.5 * scale).normalize()
}

/// `dLib_get_QuatFromTriangle` (`d_lib.cpp:516-524`).
pub fn quat_from_triangle(p0: Vec3, p1: Vec3, p2: Vec3) -> Quat {
    quat_rot_base_y((p1 - p0).cross(p2 - p0))
}

pub fn is_magrock(name: &str) -> bool {
    MAGROCK_ACTORS.contains(&name)
}

/// `liftup_magmarock` (`d_a_obj_flame.cpp:368-408`): the slab inside the flame's
/// lift box takes the flame's point as its carry target.
fn take_lifts(actor: &Actor, rock: &mut Magrock, targets: &super::flame::FlameTargets) {
    for ask in &targets.asks {
        let flat = Vec3::new(ask.pos.x, 0.0, ask.pos.z);
        let here = Vec3::new(actor.pos.x, 0.0, actor.pos.z);
        if flat.distance(here) >= ask.radius {
            continue;
        }
        if actor.pos.y <= ask.bottom || actor.pos.y >= ask.top {
            continue;
        }
        rock.lift_target = ask.pos;
        rock.lift_requested = true;
        rock.before_lift_requested = ask.big_lift;
    }
}

pub fn control(
    mut rocks: Query<(Entity, &mut Actor, &mut Magrock), Without<Player>>,
    mut extra: ResMut<ExtraPlatforms>,
    rides: Res<RideEvents>,
    magma: Option<Res<Magma>>,
    _stories: Res<StoryBits>,
    targets: Option<Res<super::flame::FlameTargets>>,
    mut commands: Commands,
) {
    for (entity, mut actor, mut rock) in &mut rocks {
        let rock = &mut *rock;
        let actor = &mut *actor;
        if !rock.entered {
            rock.entered = true;
            rock.create_init(actor.pos, actor.parameters);
        }
        if let Some(targets) = targets.as_deref() {
            take_lifts(actor, rock, targets);
        }
        let lifted = rock.lift_requested;
        rock.calc_ground_quat(actor.pos, magma.as_deref());
        if lifted {
            actor.speed.y = 0.0;
            rock.lift_step(actor);
        } else {
            rock.integrate(actor);
        }
        if rock.run_process() {
            let _ = commands.entity(entity).despawn();
            continue;
        }
        rock.play_anim();
        let cos = scos(rock.quake_angle);
        let sin = ssin(rock.quake_angle);
        actor.shape_angle[0] = (rock.quake_amplitude * cos) as i16;
        actor.shape_angle[2] = (rock.quake_amplitude * sin) as i16;
        if !rock.ridden {
            rock.ride_target_quat = Quat::IDENTITY;
        }
        rock.ride_quat = rock.ride_quat.slerp(rock.ride_target_quat, 0.25);
        rock.ridden = false;
        for (source, rider) in &rides.0 {
            if *source == entity {
                rock.ride_callback(actor.pos, *rider);
            }
        }
        rock.lift_requested = false;
        rock.before_lift_requested = false;
        extra.0.retain(|platform| platform.source != Some(entity));
        extra.0.push(Platform {
            pos: rock.home,
            afloat: true,
            sink: 0.0,
            drive_x: 0.0,
            drive_z: 0.0,
            source: Some(entity),
            half_x: rock.half_x,
            half_z: rock.half_z,
        });
    }
}
