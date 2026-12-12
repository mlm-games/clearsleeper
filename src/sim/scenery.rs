use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;

/// Every stage string in `tww/src/d/d_stage.cpp` that resolves to `fpcNm_GRASS_e`, which is the
/// process `daGrass_Create` registers as `g_profile_GRASS` (`d_a_grass.cpp:207`).
pub const SCENERY_ACTORS: [&str; 12] = [
    "kusax1",  // <- d_stage.cpp:438
    "kusax7",  // <- d_stage.cpp:439
    "kusax21", // <- d_stage.cpp:440
    "flower",  // <- d_stage.cpp:441
    "flwr7",   // <- d_stage.cpp:442
    "flwr17",  // <- d_stage.cpp:443
    "pflower", // <- d_stage.cpp:444
    "pflwrx7", // <- d_stage.cpp:445
    "swood",   // <- d_stage.cpp:446
    "swood3",  // <- d_stage.cpp:447
    "swood5",  // <- d_stage.cpp:448
    "Grass",   // <- d_stage.cpp:1259
];

/// `daGrass_Create` (`:33-193`) is the entire actor. It reads three parameters -
/// `getItemNo = (param >> 6) & 0x3F` (`:17`), `getKind = (param >> 4) & 0x03` (`:18`) and
/// `getType = (param >> 0) & 0x0F` (`:19`) - then pushes one scenery instance per entry of
/// `l_offsetData[getType]` (`:119-128`, eight rows) into the global registries
/// `dComIfGp_getGrass()` (`:152`), `dComIfGp_getTree()` (`:166`) or `dComIfGp_getFlower()`
/// (`:187`), and returns `cPhs_ERROR_e` unconditionally (`:192`).
///
/// The function has no `_execute`, no `_draw` and no AT or Tg collider -
/// `g_profile_GRASS` (`:203-218`) is `fopAcStts_UNK40000_e`, layer CURRENT, list
/// `0x0007`, `fopAc_CULLBOX_0_e` (`:217`). Retail therefore spawns the process
/// and cancels it inside Create (`f_pc_create_req.cpp:106-108`), so the entity
/// never runs a tick; the instances it registered stay in the grass/tree/flower
/// packets for the stage's lifetime.
///
/// `daGrass_IsDelete` returning `TRUE` (`:23-25`) only accepts a delete request;
/// it is not a second despawn.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scenery {
    pub refused: bool,
    pub prm: u32,
}

impl Scenery {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            refused: true,
            prm: parameters,
        }
    }
}

pub fn is_scenery(name: &str) -> bool {
    SCENERY_ACTORS.contains(&name)
}

/// `l_offsetData` (`d_a_grass.cpp:119-128`): per-type instance offsets from the
/// actor's position. Types 0 and 1 share `l_setType0`'s array at counts 1 and 7.
const OFFSETS: [&[(i16, i16)]; 7] = [
    &[
        (0, 0),
        (3, -50),
        (-2, 50),
        (50, 27),
        (52, -25),
        (-50, 22),
        (-50, -29),
    ],
    &[
        (-18, 76),
        (-15, 26),
        (133, 0),
        (80, 23),
        (86, -83),
        (33, -56),
        (83, -27),
        (-120, -26),
        (-18, -74),
        (-20, -21),
        (-73, 1),
        (-67, -102),
        (-21, 126),
        (-120, -78),
        (-70, -49),
        (32, 103),
        (34, 51),
        (-72, 98),
        (-68, 47),
        (33, -5),
        (135, -53),
    ],
    &[(-75, -50), (75, -25), (14, 106)],
    &[
        (-24, -28),
        (27, -28),
        (-21, 33),
        (-18, -34),
        (44, -4),
        (41, 10),
        (24, 39),
    ],
    &[
        (-55, -22),
        (-28, -50),
        (-77, 11),
        (55, -44),
        (83, -71),
        (11, -48),
        (97, -34),
        (-74, -57),
        (31, 58),
        (59, 30),
        (13, 23),
        (-12, 54),
        (55, 97),
        (10, 92),
        (33, -10),
        (-99, -27),
        (40, -87),
    ],
    &[
        (0, 3),
        (-26, -29),
        (7, -25),
        (31, -5),
        (-7, 40),
        (-35, 15),
        (23, 32),
    ],
    &[(-40, 0), (0, 0), (80, 0), (-80, 0), (40, 0)],
];
const OFFSET_COUNTS: [usize; 8] = [1, 7, 21, 3, 7, 17, 7, 5];
const OFFSET_TABLE: [usize; 8] = [0, 0, 1, 2, 3, 4, 5, 6];

/// One registered scenery instance: `kind` 0 grass, 1 tree, 2 white flower,
/// 3 pink flower (the registries `newData` pushes into).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneryInstance {
    pub pos: Vec3,
    pub kind: u8,
    pub room: i8,
}

/// The grass/tree/flower registries (`dComIfGp_getGrass` and kin), held flat
/// because the draw packets only ever append for a stage's lifetime.
#[derive(Resource, Debug, Default)]
pub struct SceneryInstances(pub Vec<SceneryInstance>);

pub fn control(
    fallen: Query<(Entity, &Actor, &Scenery)>,
    mut instances: ResMut<SceneryInstances>,
    mut commands: Commands,
) {
    for (entity, actor, grass) in &fallen {
        if !grass.refused {
            continue;
        }
        let kind = ((grass.prm >> 4) & 0x03) as u8;
        let ty = (grass.prm & 0x0F) as usize;
        let (count, table) = if ty < 8 {
            (OFFSET_COUNTS[ty], OFFSETS[OFFSET_TABLE[ty]])
        } else {
            (0, OFFSETS[0])
        };
        let yaw = super::walk::from_s16(actor.angle[1]);
        let (sin, cos) = yaw.sin_cos();
        for &(ox, oz) in table.iter().take(count) {
            let (x, z) = if kind == 1 {
                (
                    f32::from(ox) * cos + f32::from(oz) * sin,
                    f32::from(oz) * cos - f32::from(ox) * sin,
                )
            } else {
                (f32::from(ox), f32::from(oz))
            };
            instances.0.push(SceneryInstance {
                pos: Vec3::new(actor.pos.x + x, actor.pos.y, actor.pos.z + z),
                kind,
                room: actor.room,
            });
        }
        let _ = commands.entity(entity).despawn();
    }
}

pub fn init(world: &mut World) {
    world.init_resource::<SceneryInstances>();
}
