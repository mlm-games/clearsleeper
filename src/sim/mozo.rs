//! `daMozo_c` (`tww/src/d/actor/d_a_mozo.cpp`): the Moblin statue that turns
//! its head and breathes fire (or fires beams) at the player.
//!
//! Ported: the type row (`CreateInit` `:569-644`), the activation box
//! (`checkRange` `:486-518`), the process machine (`wait_proc` `:279-300`,
//! `search_beam_proc` `:311-347`, `search_fire_proc` `:359-445`,
//! `towait_proc` `:446-485`) and the head's joint outputs
//! (`nodeCallBackBeam` `:123-157`, `nodeCallBackFire` `:158-188`) computed from
//! the model's bind-pose `atama_j` joint, read through
//! `assets::load_actor_joints`.
//!
//! Documented substitutions: the animation frame gates (`getFrame() > 30`,
//! `getEndFrame() - 1`, `getFrame() > getEndFrame() - 50`) become timers, the
//! model animation player being absent.
//!
//! Dropped, each needing a system the port lacks: the model draw with its
//! `btk`/`brk`; the two `Beam` children (`:592-600`), the port's Beam having no
//! parent channel - their start/end positions are kept on this component; the
//! `dCcD_Cps` fire body; the fire particles; the player-flying and
//! grab-wear tests (`checkPlayerFly`, `checkGrabWear`); and every sound.

use bevy_ecs::prelude::*;
use glam::{Mat4, Quat, Vec3};

use super::actor::Actor;
use super::collision::Collision;
use super::player::Player;
use super::walk::from_s16;

pub const MOZO_ACTORS: [&str; 1] = ["moZOU"];

const TYPE_BEAM: u8 = 0;
const TYPE_FIRE: u8 = 1;

const PROC_WAIT: u8 = 0;
const PROC_BEAM: u8 = 1;
const PROC_FIRE: u8 = 2;
const PROC_TOWAIT: u8 = 3;

/// `checkRange`'s HIO rows (`:107-118`): the in and out boxes.
const RANGE_IN: f32 = 1000.0;
const RANGE_OUT: f32 = 1200.0;
const ANGLE_IN: i16 = 0x2000;
const ANGLE_OUT: i16 = 0x2800;
/// The player must be this far below the statue.
const BELOW: f32 = -280.0;
/// `mTargetOffset` (`:101-103`).
const TARGET_OFFSET: Vec3 = Vec3::new(0.0, -300.0, 600.0);
/// The head offsets (`:129-132`, `:164-165`).
const HEAD_START: Vec3 = Vec3::new(60.0, -20.0, 0.0);
const HEAD_END: Vec3 = Vec3::new(1250.0, -250.0, 0.0);
const FIRE_END: Vec3 = Vec3::new(5000.0, 0.0, 0.0);

const OPEN_FRAMES: i32 = 30;
const FIRE_FRAMES: i16 = 60;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Mozo {
    pub entered: bool,
    pub kind: u8,
    pub process: u8,
    pub timer: i32,
    pub fire_timer: i16,
    /// The head joint's bind matrix in model space, `atama_j`.
    pub head_local: Mat4,
    pub head_found: bool,
    /// The head rotation the statue aims with (`mQuatRotation`).
    pub quat: Quat,
    // The joint outputs, kept so the fire capsule is real geometry.
    pub head_pos: Vec3,
    pub head_end: Vec3,
    pub beam_start: Vec3,
    pub beam_end: Vec3,
    pub beam_l: Vec3,
    pub beam_r: Vec3,
    pub fire_start: Vec3,
    pub fire_end: Vec3,
    /// The fire capsule of this frame.
    pub fire_segment: (Vec3, Vec3, f32),
}

impl Mozo {
    pub fn spawn(parameters: u32, joints: Option<&crate::j3d::bdl::RoomMesh>) -> Self {
        let mut kind = (parameters & 0xFF) as u8;
        if kind == 0xFF {
            kind = 0;
        }
        let kind = kind.min(2);
        let (head_local, head_found) = joints
            .and_then(|joints| {
                let node = joints.find_node_id(b"atama_j")?;
                let transform = joints.node_transform(node)?;
                Some((transform, true))
            })
            .unwrap_or((Mat4::IDENTITY, false));
        Self {
            entered: false,
            kind,
            process: PROC_WAIT,
            timer: 0,
            fire_timer: 0,
            head_local,
            head_found,
            quat: Quat::IDENTITY,
            head_pos: Vec3::ZERO,
            head_end: Vec3::ZERO,
            beam_start: Vec3::ZERO,
            beam_end: Vec3::ZERO,
            beam_l: Vec3::ZERO,
            beam_r: Vec3::ZERO,
            fire_start: Vec3::ZERO,
            fire_end: Vec3::ZERO,
            fire_segment: (Vec3::ZERO, Vec3::ZERO, 0.0),
        }
    }

    /// The actor's model matrix from its transform (`set_mtx` `:242-252`).
    fn model_matrix(actor: &Actor) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            actor.scale,
            Quat::from_euler(
                glam::EulerRot::YXZ,
                from_s16(actor.shape_angle[1]),
                from_s16(actor.shape_angle[0]),
                from_s16(actor.shape_angle[2]),
            ),
            actor.pos,
        )
    }

    /// The two node callbacks (`:123-188`): the head world matrix gives the
    /// head points, and the same matrix with the aim rotation spliced in gives
    /// the beam and fire points.
    fn update_joints(&mut self, actor: &Actor) {
        let head_world = Self::model_matrix(actor) * self.head_local;
        self.head_pos = head_world.transform_point3(HEAD_START);
        self.head_end = head_world.transform_point3(HEAD_END);
        let trans = head_world.w_axis.truncate();
        let mut rotation = head_world;
        rotation.w_axis = glam::Vec4::W;
        let aim = Mat4::from_quat(self.quat) * rotation;
        let m = Mat4::from_translation(trans) * aim;
        self.beam_start = m.transform_point3(HEAD_START);
        self.beam_end = m.transform_point3(HEAD_END);
        self.beam_l = m.transform_point3(Vec3::new(HEAD_START.x, HEAD_START.y, 12.5));
        self.beam_r = m.transform_point3(Vec3::new(HEAD_START.x, HEAD_START.y, -12.5));
        self.fire_start = m.transform_point3(Vec3::ZERO);
        self.fire_end = m.transform_point3(FIRE_END);
        // The fire capsule (`:404-420`): 45 per timer capped at 600 long and
        // 3 per timer capped at 80 wide, from the head toward its aim.
        let dir = (self.fire_end - self.fire_start).normalize_or_zero();
        let length = (45.0 * f32::from(self.fire_timer)).min(600.0);
        let radius = (3.0 * f32::from(self.fire_timer)).min(80.0);
        self.fire_segment = (self.fire_start, self.fire_start + dir * length, radius);
    }

    /// `checkRange` (`:486-518`): the player below the statue, inside the box
    /// and cone the parameter picks.
    fn check_range(&self, actor: &Actor, player: Vec3, ground: f32, param: u8) -> bool {
        let delta = Vec3::new(player.x, ground, player.z) - actor.pos;
        if delta.y > BELOW {
            return false;
        }
        let (range, max_angle) = if param == 0 {
            (RANGE_IN, ANGLE_IN)
        } else {
            (RANGE_OUT, ANGLE_OUT)
        };
        let dir = Vec3::new(
            from_s16(actor.shape_angle[1]).sin(),
            0.0,
            from_s16(actor.shape_angle[1]).cos(),
        );
        let inprod = delta.dot(dir);
        let flat = Vec3::new(delta.x, 0.0, delta.z).length();
        let target = super::walk::to_s16(delta.x.atan2(delta.z));
        let diff = i32::from(target.wrapping_sub(actor.shape_angle[1]).unsigned_abs());
        flat < range && i32::from(max_angle) > diff && inprod > 200.0
    }

    fn aim(&mut self, target: Vec3, head_dir: Vec3) {
        let from = head_dir.normalize_or_zero();
        let to = (target - self.head_pos).normalize_or_zero();
        if from == Vec3::ZERO || to == Vec3::ZERO {
            return;
        }
        let target_quat = Quat::from_rotation_arc(from, to);
        self.quat = self.quat.slerp(target_quat, 0.2);
    }
}

pub fn is_mozo(name: &str) -> bool {
    name == MOZO_ACTORS[0]
}

#[allow(clippy::too_many_arguments)]
pub fn control(
    collision: Option<Res<Collision>>,
    players: Query<&Player>,
    mut statues: Query<(&mut Actor, &mut Mozo), Without<Player>>,
) {
    let player = players.iter().next().copied();
    for (mut actor, mut mozo) in &mut statues {
        let actor = &mut *actor;
        let mozo = &mut *mozo;
        if !mozo.entered {
            mozo.entered = true;
        }
        mozo.update_joints(actor);
        let ground = player
            .map(|player| {
                super::ground::surface(collision.as_deref(), player.pos).unwrap_or(player.pos.y)
            })
            .unwrap_or(0.0);
        let in_range = player.is_some_and(|player| mozo.check_range(actor, player.pos, ground, 0));
        match mozo.process {
            PROC_WAIT => {
                if in_range {
                    mozo.process = match mozo.kind {
                        TYPE_FIRE => PROC_FIRE,
                        _ => PROC_BEAM,
                    };
                    mozo.timer = 0;
                }
            }
            PROC_BEAM => {
                mozo.timer += 1;
                if mozo.timer > OPEN_FRAMES {
                    let target = actor.pos + TARGET_OFFSET;
                    let head_dir = mozo.head_end - mozo.head_pos;
                    mozo.aim(target, head_dir);
                }
                if !player.is_some_and(|player| mozo.check_range(actor, player.pos, ground, 1)) {
                    mozo.process = PROC_TOWAIT;
                    mozo.timer = 0;
                }
            }
            PROC_FIRE => {
                mozo.timer += 1;
                let target = actor.pos + yrot(TARGET_OFFSET, actor.shape_angle[1]);
                let head_dir = mozo.head_end - mozo.head_pos;
                mozo.aim(target, head_dir);
                if mozo.timer > OPEN_FRAMES {
                    mozo.fire_timer = mozo.fire_timer.saturating_add(1);
                    if mozo.fire_timer > FIRE_FRAMES {
                        mozo.process = PROC_TOWAIT;
                        mozo.timer = 0;
                    }
                }
                if !player.is_some_and(|player| mozo.check_range(actor, player.pos, ground, 1)) {
                    mozo.process = PROC_TOWAIT;
                    mozo.timer = 0;
                }
            }
            PROC_TOWAIT => {
                mozo.quat = mozo.quat.slerp(Quat::IDENTITY, 0.05);
                mozo.fire_timer = 0;
                mozo.timer += 1;
                if mozo.timer > OPEN_FRAMES {
                    mozo.process = PROC_WAIT;
                    mozo.timer = 0;
                }
            }
            _ => {}
        }
    }
}

fn yrot(v: Vec3, yaw: i16) -> Vec3 {
    let (s, c) = from_s16(yaw).sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}
