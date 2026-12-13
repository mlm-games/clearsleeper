use glam::{Mat4, Vec2, Vec3};
use repame_view3d::{
    BatchDesc, CullMode, Frame3d, MeshGroup, OrbitCamera, Rgb, SceneFilter, SceneUpload,
    ShadingModel, SkinnedMesh, TevStage,
};

use crate::assets::WeatherPage;
use crate::j3d::bdl::{LAYER_SIZE, RoomGroup, RoomMesh, SKIN_INFLUENCES};

pub const LINK_ARCHIVE: &str = "Link";

pub const SKY: [f32; 4] = [0.44, 0.70, 0.94, 1.0];
const GROUND: Rgb = [0.24, 0.42, 0.22];
const WALL: Rgb = [0.48, 0.20, 0.20];
const WALL_HEIGHT: f32 = 30.0;
const WALL_THICKNESS: f32 = 8.0;

/// `b_sea_tex0and2.bti` is 256x256 and `b_wyurayura_tex1.bti` is 64x64 inside
/// the renderer's 512x512 page. The yura scroll rides in `kcolors[3].y`,
/// the cell's flatness in `.z`, and the BG1 colour register in `kcolors[2]`.
///
/// The combiner is the one `d_a_sea.cpp:821-837` sets: stage 0 writes
/// `(1 - tex0)·C0 + tex0·K0` to register 2, stage 1 writes
/// `(1 - tex2)·C0 + tex2·K1` to prev, and stage 2 mixes the two by prev's
/// alpha. `C0` is the BG1 light register (`GXSetTevColor(TEVREG0, colorDif)`),
/// `K0` the flatness blend of BG1's colour and light, `K1` the light register
/// dimmed by flatness.
const SEA_WARP_FRAGMENT: &str = r#"
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let sea_page = i32(page_of(0u) + 0.5);
    let yura_page = i32(page_of(1u) + 0.5);
    let scroll = material.kcolors[3];
    let amb = material.kcolors[2].rgb;
    let dif = in.color;
    let yura_raw = (in.uv + vec2<f32>(scroll.x, scroll.y)) * vec2<f32>(0.125, 0.125);
    let yura = textureSampleGrad(scene_tex, scene_smp, fract(yura_raw), yura_page, dpdx(yura_raw), dpdy(yura_raw));
    let delta = (yura.rg * 2.0 - vec2<f32>(1.0, 1.0)) * 0.15;
    let sea0_raw = (in.uv + delta) * vec2<f32>(0.5, 0.5);
    let sea2_raw = (in.uv + delta + vec2<f32>(0.2, -0.2)) * vec2<f32>(0.5, 0.5);
    let sea0 = textureSampleGrad(scene_tex, scene_smp, fract(sea0_raw), sea_page, dpdx(sea0_raw), dpdy(sea0_raw));
    let sea2 = textureSampleGrad(scene_tex, scene_smp, fract(sea2_raw), sea_page, dpdx(sea2_raw), dpdy(sea2_raw));
    let flat = clamp(scroll.z, 0.0, 1.0);
    let tmp = flat * flat;
    let k0 = mix(dif, amb, tmp);
    let k1 = dif * (1.0 - tmp / 10.0);
    let c2 = mix(dif, k0, sea0.rgb);
    let prev = mix(dif, k1, sea2.rgb);
    let aprev = sea0.a;
    var outColor = vec4<f32>(mix(prev, c2, aprev), in.alpha);
    let fog_t = clamp((in.view_depth - material.fog_range.x) / max(material.fog_range.y - material.fog_range.x, 1e-6), 0.0, 1.0) * material.fog.a;
    outColor = mix(outColor, vec4<f32>(material.fog.rgb, outColor.a), fog_t);
    let rgb = repame_tonemap(outColor.rgb, camera.fog_range.z, camera.fog_range.w);
    return vec4<f32>(rgb, outColor.a);
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorKind {
    Enemy,
    Pickup,
    Talker,
    Ship,
    Bomb,
    Arrow,
    Boomerang,
    Spear,
    Balloon,
    Warship,
    Cannon,
    Fire,
    Gull,
    Scenery,
    /// Procedural wooden boxes (`d_wood.cpp` has no J3D model, just GX display lists).
    Wood,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorView {
    pub pos: Vec3,
    pub kind: ActorKind,
    pub item: u8,
    pub height: f32,
    pub half: f32,
    /// The BCK an actor's own frame cursor is on. One field for every actor so the view can
    /// skin any of them the same way it skins the player ([`PlayerAnm`]).
    pub anm: Option<ActorAnm>,
    /// Whether this actor is drawn from a real model instead of a box.
    pub modeled: bool,
}

/// The animation an actor's sim cursor is on: the object archive and resource id its own anm
/// table named, then the frame and wrap the cursor reached (`dNpc_setAnmIDRes`, `d_npc.cpp:546-563`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorAnm {
    pub archive: &'static str,
    pub bck: i32,
    pub frame: f32,
    pub looping: bool,
}

/// The bck a demo step put the player on, and the frame the demo has reached in it
/// ([`crate::sim::link_demo::PlayerAnm`]).
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerAnm {
    pub stem: String,
    pub frame: f32,
    /// Walk and dash loop; a cutscene morf and a sword cut hold their last frame.
    pub looping: bool,
}

/// The equipped sword and shield item ids, `dComIfGs_getSelectEquip(0/1)`
/// (`d_save.h:46`). `0xFF` means none (`inventory::NO_ITEM`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayerEquipment {
    pub sword: u8,
    pub shield: u8,
}

/// A parts model attached at one of the body's joints, the port's `setBaseTRMtx` target
/// (`tww/src/d/actor/d_a_player_main.cpp:1150-1159`,
/// `wwhd/wwhd_src/d/actor/d_a_player_main_04.cpp:3174-3181`).
#[derive(Clone, Copy)]
pub struct AttachedPart<'a> {
    pub mesh: &'a RoomMesh,
    pub body_joint: usize,
    /// A part-local BCK pose and the frame to sample it at. `None` uses the model's bind pose.
    pub anim: Option<(&'a crate::j3d::bck::Morph, f32)>,
    /// Joint-local offset applied before the body joint matrix: the back-mount transform for a
    /// shield that is not being wielded (`tww/src/d/actor/d_a_player_main.cpp:1312-1319`,
    /// `wwhd/wwhd_src/d/actor/d_a_player_main_04.cpp:3231-3234`).
    pub local: Mat4,
    /// Yaw, in model space about the part's own position, added while the mirror shield is stowed
    /// and Link walks or dashes (`tww/src/d/actor/d_a_player_main.cpp:1320-1337`,
    /// `wwhd/wwhd_src/d/actor/d_a_player_main_04.cpp:3235-3255`).
    pub sway: f32,
    /// A material slot and vertex-colour multiplier from a BRK, applied to the matching shape
    /// (`tww/src/d/actor/d_a_player_main.cpp:1222-1254`,
    /// `wwhd/wwhd_src/d/actor/d_a_player_main_04.cpp:3141-3169`).
    pub color: Option<(u16, [f32; 3])>,
    /// A material slot and texture matrix from a BTK, applied to that material's UVs
    /// (`tww/src/d/actor/d_a_player_main.cpp:1261-1268,1283-1294`).
    pub uv: Option<(u16, crate::j3d::btk::UvMatrix)>,
}

impl<'a> AttachedPart<'a> {
    pub fn hand(mesh: &'a RoomMesh, body_joint: usize) -> Self {
        Self {
            mesh,
            body_joint,
            anim: None,
            local: Mat4::IDENTITY,
            sway: 0.0,
            color: None,
            uv: None,
        }
    }

    pub fn back(mesh: &'a RoomMesh, body_joint: usize, mirror: bool) -> Self {
        Self {
            mesh,
            body_joint,
            anim: None,
            local: Mat4::from_translation(Vec3::new(15.5, 4.75, if mirror { -0.2 } else { 0.0 }))
                * Mat4::from_rotation_z(-std::f32::consts::FRAC_PI_2),
            sway: 0.0,
            color: None,
            uv: None,
        }
    }

    /// The sword's scabbard transform on `podA`, used when another item is selected
    /// (`tww/src/d/actor/d_a_player_main.cpp:1272-1277`,
    /// `wwhd/wwhd_src/d/actor/d_a_player_main_04.cpp:3180-3186`).
    pub fn sword_back(mesh: &'a RoomMesh, body_joint: usize) -> Self {
        Self {
            mesh,
            body_joint,
            anim: None,
            local: Mat4::from_translation(Vec3::new(-11.25, 4.5, 0.45))
                * Mat4::from_rotation_z(-0x1C71 as f32 * std::f32::consts::TAU / 65536.0),
            sway: 0.0,
            color: None,
            uv: None,
        }
    }
}

/// One non-Link actor drawn from its own object archive instead of a box: positioned with the
/// actor's own transform, posed by the BCK its sim cursor published (`dNpc_setAnmIDRes`,
/// `tww/src/d/d_npc.cpp:546-563`, HD `d_npc.cpp:58-69`).
#[derive(Clone, Copy)]
pub struct NpcDraw<'a> {
    pub mesh: &'a RoomMesh,
    pub anim: Option<(&'a crate::j3d::bck::Morph, f32)>,
    pub pos: Vec3,
    pub yaw: f32,
    /// Head Y and backbone X deltas post-multiplied onto the already-posed world matrices
    /// (`tww/src/d/actor/d_a_npc_ba1.cpp:97-113`, HD `d_a_npc_ba1.cpp:205-235`).
    pub joint_control: Option<(u16, f32, u16, f32)>,
    /// The cape model hung off the `footL` joint (`d_a_npc_ba1.cpp:2034-2040,294-296`).
    pub cloth: Option<(u16, &'a RoomMesh)>,
    /// A fixed local matrix post-multiplied onto the cloth joint's world
    /// matrix, for a prop the actor hangs off a joint with its own offset
    /// (Aryll's telescope on `handR`, `d_a_npc_ls1.cpp:384-396`).
    pub cloth_local: Option<Mat4>,
    /// The texture-pattern animation entered on the body this frame
    /// (`mBtpAnm.entry`, `tww/src/d/actor/d_a_npc_ls1.cpp:2328`): pattern and
    /// frame cursor.
    pub btp: Option<(&'a crate::j3d::btp::TexPattern, f32)>,
}

/// A blade-tip ribbon sampled from the cut's BCK at past frames, drawn with `blur.bti` the way
/// `copySwBlur` feeds `drawSwBlur` (`tww/src/d/actor/d_a_player_particle.inc:193-309`).
pub struct SwordBlurDraw<'a> {
    pub points: Vec<Vec3>,
    pub rgba: &'a [u8],
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneSnapshot {
    pub player_pos: Vec3,
    pub player_yaw: f32,
    pub player_face: f32,
    /// Linear ground speed, for the stowed mirror shield's walk/dash sway
    /// (`tww/src/d/actor/d_a_player_main.cpp:1331`).
    pub player_speed: f32,
    /// Whether a non-grab item animation is playing, i.e. another item is selected, which sends
    /// the sword to its back scabbard (`tww/src/d/actor/d_a_player_main.cpp:1269-1276`).
    pub item_in_use: bool,
    pub player_anm: Option<PlayerAnm>,
    /// The demo's `ENABLE_SHAPE` value; `1` is Link's casual outfit with the wig.
    pub casual_clothes: bool,
    /// `checkPlayerNoDraw()` (`d_a_player_main.h:1980`), the gate the player's own draw takes
    /// before it submits its model: something raised `daPyFlg0_NO_DRAW`, or the camera carries
    /// `dCamAttnStts_SUBJECT_e` ([`crate::sim::camera::Camera::publish_attention`]).
    pub player_no_draw: bool,
    pub equipment: PlayerEquipment,
    /// Whether the shield sits on the back (`podA`) rather than the hand: retail places it in
    /// hand while wielding the sword or guarding (tww `d_a_player_main.cpp:1301-1319`).
    pub shield_on_back: bool,
    pub bounds_min: Vec2,
    pub bounds_max: Vec2,
    pub ground_y: f32,
    pub walls: bool,
    pub tick: u64,
    pub sky: [f32; 4],
    /// The stage palette's `BG1` light colour, the register the background and
    /// sea materials read (`setLight_bg`, `tww/src/d/d_kankyo.cpp:1093-1300`).
    pub env_tint: [f32; 3],
    /// The stage palette's `BG0`..`BG3` colour and light registers as unit
    /// floats, indexed by the BG slot a room model draws under
    /// (`TEV_TYPE_BG0 + i`, `tww/src/d/actor/d_a_bg.cpp:276`,
    /// `wwhd/wwhd_src/d/actor/d_a_bg.cpp:111`).
    pub env_bg: [Option<([f32; 3], [f32; 3])>; 4],
    pub sea: Option<SeaView>,
    pub actors: Vec<ActorView>,
    /// The stage's registered grass/tree/flower instances (`daGrass_Create`'s
    /// registry pushes), drawn as static tufts.
    pub scenery: Vec<crate::sim::scenery::SceneryInstance>,
    pub particles: Vec<ParticleView>,
    pub billboards: Vec<BillboardView>,
    pub oriented_weather: Vec<OrientedWeatherView>,
}

/// One live emitter as the draw layer needs it: where it is, how big, what
/// colour it has faded to and how far it has rolled.
///
/// `repame-view3d` has no billboard or sprite primitive — its mesh vocabulary
/// is indexed triangles, one texture page and one group alpha — so this is the
/// render seam. The quad below is built from these fields and the camera eye;
/// nothing here pretends to be the retail sprite, which is a `J2DParticle`
/// textured quad whose texel this port has no page for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleView {
    pub pos: Vec3,
    /// Half-extents in the quad's own plane, x across and y up.
    pub half: Vec3,
    pub color: Rgb,
    pub alpha: f32,
    pub roll: f32,
}

/// One camera-facing weather quad, built from the already-simulated rain/sun state
/// (`tww/src/d/d_kankyo_rain.cpp:3946-4117`,
/// `wwhd/wwhd_src/d/d_kankyo_rain_drawRain.cpp:9-156`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BillboardView {
    pub pos: Vec3,
    pub half: Vec2,
    pub color: Rgb,
    pub alpha: f32,
    pub roll: f32,
    /// Page of `App::weather_textures`; stars and flare rays are untextured.
    pub page: WeatherPage,
    pub textured: bool,
    pub depth_test: bool,
}

/// The vrbox dome models and the `Virt` colours they draw under
/// (`d_a_vrbox.cpp:16-92`, `d_a_vrbox2.cpp:28-244`; the HD build's
/// `d_a_vrbox.cpp` draws the same two actors).
pub struct VrboxView<'a> {
    pub sky: &'a crate::j3d::bdl::RoomMesh,
    pub back_cloud: Option<&'a crate::j3d::bdl::RoomMesh>,
    pub kasumi_mae: Option<&'a crate::j3d::bdl::RoomMesh>,
    pub uso_umi: Option<&'a crate::j3d::bdl::RoomMesh>,
    pub sky_color: [f32; 3],
    pub kasumi_color: [f32; 3],
    pub kumo_color: [f32; 3],
    pub kumo_alpha: f32,
    pub uso_color: [f32; 3],
    /// The room's sea level (`FILI`'s `mSeaLevel`), for the dome's height
    /// compensation (`d_a_vrbox.cpp:36-44`).
    pub sea_level: f32,
}

/// Weather drawn on a world-space plane rather than camera-facing (`d_kankyo_rain.cpp:4220-4234`
/// for sibuki's XZ splash, `:5332-5370` for wave's sheared crest).
#[derive(Debug, Clone, PartialEq)]
pub struct OrientedWeatherView {
    pub corners: [[f32; 3]; 4],
    pub color: Rgb,
    pub alpha: f32,
    pub page: WeatherPage,
    pub textured: bool,
    pub depth_test: bool,
    pub background: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeaView {
    pub origin: Vec2,
    pub side: usize,
    pub heights: Vec<f32>,
    /// The wave grid is culled on land cells (`SetCullStopFlag`,
    /// `tww/src/d/d_a_sea.cpp:460-487`); the far skirt still draws.
    pub culled: bool,
    pub color: [f32; 3],
    /// `BG1_C0`, the colour register `dKy_get_seacolor` returns beside the
    /// light one.
    pub ambient: [f32; 3],
    /// UV scroll for the wave texture, from the frame counter (`d_a_sea.cpp:113-130`).
    pub scroll: [f32; 2],
    /// The cell's flatness, used for the retail KCOLOR blend.
    pub flat: f32,
}

pub fn sim_yaw_for_camera(cam_yaw: f32) -> f32 {
    (-cam_yaw.cos()).atan2(-cam_yaw.sin())
}

/// The room's texture pages, as array layers.
///
/// `repame-view3d` creates the batch's pages as one square D2 array texture, and
/// `wgpu-hal`'s GL backend picks the GL texture target from the layer count alone:
/// square D2 textures whose layer count is a multiple of six become cube or cube
/// array textures (`TextureDescriptor::is_cube_compatible`, wgpu-hal issues #1614
/// and #1574), and a single layer becomes a plain 2D texture. The batch still asks
/// for an array view, and WebGL2 has no cube array sampler, so on the web every
/// page of a twelve-page room fails to upload. One unused layer keeps the target a
/// 2D array; no page indexes the padding.
fn array_layers(pages: usize) -> u32 {
    let pages = pages.max(1);
    if pages == 1 || pages % 6 == 0 {
        (pages + 1) as u32
    } else {
        pages as u32
    }
}

pub fn batch_desc(room: Option<&RoomMesh>) -> BatchDesc {
    match room {
        Some(room) => BatchDesc {
            layer_size: LAYER_SIZE,
            layers: array_layers(room.textures.len()),
            filter: SceneFilter::Linear,
            mips: 1,
        },
        None => BatchDesc::default(),
    }
}

/// The batch's page count when the player model's textures share the frame with the room's:
/// the actor's pages sit after the room's, the same order [`build_frame_with_actor`] uploads
/// them in.
pub fn batch_desc_with_actor(
    room: Option<&RoomMesh>,
    actor: Option<&RoomMesh>,
    actor_btp: Option<(&crate::j3d::btp::TexPattern, f32)>,
    hair: Option<&RoomMesh>,
    hands: Option<&RoomMesh>,
    held: &[AttachedPart<'_>],
    npcs: &[NpcDraw<'_>],
    blur: bool,
    weather_pages: usize,
    sea_pages: usize,
) -> BatchDesc {
    match (room, actor, hair, hands) {
        (None, None, None, None)
            if held.is_empty()
                && npcs.is_empty()
                && !blur
                && weather_pages == 0
                && sea_pages == 0 =>
        {
            BatchDesc::default()
        }
        _ => BatchDesc {
            layer_size: LAYER_SIZE,
            layers: array_layers(
                room.map_or(0, |room| room.textures.len())
                    + actor.map_or(0, |actor| {
                        let mut pages = used_pages(actor);
                        if actor_btp.is_some() {
                            for group in &actor.groups {
                                if let Some(page) = btp_page(group, actor_btp)
                                    && !pages.contains(&page)
                                {
                                    pages.push(page);
                                }
                            }
                        }
                        pages.len()
                    })
                    + hair.map_or(0, |hair| used_pages(hair).len())
                    + hands.map_or(0, |hands| used_pages(hands).len())
                    + held
                        .iter()
                        .map(|part| used_pages(part.mesh).len())
                        .sum::<usize>()
                    + npcs
                        .iter()
                        .map(|npc| {
                            npc_pages(npc).len()
                                + npc.cloth.map_or(0, |(_, mesh)| used_pages(mesh).len())
                        })
                        .sum::<usize>()
                    + usize::from(blur)
                    + weather_pages
                    + sea_pages,
            ),
            filter: SceneFilter::Linear,
            mips: 1,
        },
    }
}

/// The actor pages its groups actually name, packed in page order. A BDL archive carries one
/// texture per part (`cl.bdl` has 41, the body uses five), and uploading the unused ones would
/// cost a page each in the frame's texture array.
fn used_pages(actor: &RoomMesh) -> Vec<u32> {
    let mut pages: Vec<u32> = actor
        .groups
        .iter()
        .filter_map(|group| group.texture_page)
        .collect();
    pages.sort_unstable();
    pages.dedup();
    pages
}

/// An NPC's uploaded pages: its own groups' pages plus any page its entered
/// texture pattern swaps in, which the frame uploads and the group accounting
/// must both count or the later pages shift into the sea's slots.
fn npc_pages(npc: &NpcDraw<'_>) -> Vec<u32> {
    let mut pages = used_pages(npc.mesh);
    if npc.btp.is_some() {
        for group in &npc.mesh.groups {
            if let Some(page) = btp_page(group, npc.btp)
                && !pages.contains(&page)
            {
                pages.push(page);
            }
        }
        pages.sort_unstable();
        pages.dedup();
    }
    pages
}

/// `J3DMaterial::load` sets the GX cull mode from the material (`J3DMaterial.cpp:194`), and
/// `GXCullMode` is {none 0, front 1, back 2, all 3} (`GXEnum.h:16-21`). The group keeps the
/// material's own face selection and an all-cull material draws nothing.
fn group_indices(group: &crate::j3d::bdl::RoomGroup) -> (Vec<u32>, CullMode) {
    match group.cull {
        Some(0) => (group.indices.clone(), CullMode::None),
        Some(1) => (group.indices.clone(), CullMode::Front),
        Some(3) => (Vec::new(), CullMode::Back),
        _ => (group.indices.clone(), CullMode::Back),
    }
}

/// The material's alpha test as the renderer's single cutoff. `J3DAlphaComp::load`
/// (`J3DMatBlock.h:745-747`) compares the fragment's alpha against two references and
/// combines them; the renderer discards below one cutoff (`render.rs:322`), so the tests
/// that name a lower bound map onto it and the rest keep every fragment.
fn alpha_cutoff(test: Option<&crate::j3d::bdl::AlphaTest>) -> f32 {
    const NEVER: u8 = 0;
    const LEQUAL: u8 = 3;
    const GREATER: u8 = 4;
    const GEQUAL: u8 = 6;
    const ALWAYS: u8 = 7;
    const OP_AND: u8 = 0;
    const OP_OR: u8 = 1;
    let Some(test) = test else {
        return 0.0;
    };
    if test.comp0 == ALWAYS {
        return 0.0;
    }
    let lower = |comp: u8, reference: u8| -> Option<f32> {
        match comp {
            GREATER => Some((f32::from(reference) + 1.0) / 255.0),
            GEQUAL => Some(f32::from(reference) / 255.0),
            ALWAYS => Some(0.0),
            _ => None,
        }
    };
    if let (Some(first), Some(second)) =
        (lower(test.comp0, test.ref0), lower(test.comp1, test.ref1))
    {
        return match test.op {
            OP_AND => first.max(second),
            OP_OR => first.min(second),
            _ => first.min(second),
        };
    }
    match test.comp0 {
        GEQUAL if test.comp1 == ALWAYS || (test.comp1 == LEQUAL && test.ref1 == u8::MAX) => {
            f32::from(test.ref0) / 255.0
        }
        GREATER if test.comp1 == ALWAYS => (f32::from(test.ref0) + 1.0) / 255.0,
        NEVER => 1.0,
        _ => 0.0,
    }
}

/// `J3DMaterial`'s blend mode and `J3DZModeInfo::mUpdateEnable` (`J3DStruct.h:230-259`). The
/// renderer's transparent pass is the only way to turn depth writes off, so a material that does
/// not update Z joins it even when its blend mode is NONE; with alpha 1 that is the same replace
/// the GX pass does.
fn transparent(group: &crate::j3d::bdl::RoomGroup) -> bool {
    group.blend != crate::j3d::bdl::GX_BM_NONE || !group.z_update
}

/// The texture index a group samples under a texture-pattern animation: the
/// pattern entry keyed on the group's material (`J3DMaterialAnm::calc` writes
/// it through the material's tex block, `J3DMaterialAnm.cpp:60`), or the
/// group's own page when the pattern does not name its material. The player's
/// face pattern lands on the damage variants instead: `initTextureAnime`
/// (`tww/src/d/actor/d_a_player_main.cpp:11827-11860`) attaches the eyeL/eyeR
/// patterns to eyeLdamA/B and eyeRdamA/B and the mayu patterns to mayuL/RdamA/B
/// (mouth stays on mouth), because the plain eye/brow shapes are the ones the
/// draw hides while a face pattern plays.
fn btp_page(
    group: &crate::j3d::bdl::RoomGroup,
    btp: Option<(&crate::j3d::btp::TexPattern, f32)>,
) -> Option<u32> {
    let (pattern, frame) = btp?;
    let material = u16::try_from(group.material?).ok()?;
    let wanted = |entry: usize, id: u16| {
        material == id
            || (matches!(
                pattern.names.get(entry).map(|name| name.as_str()),
                Some("eyeL" | "eyeR" | "mayuL" | "mayuR")
            ) && (material == id.wrapping_add(1) || material == id.wrapping_add(2)))
    };
    pattern
        .material_ids
        .iter()
        .enumerate()
        .find(|(entry, id)| **id != u16::MAX && wanted(*entry, **id))
        .map(|(entry, _)| entry)
        .and_then(|entry| pattern.tex_no(entry, frame))
        .map(u32::from)
}

fn actor_page(group: &crate::j3d::bdl::RoomGroup, pages: &[u32], page_base: u32) -> u32 {
    group
        .texture_page
        .and_then(|page| pages.iter().position(|candidate| *candidate == page))
        .map_or(page_base, |slot| page_base + slot as u32)
}

pub fn build_frame(snapshot: &SceneSnapshot, cam: OrbitCamera, room: Option<&RoomMesh>) -> Frame3d {
    let cam = OrbitCamera {
        target: Vec3::new(
            snapshot.player_pos.x,
            snapshot.ground_y,
            snapshot.player_pos.z,
        ),
        ..cam
    };
    build_frame_with_actor(
        snapshot,
        cam,
        room,
        None,
        None,
        None,
        None,
        None,
        &[],
        &[],
        None,
        &[],
        None,
        None,
        None,
    )
}

pub fn build_frame_with_actor(
    snapshot: &SceneSnapshot,
    cam: OrbitCamera,
    room: Option<&RoomMesh>,
    actor: Option<&RoomMesh>,
    actor_anim: Option<&crate::assets::PlayerIdle>,
    player_btp: Option<(&crate::j3d::btp::TexPattern, f32)>,
    hair: Option<&RoomMesh>,
    hands: Option<&RoomMesh>,
    held: &[AttachedPart<'_>],
    npcs: &[NpcDraw<'_>],
    blur: Option<&SwordBlurDraw<'_>>,
    weather_textures: &[Option<(Vec<u8>, u32, u32)>],
    sea_texture: Option<&(Vec<u8>, u32, u32)>,
    sea_yura_texture: Option<&(Vec<u8>, u32, u32)>,
    vrbox: Option<&VrboxView<'_>>,
) -> Frame3d {
    let vrbox_pages: usize = vrbox.map_or(0, |view| {
        [
            Some(view.sky),
            view.back_cloud,
            view.kasumi_mae,
            view.uso_umi,
        ]
        .into_iter()
        .flatten()
        .map(|mesh| used_pages(mesh).len())
        .sum()
    });
    let mut frame = Frame3d {
        cam,
        // The decomp clipper opens at 100000 units (tww/src/JSystem/J3DU/J3DUClipper.cpp:20),
        // far beyond view3d's 2000 default. Raise both planes so distant islands and the sea
        // horizon draw at the retail distance instead of vanishing at the default cutoff.
        clip: Some([0.5, 100_000.0]),
        background: if std::env::var_os("CS_NO_SKY").is_some() {
            None
        } else {
            Some(snapshot.sky)
        },
        desc: batch_desc_with_actor(
            room,
            actor,
            player_btp,
            hair,
            hands,
            held,
            npcs,
            blur.is_some(),
            (if snapshot.billboards.is_empty() && snapshot.oriented_weather.is_empty() {
                0
            } else {
                weather_textures.len()
            }) + vrbox_pages,
            if sea_texture.is_some() && sea_yura_texture.is_some() {
                2
            } else {
                usize::from(sea_texture.is_some())
            },
        ),
        // Retail culls by the view frustum (`J3DShape` / `J3DViewMtx`); the GameCube has
        // no hierarchical-Z test, so the engine's armed-by-default occlusion feed would
        // both cull groups this port never asked it to and append a depth pass + readback
        // whose pyramid nobody reads.
        occlusion_feed: None,
        ..Frame3d::default()
    };
    let eye = frame.cam.eye();
    // Sea texture sits in the first page after every player, NPC, blur and weather page — the
    // same slot `batch_desc_with_actor` budgets as the final page.
    let sea_page = room.map_or(0, |r| r.textures.len()) as u32
        + actor.map_or(0, |a| {
            let mut pages = used_pages(a);
            if player_btp.is_some() {
                for group in &a.groups {
                    if let Some(page) = btp_page(group, player_btp)
                        && !pages.contains(&page)
                    {
                        pages.push(page);
                    }
                }
            }
            pages.len()
        }) as u32
        + hair.map_or(0, |h| used_pages(h).len()) as u32
        + hands.map_or(0, |h| used_pages(h).len()) as u32
        + held.iter().map(|p| used_pages(p.mesh).len()).sum::<usize>() as u32
        + npcs
            .iter()
            .map(|n| npc_pages(n).len() + n.cloth.map_or(0, |(_, mesh)| used_pages(mesh).len()))
            .sum::<usize>() as u32
        + u32::from(blur.is_some())
        + vrbox_pages as u32
        + if snapshot.billboards.is_empty() && snapshot.oriented_weather.is_empty() {
            0
        } else {
            weather_textures.len() as u32
        };
    // `GXSetTevIndWarp` on the sea material (tww d_a_sea.cpp:726-760, HD
    // d_a_sea.cpp:1514-1560). Unit 0 is the sea sheet, unit 1 the yura sheet;
    // the fragment warps unit 0's UVs by the yura texel through GX's 0.3
    // matrix with exponent -1, i.e. a 0.15 offset from the signed texel.
    let sea_material = if sea_texture.is_some() && sea_yura_texture.is_some() {
        let mut model = ShadingModel::default();
        model.stages[0].page = sea_page;
        model.stages.push(TevStage {
            tex_unit: 1,
            page: sea_page + 1,
            ..TevStage::default()
        });
        if let Some(sea) = &snapshot.sea {
            model.kcolors[2] = [sea.ambient[0], sea.ambient[1], sea.ambient[2], 0.0];
            model.kcolors[3] = [sea.scroll[0], sea.scroll[1], sea.flat, 0.0];
        }
        model.forward_fragment = Some(SEA_WARP_FRAGMENT);
        let index = frame.materials.len();
        frame.materials.push(model);
        Some(index)
    } else {
        None
    };
    match room {
        Some(room) => {
            let mut slots: Vec<Option<usize>> = vec![None; room.materials.len()];
            for (index, group) in room.groups.iter().enumerate() {
                let material = group.material.and_then(|material| {
                    let material = usize::from(material);
                    if material >= slots.len() {
                        return None;
                    }
                    if slots[material].is_none() {
                        let slot = &room.materials[material];
                        let mut model = slot.model.clone()?;
                        for stage in &mut model.stages {
                            if let Some(page) = slot
                                .tex_nos
                                .get(usize::from(stage.tex_unit))
                                .copied()
                                .flatten()
                            {
                                stage.page = u32::from(page);
                            }
                        }
                        // `setLightTevColorType_sub` writes only register 0, keeping the
                        // material's authored alpha: K0 from the bank's light colour and
                        // C0 from its colour (`tww/src/d/d_kankyo.cpp:1764-1853`,
                        // `wwhd/wwhd_src/d/d_kankyo_6.cpp:933,967`). The bank is the
                        // group's own BG slot.
                        if let Some((c0, k0)) = snapshot.env_bg[usize::from(group.bg).min(3)] {
                            model.kcolors[0] = [k0[0], k0[1], k0[2], model.kcolors[0][3]];
                            model.tev_regs[1] = [c0[0], c0[1], c0[2], model.tev_regs[1][3]];
                        }
                        slots[material] = Some(frame.materials.len());
                        frame.materials.push(model);
                    }
                    slots[material]
                });
                frame.push(room_group(
                    room,
                    group,
                    index,
                    snapshot.env_tint,
                    material,
                    snapshot.tick,
                ));
            }
            frame
                .uploads
                .extend(
                    room.textures
                        .iter()
                        .enumerate()
                        .map(|(page, texture)| SceneUpload {
                            page: page as u32,
                            x: 0,
                            y: 0,
                            w: texture.width,
                            h: texture.height,
                            rgba: texture.rgba.clone(),
                        }),
                );
        }
        None => frame.push(ground_group(snapshot)),
    }
    if !snapshot.scenery.is_empty() {
        frame.push(scenery_group(snapshot));
    }
    if let Some(sea) = &snapshot.sea {
        // tww d_a_sea.cpp:680-812 draws a flat far surface beyond the wave grid;
        // the grid alone stops at 52 units of 800 and leaves the horizon empty.
        frame.push(sea_far_group(
            sea,
            eye,
            sea_texture.map(|_| sea_page),
            sea_material,
        ));
        if !sea.culled {
            frame.push(sea_group(
                sea,
                eye,
                sea_texture.map(|_| sea_page),
                sea_material,
            ));
        }
    }
    if let Some((rgba, width, height)) = sea_texture {
        frame.uploads.push(SceneUpload {
            page: sea_page,
            x: 0,
            y: 0,
            w: *width,
            h: *height,
            rgba: rgba.clone(),
        });
    }
    if let Some((rgba, width, height)) = sea_yura_texture {
        frame.uploads.push(SceneUpload {
            page: sea_page + 1,
            x: 0,
            y: 0,
            w: *width,
            h: *height,
            rgba: rgba.clone(),
        });
    }
    if snapshot.walls {
        frame.push(walls_group(snapshot, eye));
    }
    if !snapshot.actors.is_empty() {
        frame.push(actors_group(snapshot, eye));
    }
    for particle in particle_groups(snapshot, eye) {
        frame.push(particle);
    }
    // `checkPlayerNoDraw()` (`d_a_player_main.h:1980`): a raised `daPyFlg0_NO_DRAW` keeps the
    // player's model out of the frame.
    if let Some(mesh) = actor.filter(|_| !snapshot.player_no_draw) {
        let page_base = room.map_or(0, |room| room.textures.len() as u32);
        let mut pages = used_pages(mesh);
        if player_btp.is_some() {
            for group in &mesh.groups {
                if let Some(page) = btp_page(group, player_btp)
                    && !pages.contains(&page)
                {
                    pages.push(page);
                }
            }
            pages.sort_unstable();
            pages.dedup();
        }
        for (slot, page) in pages.iter().enumerate() {
            let Some(texture) = mesh.textures.get(*page as usize) else {
                continue;
            };
            frame.uploads.push(SceneUpload {
                page: page_base + slot as u32,
                x: 0,
                y: 0,
                w: texture.width,
                h: texture.height,
                rgba: texture.rgba.clone(),
            });
        }
        let pose = match actor_anim {
            Some(anim) => anim.pose_named(
                snapshot
                    .player_anm
                    .as_ref()
                    .map(|anm| (anm.stem.as_str(), anm.frame, anm.looping)),
                // The bck tracks are keyed at 60 Hz and this sim steps at 30 Hz
                // ([`crate::SIM_HZ`]), so a sim tick is two animation frames.
                snapshot.tick as f32 * 2.0,
            ),
            None => mesh.joint_matrices.clone(),
        };
        let placed = place_actor(pose.clone(), snapshot);
        // When hands.bdl supplies a hand, hide cl.bdl's own hand shapes so two hands do not
        // overlap (tww/src/d/actor/d_a_player_main.cpp:1392-1393,1469-1484). Those shapes are
        // direct-matrix, so only the static pass needs the filter.
        let hand_joints: Vec<u16> = if hands.is_some() {
            [
                mesh.find_node_id(b"cl_LhandA").unwrap_or(8),
                mesh.find_node_id(b"cl_RhandA").unwrap_or(12),
            ]
            .into_iter()
            .map(|j| j as u16)
            .collect()
        } else {
            Vec::new()
        };
        for group in skinned_groups(mesh, page_base, &pages, &placed, player_btp) {
            frame.push(group);
        }
        for group in static_actor_groups(
            mesh,
            snapshot,
            page_base,
            &pages,
            &pose,
            &hand_joints,
            player_btp,
        ) {
            frame.push(group);
        }
        if let Some(hair) = hair {
            let hair_pages = used_pages(hair);
            let hair_page_base = page_base + pages.len() as u32;
            for (slot, page) in hair_pages.iter().enumerate() {
                let Some(texture) = hair.textures.get(*page as usize) else {
                    continue;
                };
                frame.uploads.push(SceneUpload {
                    page: hair_page_base + slot as u32,
                    x: 0,
                    y: 0,
                    w: texture.width,
                    h: texture.height,
                    rgba: texture.rgba.clone(),
                });
            }
            let head = mesh
                .joint_names
                .iter()
                .position(|name| name == "head_jnt")
                .unwrap_or(15);
            for group in hair_groups(hair, snapshot, hair_page_base, &hair_pages, &pose, head) {
                frame.push(group);
            }
        }
        if let Some(hands) = hands {
            let hand_pages = used_pages(hands);
            let hand_page_base =
                page_base + pages.len() as u32 + hair.map_or(0, |h| used_pages(h).len()) as u32;
            for (slot, page) in hand_pages.iter().enumerate() {
                let Some(texture) = hands.textures.get(*page as usize) else {
                    continue;
                };
                frame.uploads.push(SceneUpload {
                    page: hand_page_base + slot as u32,
                    x: 0,
                    y: 0,
                    w: texture.width,
                    h: texture.height,
                    rgba: texture.rgba.clone(),
                });
            }
            // Retail overwrites the pose joint of the chosen hands shape with the body's
            // `cl_LhandA`/`cl_RhandA` world matrix (`d_a_player_main.cpp:1471-1483`;
            // `wwhd/wwhd_src/d/actor/d_a_player_main_01.cpp:3371-3406`). Bind-pose shape
            // selection stands in for the reference's per-animation hand pick.
            let l_src = mesh.find_node_id(b"cl_LhandA").unwrap_or(8) as usize;
            let r_src = mesh.find_node_id(b"cl_RhandA").unwrap_or(12) as usize;
            let l_hand = hands.find_node_id(b"cl_LhandD");
            let r_hand = hands.find_node_id(b"cl_RhandC");
            let mut selected = Vec::new();
            if let Some(joint) = l_hand {
                selected.push((joint as u16, l_src));
            }
            if let Some(joint) = r_hand {
                selected.push((joint as u16, r_src));
            }
            for group in hands_groups(
                hands,
                snapshot,
                hand_page_base,
                &hand_pages,
                &pose,
                &selected,
            ) {
                frame.push(group);
            }
        }
        // Held weapon/shield parts, each attached to one body hand joint the way retail
        // sets the part model's base matrix (tww/src/d/actor/d_a_player_main.cpp:1150-1159,
        // :1274, :1311-1315). Page slots follow hands in the same order batch_desc_with_actor
        // budgeted them.
        let mut held_page = page_base
            + pages.len() as u32
            + hair.map_or(0, |h| used_pages(h).len()) as u32
            + hands.map_or(0, |h| used_pages(h).len()) as u32;
        for part in held {
            let part_pages = used_pages(part.mesh);
            for (slot, page) in part_pages.iter().enumerate() {
                let Some(texture) = part.mesh.textures.get(*page as usize) else {
                    continue;
                };
                frame.uploads.push(SceneUpload {
                    page: held_page + slot as u32,
                    x: 0,
                    y: 0,
                    w: texture.width,
                    h: texture.height,
                    rgba: texture.rgba.clone(),
                });
            }
            if let Some(body) = pose.get(part.body_joint).copied() {
                let locals: Vec<Mat4> = part.anim.map_or_else(
                    || part.mesh.joint_matrices.clone(),
                    |(m, f)| m.joint_matrices(f),
                );
                let mut body = body * part.local;
                // Retail yaws the stowed mirror shield about its own origin and restores the
                // matrix's translation columns (`d_a_player_main.cpp:1325-1337`). Conjugating by
                // that translation is the same operation in glam's column-vector convention.
                if part.sway != 0.0 {
                    let origin = body.w_axis.truncate();
                    body = Mat4::from_translation(origin)
                        * Mat4::from_rotation_y(part.sway)
                        * Mat4::from_translation(-origin)
                        * body;
                }
                for group in attached_groups(
                    part.mesh,
                    snapshot,
                    held_page,
                    &part_pages,
                    body,
                    &locals,
                    part.color,
                    part.uv,
                ) {
                    frame.push(group);
                }
            }
            held_page += part_pages.len() as u32;
        }
    }
    // NPC pages sit after every player page, in the same order the batch counted them.
    let mut npc_page = room.map_or(0, |room| room.textures.len() as u32)
        + actor.map_or(0, |mesh| {
            let mut pages = used_pages(mesh);
            if player_btp.is_some() {
                for group in &mesh.groups {
                    if let Some(page) = btp_page(group, player_btp)
                        && !pages.contains(&page)
                    {
                        pages.push(page);
                    }
                }
            }
            pages.len() as u32
        })
        + hair.map_or(0, |mesh| used_pages(mesh).len() as u32)
        + hands.map_or(0, |mesh| used_pages(mesh).len() as u32)
        + held
            .iter()
            .map(|part| used_pages(part.mesh).len() as u32)
            .sum::<u32>();
    for npc in npcs {
        let npc_page_base = npc_page;
        let pages = npc_pages(npc);
        npc_page += pages.len() as u32;
        for (slot, page) in pages.iter().enumerate() {
            let Some(texture) = npc.mesh.textures.get(*page as usize) else {
                continue;
            };
            frame.uploads.push(SceneUpload {
                page: npc_page_base + slot as u32,
                x: 0,
                y: 0,
                w: texture.width,
                h: texture.height,
                rgba: texture.rgba.clone(),
            });
        }
        let pose = npc.anim.map_or_else(
            || npc.mesh.joint_matrices.clone(),
            |(morph, frame)| morph.joint_matrices(frame),
        );
        let to_world = Mat4::from_translation(npc.pos) * Mat4::from_rotation_y(npc.yaw);
        let mut placed: Vec<Mat4> = pose.iter().map(|joint| to_world * *joint).collect();
        if let Some((head, head_y, backbone, backbone_x)) = npc.joint_control {
            if let Some(matrix) = placed.get_mut(head as usize) {
                *matrix = *matrix * Mat4::from_rotation_y(head_y);
            }
            if let Some(matrix) = placed.get_mut(backbone as usize) {
                *matrix = *matrix * Mat4::from_rotation_x(backbone_x);
            }
        }
        for group in skinned_groups(npc.mesh, npc_page_base, &pages, &placed, npc.btp) {
            frame.push(group);
        }
        for group in npc_direct_groups(npc.mesh, npc_page_base, &pages, &placed, &pose, npc.btp) {
            frame.push(group);
        }
        if let Some((joint, mesh)) = npc.cloth {
            let cloth_base = npc_page;
            let cloth_pages = used_pages(mesh);
            npc_page += cloth_pages.len() as u32;
            for (slot, page) in cloth_pages.iter().enumerate() {
                let Some(texture) = mesh.textures.get(*page as usize) else {
                    continue;
                };
                frame.uploads.push(SceneUpload {
                    page: cloth_base + slot as u32,
                    x: 0,
                    y: 0,
                    w: texture.width,
                    h: texture.height,
                    rgba: texture.rgba.clone(),
                });
            }
            if let Some(body) = placed.get(joint as usize).copied() {
                let body = body * npc.cloth_local.unwrap_or(Mat4::IDENTITY);
                for group in attached_groups(
                    mesh,
                    snapshot,
                    cloth_base,
                    &cloth_pages,
                    body,
                    &mesh.joint_matrices,
                    None,
                    None,
                ) {
                    frame.push(group);
                }
            }
        }
    }
    if let Some(blur) = blur {
        if blur.points.len() >= 2 {
            frame.uploads.push(SceneUpload {
                page: npc_page,
                x: 0,
                y: 0,
                w: blur.width,
                h: blur.height,
                rgba: blur.rgba.to_vec(),
            });
            let mut positions = Vec::new();
            let mut uvs = Vec::new();
            for (index, point) in blur.points.iter().enumerate() {
                let direction = blur.points.get(index + 1).unwrap_or(point).clone()
                    - blur
                        .points
                        .get(index.wrapping_sub(1))
                        .unwrap_or(point)
                        .clone();
                let side = direction.cross(Vec3::Y);
                let side = if side.length_squared() < 1e-6 {
                    Vec3::X
                } else {
                    side.normalize()
                } * 3.0;
                positions.extend([
                    [point.x - side.x, point.y - side.y, point.z - side.z],
                    [point.x + side.x, point.y + side.y, point.z + side.z],
                ]);
                let v = index as f32 / (blur.points.len() - 1) as f32;
                uvs.extend([[0.0, v], [1.0, v]]);
            }
            let indices = (0..blur.points.len() - 1)
                .flat_map(|i| {
                    let base = (i * 2) as u32;
                    [base, base + 1, base + 2, base + 1, base + 3, base + 2]
                })
                .collect();
            frame.push(MeshGroup {
                positions,
                uvs,
                indices,
                colors: vec![[1.0, 1.0, 1.0]; blur.points.len() * 2],
                texture_page: npc_page,
                alpha_cutoff: 0.02,
                transparent: true,
                depth_test: false,
                ..MeshGroup::default()
            });
        }
    }
    if let Some(view) = vrbox
        && view
            .sky_color
            .iter()
            .chain(&view.kasumi_color)
            .chain(&view.kumo_color)
            .copied()
            .sum::<f32>()
            > 0.001
    {
        // `daVrbox_Draw`/`daVrbox2_Draw`: the dome models ride the camera eye, sunk by
        // `(eye.y - seaLevel) * 0.09` so the horizon band stays put as the eye climbs.
        let eye = cam.eye();
        let y_offset = (eye.y - view.sea_level) * 0.09;
        let origin = Vec3::new(eye.x, eye.y - y_offset, eye.z);
        let weather_len = if snapshot.billboards.is_empty() && snapshot.oriented_weather.is_empty()
        {
            0
        } else {
            weather_textures.len() as u32
        };
        let mut vrbox_base = npc_page + u32::from(blur.is_some()) + weather_len;
        let mut draw_mesh = |frame: &mut Frame3d,
                             mesh: &RoomMesh,
                             extra_y: f32,
                             tint: &dyn Fn(usize, &mut ShadingModel)| {
            let pages = used_pages(mesh);
            for (slot, page) in pages.iter().enumerate() {
                if let Some(texture) = mesh.textures.get(*page as usize) {
                    frame.uploads.push(SceneUpload {
                        page: vrbox_base + slot as u32,
                        x: 0,
                        y: 0,
                        w: texture.width,
                        h: texture.height,
                        rgba: texture.rgba.clone(),
                    });
                }
            }
            let shift = origin + Vec3::Y * extra_y;
            if std::env::var_os("CS_DEBUG_KNOB").is_some() {
                let alpha_span = mesh
                    .groups
                    .iter()
                    .flat_map(|group| group.alphas.iter().copied())
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), value| {
                        (lo.min(value), hi.max(value))
                    });
                eprintln!(
                    "vrbox stages={:?} alphas={alpha_span:?}",
                    mesh.materials
                        .iter()
                        .map(|slot| slot.model.as_ref().map(|model| model
                            .stages
                            .iter()
                            .map(|stage| (stage.alpha_arg, stage.alpha_op, stage.ras_sel))
                            .collect::<Vec<_>>()))
                        .collect::<Vec<_>>()
                );
            }
            let mut slots: Vec<Option<usize>> = vec![None; mesh.materials.len()];
            for group in &mesh.groups {
                if !group.joint_indices.is_empty() {
                    continue;
                }
                let material = group.material.and_then(|material| {
                    let material = usize::from(material);
                    if material >= slots.len() {
                        return None;
                    }
                    if slots[material].is_none() {
                        let slot = &mesh.materials[material];
                        let mut model = slot.model.clone()?;
                        for stage in &mut model.stages {
                            if let Some(page) = slot
                                .tex_nos
                                .get(usize::from(stage.tex_unit))
                                .copied()
                                .flatten()
                                && let Some(slot_index) = pages
                                    .iter()
                                    .position(|candidate| *candidate == u32::from(page))
                            {
                                stage.page = vrbox_base + slot_index as u32;
                            }
                        }
                        tint(material, &mut model);
                        slots[material] = Some(frame.materials.len());
                        frame.materials.push(model);
                    }
                    slots[material]
                });
                let positions = group
                    .positions
                    .iter()
                    .map(|position| {
                        let point = shift + Vec3::from(*position);
                        [point.x, point.y, point.z]
                    })
                    .collect();
                let normals = if group.lit {
                    group.normals.clone()
                } else {
                    Vec::new()
                };
                let (indices, _) = group_indices(group);
                frame.push(MeshGroup {
                    positions,
                    colors: group.colors.clone(),
                    alphas: group.alphas.clone(),
                    normals,
                    uvs: group.uvs.clone(),
                    indices,
                    texture_page: group.texture_page.map_or(0, |page| {
                        vrbox_base
                            + pages
                                .iter()
                                .position(|candidate| *candidate == page)
                                .map_or(0, |candidate| candidate as u32)
                    }),
                    alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
                    depth_test: true,
                    transparent: transparent(group),
                    background: true,
                    cull_mode: CullMode::None,
                    material_index: material.unwrap_or(usize::MAX),
                    ..MeshGroup::default()
                });
            }
            vrbox_base += pages.len() as u32;
        };
        if let Some(mesh) = view.uso_umi {
            draw_mesh(&mut frame, mesh, 0.0, &|_, model| {
                model.kcolors[0] = [
                    view.uso_color[0],
                    view.uso_color[1],
                    view.uso_color[2],
                    model.kcolors[0][3],
                ];
            });
        }
        if let Some(mesh) = view.kasumi_mae.filter(|_| view.kumo_alpha > 0.0) {
            draw_mesh(&mut frame, mesh, 0.0, &|_, model| {
                model.tev_regs[1] = [
                    view.kasumi_color[0],
                    view.kasumi_color[1],
                    view.kasumi_color[2],
                    model.tev_regs[1][3],
                ];
                model.kcolors[0] = [view.kumo_alpha, 0.0, 0.0, 0.0];
            });
        }
        draw_mesh(&mut frame, view.sky, 0.0, &|material, model| {
            let color = if material == 0 {
                view.kasumi_color
            } else {
                view.sky_color
            };
            model.kcolors[0] = [color[0], color[1], color[2], model.kcolors[0][3]];
        });
        if let Some(mesh) = view.back_cloud {
            draw_mesh(&mut frame, mesh, 100.0, &|_, model| {
                model.kcolors[0] = [
                    view.kumo_color[0],
                    view.kumo_color[1],
                    view.kumo_color[2],
                    model.kcolors[0][3],
                ];
            });
        }
    }
    if !snapshot.billboards.is_empty() || !snapshot.oriented_weather.is_empty() {
        let weather_base = npc_page + u32::from(blur.is_some());
        for (index, texture) in weather_textures.iter().enumerate() {
            if let Some((rgba, width, height)) = texture {
                frame.uploads.push(SceneUpload {
                    page: weather_base + index as u32,
                    x: 0,
                    y: 0,
                    w: *width,
                    h: *height,
                    rgba: rgba.clone(),
                });
            }
        }
        let eye = cam.eye();
        let page_uv = |page: crate::assets::WeatherPage| {
            let (width, height) = weather_textures
                .get(page.index())
                .and_then(|texture| texture.as_ref())
                .map(|(_, width, height)| (*width, *height))
                .unwrap_or((LAYER_SIZE as u32, LAYER_SIZE as u32));
            let u = width as f32 / LAYER_SIZE as f32;
            let v = height as f32 / LAYER_SIZE as f32;
            [[0.0, 0.0], [u, 0.0], [u, v], [0.0, v]]
        };
        for board in &snapshot.billboards {
            let forward = (eye - board.pos).normalize_or(Vec3::Z);
            let right = Vec3::Y.cross(forward);
            let right = if right.length_squared() < 1e-6 {
                Vec3::X
            } else {
                right.normalize()
            };
            let up = forward.cross(right);
            let (sin, cos) = board.roll.sin_cos();
            let axis_u = right * cos + up * sin;
            let axis_v = up * cos - right * sin;
            let a = board.pos - axis_u * board.half.x - axis_v * board.half.y;
            let b = board.pos + axis_u * board.half.x - axis_v * board.half.y;
            let c = board.pos + axis_u * board.half.x + axis_v * board.half.y;
            let d = board.pos - axis_u * board.half.x + axis_v * board.half.y;
            let mut group = MeshGroup {
                alpha: board.alpha,
                texture_page: weather_base + board.page.index() as u32,
                transparent: true,
                depth_test: board.depth_test,
                cull_mode: CullMode::None,
                ..MeshGroup::default()
            };
            if board.textured {
                group.push_quad_textured(
                    [a.x, a.y, a.z],
                    [b.x, b.y, b.z],
                    [c.x, c.y, c.z],
                    [d.x, d.y, d.z],
                    board.color,
                    page_uv(board.page),
                );
            } else {
                group.push_quad(
                    [a.x, a.y, a.z],
                    [b.x, b.y, b.z],
                    [c.x, c.y, c.z],
                    [d.x, d.y, d.z],
                    board.color,
                );
            }
            frame.push(group);
        }
        for quad in &snapshot.oriented_weather {
            // GC's Vrkumo pass 0 writes depth with colour updates off for
            // cloud texels whose alpha is at least 0.2 (`d_kankyo_rain.cpp:5619-5630`).
            if quad.background && quad.textured && quad.alpha >= 0.2 {
                let mut prepass = MeshGroup {
                    alpha: quad.alpha,
                    alpha_cutoff: 0.2,
                    texture_page: weather_base + quad.page.index() as u32,
                    depth_test: true,
                    depth_only: true,
                    background: true,
                    cull_mode: CullMode::None,
                    ..MeshGroup::default()
                };
                prepass.push_quad_textured(
                    quad.corners[0],
                    quad.corners[1],
                    quad.corners[2],
                    quad.corners[3],
                    quad.color,
                    page_uv(quad.page),
                );
                frame.push(prepass);
            }
            let mut group = MeshGroup {
                alpha: quad.alpha,
                texture_page: weather_base + quad.page.index() as u32,
                transparent: true,
                depth_test: quad.depth_test,
                background: quad.background,
                cull_mode: CullMode::None,
                ..MeshGroup::default()
            };
            if quad.textured {
                group.push_quad_textured(
                    quad.corners[0],
                    quad.corners[1],
                    quad.corners[2],
                    quad.corners[3],
                    quad.color,
                    page_uv(quad.page),
                );
            } else {
                group.push_quad(
                    quad.corners[0],
                    quad.corners[1],
                    quad.corners[2],
                    quad.corners[3],
                    quad.color,
                );
            }
            frame.push(group);
        }
    }
    frame
}

/// `mpKatsuraModel->setBaseTRMtx(mpCLModel->getAnmMtx(CL_JNT_HEAD_JNT_e))`
/// (`d_a_player_main.cpp:11598`): the hair model's vertices are in head-local space, not in
/// `katsura.bdl`'s own root, and the head's animated matrix places them.
fn hair_groups(
    hair: &RoomMesh,
    snapshot: &SceneSnapshot,
    page_base: u32,
    pages: &[u32],
    pose: &[Mat4],
    head: usize,
) -> Vec<MeshGroup> {
    let Some(head) = pose.get(head) else {
        return Vec::new();
    };
    let origin = Vec3::new(
        snapshot.player_pos.x,
        snapshot.player_pos.y,
        snapshot.player_pos.z,
    );
    let transform =
        Mat4::from_translation(origin) * Mat4::from_rotation_y(snapshot.player_yaw) * *head;
    hair.groups
        .iter()
        .filter(|group| group.joint_indices.is_empty())
        .map(|group| {
            let positions = group
                .positions
                .iter()
                .map(|position| {
                    let point = transform.transform_point3(Vec3::from(*position));
                    [point.x, point.y, point.z]
                })
                .collect();
            let normals = if group.lit {
                group
                    .normals
                    .iter()
                    .map(|normal| {
                        let normal = transform
                            .transform_vector3(Vec3::from(*normal))
                            .normalize_or_zero();
                        [normal.x, normal.y, normal.z]
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let (indices, cull_mode) = group_indices(group);
            MeshGroup {
                positions,
                colors: group.colors.clone(),
                alphas: group.alphas.clone(),
                normals,
                uvs: group.uvs.clone(),
                indices,
                texture_page: actor_page(group, pages, page_base),
                alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
                depth_test: group.z_compare,
                transparent: transparent(group),
                cull_mode,
                ..MeshGroup::default()
            }
        })
        .collect()
}

/// The selected `hands.bdl` shapes, each placed by the body joint matrix the reference copies
/// into it (`tww/src/d/actor/d_a_player_main.cpp:1471-1483`,
/// `wwhd/wwhd_src/d/actor/d_a_player_main_01.cpp:3371-3406`). Every hands
/// joint bind local is identity, so its baked vertices need only `to_world * pose[body_joint]`.
fn hands_groups(
    hands: &RoomMesh,
    snapshot: &SceneSnapshot,
    page_base: u32,
    pages: &[u32],
    pose: &[Mat4],
    selected: &[(u16, usize)],
) -> Vec<MeshGroup> {
    let origin = Vec3::new(
        snapshot.player_pos.x,
        snapshot.player_pos.y,
        snapshot.player_pos.z,
    );
    let to_world = Mat4::from_translation(origin) * Mat4::from_rotation_y(snapshot.player_yaw);
    hands
        .groups
        .iter()
        .filter_map(|group| {
            let joint = group.direct_joint?;
            let (_, src) = selected.iter().find(|(j, _)| *j == joint)?;
            let transform = to_world * *pose.get(*src)?;
            let positions = group
                .positions
                .iter()
                .map(|position| {
                    let point = transform.transform_point3(Vec3::from(*position));
                    [point.x, point.y, point.z]
                })
                .collect();
            let normals = if group.lit {
                group
                    .normals
                    .iter()
                    .map(|normal| {
                        let normal = transform
                            .transform_vector3(Vec3::from(*normal))
                            .normalize_or_zero();
                        [normal.x, normal.y, normal.z]
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let (indices, cull_mode) = group_indices(group);
            Some(MeshGroup {
                positions,
                colors: group.colors.clone(),
                alphas: group.alphas.clone(),
                normals,
                uvs: group.uvs.clone(),
                indices,
                texture_page: actor_page(group, pages, page_base),
                alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
                depth_test: group.z_compare,
                transparent: transparent(group),
                cull_mode,
                ..MeshGroup::default()
            })
        })
        .collect()
}

/// A parts model placed at one body joint, the port's `setBaseTRMtx(lHandA_jnt_mtx)` /
/// `(rHandA_jnt_mtx)` (`tww/src/d/actor/d_a_player_main.cpp:1150-1159,1274,1311-1315`;
/// `wwhd/wwhd_src/d/actor/d_a_player_main_04.cpp:3174-3181,3220-3224`). `body` is the joint's
/// animated matrix in player-model space. Skinned groups use the part's own EVP1 inverse bind
/// (which is not `inverse(JNT1 bind world)`, `j3d/bdl.rs:191-194`); direct groups cancel the
/// part's own bind matrix so the part rests in the body joint's pose.
fn tinted(group: &RoomGroup, tint: Option<(u16, [f32; 3])>) -> Vec<[f32; 3]> {
    let Some((slot, multiplier)) = tint.filter(|(slot, _)| group.material == Some(*slot)) else {
        return group.colors.clone();
    };
    group
        .colors
        .iter()
        .map(|c| {
            [
                c[0] * multiplier[0],
                c[1] * multiplier[1],
                c[2] * multiplier[2],
            ]
        })
        .collect()
}

fn btk_uvs(
    part: &RoomMesh,
    group: &RoomGroup,
    anim: Option<(u16, crate::j3d::btk::UvMatrix)>,
) -> Vec<[f32; 2]> {
    let Some((slot, matrix)) = anim.filter(|(slot, _)| group.material == Some(*slot)) else {
        return group.uvs.clone();
    };
    let placement = group
        .texture_page
        .and_then(|page| part.uv_placements.get(page as usize));
    group
        .uvs
        .iter()
        .map(|uv| {
            let (u, v) = match placement {
                Some(p) => (uv[0] / p[0] + p[2], uv[1] / p[1] + p[3]),
                None => (uv[0], uv[1]),
            };
            let mapped_u = matrix.a * u + matrix.b * v + matrix.tx;
            let mapped_v = matrix.c * u + matrix.d * v + matrix.ty;
            match placement {
                Some(p) => [(mapped_u - p[2]) * p[0], (mapped_v - p[3]) * p[1]],
                None => [mapped_u, mapped_v],
            }
        })
        .collect()
}

fn attached_groups(
    part: &RoomMesh,
    snapshot: &SceneSnapshot,
    page_base: u32,
    pages: &[u32],
    body: Mat4,
    locals: &[Mat4],
    tint: Option<(u16, [f32; 3])>,
    uv_anim: Option<(u16, crate::j3d::btk::UvMatrix)>,
) -> Vec<MeshGroup> {
    if locals.len() != part.joints.len() {
        return Vec::new();
    }
    let origin = Vec3::new(
        snapshot.player_pos.x,
        snapshot.player_pos.y,
        snapshot.player_pos.z,
    );
    let to_world = Mat4::from_translation(origin) * Mat4::from_rotation_y(snapshot.player_yaw);
    let base = to_world * body;
    let part_pose: Vec<Mat4> = locals.iter().map(|local| base * *local).collect();
    let inverse_bind: Vec<Mat4> = if part.inverse_bind.len() == part.joint_matrices.len() {
        part.inverse_bind.clone()
    } else {
        part.joint_matrices
            .iter()
            .map(|m| m.try_inverse().unwrap_or(Mat4::IDENTITY))
            .collect()
    };

    let mut out = Vec::new();
    for group in &part.groups {
        if !group.joint_indices.is_empty() {
            if group.joint_indices.len() != group.positions.len() {
                continue;
            }
            let (indices, cull_mode) = group_indices(group);
            let mesh = SkinnedMesh {
                positions: group.positions.clone(),
                normals: group.normals.clone(),
                colors: tinted(group, tint),
                uvs: btk_uvs(part, group, uv_anim),
                indices,
                joints: group.joint_indices.clone(),
                weights: group.joint_weights.clone(),
                inverse_bind: inverse_bind.clone(),
                joint_nodes: (0..part.joints.len()).collect(),
                texture_page: actor_page(group, pages, page_base),
                alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
                depth_test: group.z_compare,
                transparent: transparent(group),
                ..SkinnedMesh::default()
            };
            let mut baked = mesh.pose(&part_pose);
            baked.cull_mode = cull_mode;
            out.push(baked);
            continue;
        }
        let transform = match group.direct_joint {
            Some(joint) => {
                let (Some(bind), Some(posed)) = (
                    part.joint_matrices.get(joint as usize),
                    part_pose.get(joint as usize),
                ) else {
                    continue;
                };
                let Some(inverse) = bind.try_inverse() else {
                    continue;
                };
                *posed * inverse
            }
            None => base,
        };
        let positions = group
            .positions
            .iter()
            .map(|p| {
                let v = transform.transform_point3(Vec3::from(*p));
                [v.x, v.y, v.z]
            })
            .collect();
        let normals = if group.lit {
            group
                .normals
                .iter()
                .map(|n| {
                    let v = transform
                        .transform_vector3(Vec3::from(*n))
                        .normalize_or_zero();
                    [v.x, v.y, v.z]
                })
                .collect()
        } else {
            Vec::new()
        };
        let (indices, cull_mode) = group_indices(group);
        out.push(MeshGroup {
            positions,
            colors: tinted(group, tint),
            normals,
            uvs: btk_uvs(part, group, uv_anim),
            indices,
            texture_page: actor_page(group, pages, page_base),
            alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
            depth_test: group.z_compare,
            transparent: transparent(group),
            cull_mode,
            ..MeshGroup::default()
        });
    }
    out
}

fn skinned_groups(
    actor: &RoomMesh,
    page_base: u32,
    pages: &[u32],
    placed: &[Mat4],
    btp: Option<(&crate::j3d::btp::TexPattern, f32)>,
) -> Vec<MeshGroup> {
    if actor.joint_matrices.len() != actor.joints.len() {
        return Vec::new();
    }
    let inverse_bind: Vec<Mat4> = if actor.inverse_bind.len() == actor.joint_matrices.len() {
        actor.inverse_bind.clone()
    } else {
        actor
            .joint_matrices
            .iter()
            .map(|matrix| matrix.try_inverse().unwrap_or(Mat4::IDENTITY))
            .collect()
    };
    actor
        .groups
        .iter()
        .enumerate()
        .filter(|(_, group)| {
            !group.joint_indices.is_empty() && group.joint_indices.len() == group.positions.len()
        })
        .map(|(_, group)| {
            let (indices, cull_mode) = group_indices(group);
            let mut mesh = SkinnedMesh {
                positions: group.positions.clone(),
                normals: group.normals.clone(),
                uvs: group.uvs.clone(),
                colors: group.colors.clone(),
                indices,
                joints: group.joint_indices.clone(),
                weights: group.joint_weights.clone(),
                inverse_bind: inverse_bind.clone(),
                joint_nodes: (0..actor.joints.len()).collect(),
                texture_page: btp_page(group, btp)
                    .or(group.texture_page)
                    .and_then(|page| pages.iter().position(|candidate| *candidate == page))
                    .map_or(page_base, |slot| page_base + slot as u32),
                alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
                depth_test: group.z_compare,
                transparent: transparent(group),
                ..SkinnedMesh::default()
            };
            mesh.name = "cl".to_string();
            let mut baked = mesh.pose(placed);
            baked.cull_mode = cull_mode;
            baked
        })
        .collect()
}

/// Direct-matrix shapes of an NPC body: the same delta `static_actor_groups` applies to the
/// player, but from the NPC's own transform instead of the player's.
fn npc_direct_groups(
    actor: &RoomMesh,
    page_base: u32,
    pages: &[u32],
    placed: &[Mat4],
    pose: &[Mat4],
    btp: Option<(&crate::j3d::btp::TexPattern, f32)>,
) -> Vec<MeshGroup> {
    actor
        .groups
        .iter()
        .filter(|group| group.joint_indices.is_empty())
        .filter_map(|group| {
            let joint = group.direct_joint?;
            let bind = actor.joint_matrices.get(joint as usize)?;
            let animated = pose.get(joint as usize)?;
            let transform = *placed.get(joint as usize)? * bind.try_inverse()?;
            let positions = group
                .positions
                .iter()
                .map(|position| {
                    let point = transform.transform_point3(Vec3::from(*position));
                    [point.x, point.y, point.z]
                })
                .collect();
            let normals = if group.lit {
                group
                    .normals
                    .iter()
                    .map(|normal| {
                        let normal = transform
                            .transform_vector3(Vec3::from(*normal))
                            .normalize_or_zero();
                        [normal.x, normal.y, normal.z]
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let (indices, cull_mode) = group_indices(group);
            Some(MeshGroup {
                positions,
                colors: group.colors.clone(),
                alphas: group.alphas.clone(),
                normals,
                uvs: group.uvs.clone(),
                indices,
                texture_page: btp_page(group, btp)
                    .or(group.texture_page)
                    .and_then(|page| pages.iter().position(|candidate| *candidate == page))
                    .map_or(page_base, |slot| page_base + slot as u32),
                alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
                depth_test: group.z_compare,
                transparent: transparent(group),
                cull_mode,
                ..MeshGroup::default()
            })
        })
        .collect()
}

/// Direct-matrix shapes: the BDL draw has no skin weights, so its vertices are the joint's bind
/// world (`read_shapes` adds `worlds[joint]`). The joint's animated delta carries the whole shape.
fn static_actor_groups(
    actor: &RoomMesh,
    snapshot: &SceneSnapshot,
    page_base: u32,
    pages: &[u32],
    pose: &[Mat4],
    hidden: &[u16],
    btp: Option<(&crate::j3d::btp::TexPattern, f32)>,
) -> Vec<MeshGroup> {
    let origin = Vec3::new(
        snapshot.player_pos.x,
        snapshot.player_pos.y,
        snapshot.player_pos.z,
    );
    let to_world = Mat4::from_translation(origin) * Mat4::from_rotation_y(snapshot.player_yaw);
    actor
        .groups
        .iter()
        .filter(|group| group.joint_indices.is_empty())
        .filter(|group| {
            !group
                .direct_joint
                .is_some_and(|joint| hidden.contains(&joint))
        })
        .filter_map(|group| {
            let transform = match group.direct_joint {
                Some(joint) => {
                    let bind = actor.joint_matrices.get(joint as usize)?;
                    let animated = pose.get(joint as usize)?;
                    to_world * *animated * bind.try_inverse()?
                }
                None => to_world,
            };
            let positions = group
                .positions
                .iter()
                .map(|position| {
                    let point = transform.transform_point3(Vec3::from(*position));
                    [point.x, point.y, point.z]
                })
                .collect();
            let normals = if group.lit {
                group
                    .normals
                    .iter()
                    .map(|normal| {
                        let normal = transform
                            .transform_vector3(Vec3::from(*normal))
                            .normalize_or_zero();
                        [normal.x, normal.y, normal.z]
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let (indices, cull_mode) = group_indices(group);
            Some(MeshGroup {
                positions,
                colors: group.colors.clone(),
                alphas: group.alphas.clone(),
                normals,
                uvs: group.uvs.clone(),
                indices,
                texture_page: btp_page(group, btp)
                    .or(group.texture_page)
                    .and_then(|page| pages.iter().position(|candidate| *candidate == page))
                    .map_or(page_base, |slot| page_base + slot as u32),
                alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
                depth_test: group.z_compare,
                transparent: transparent(group),
                cull_mode,
                ..MeshGroup::default()
            })
        })
        .collect()
}

/// Places a posed actor at the player, in world space.
///
/// `pose` holds one animated **world** matrix per joint: the bind chain from
/// `RoomMesh::joint_matrices` with the animated locals applied on the right of
/// each one. `SkinnedMesh::pose` then multiplies each by that joint's
/// `inverse_bind`, so the bind chain cancels and what survives is the animated
/// delta — which is the identity at rest, and therefore the bind pose on screen.
///
/// Passing local rotations here instead would leave `bindWorld * inverse(bindWorld)`
/// unreduced on the right of every joint and displace the actor by the negated
/// bind translations.
fn place_actor(pose: Vec<Mat4>, snapshot: &SceneSnapshot) -> Vec<Mat4> {
    let origin = Vec3::new(
        snapshot.player_pos.x,
        snapshot.player_pos.y,
        snapshot.player_pos.z,
    );
    let to_world = Mat4::from_translation(origin) * Mat4::from_rotation_y(snapshot.player_yaw);
    pose.into_iter().map(|joint| to_world * joint).collect()
}

pub fn skinned_influences() -> usize {
    SKIN_INFLUENCES
}

/// One camera-facing quad per live emitter.
///
/// `repame-view3d` exposes no billboard or sprite primitive, so the quad is
/// built here from the emitter's half-extents and the camera eye: the right
/// vector is the world up crossed with the view ray, the up vector closes the
/// frame, and the roll turns the pair in the quad's own plane. Each group is
/// its own alpha blend so one emitter's fade never dims another's, which is
/// also what makes the batch sort them back to front.
fn particle_groups(snapshot: &SceneSnapshot, eye: Vec3) -> Vec<MeshGroup> {
    let mut groups = Vec::with_capacity(snapshot.particles.len());
    for particle in &snapshot.particles {
        let ray = eye - particle.pos;
        let forward = ray.normalize_or(Vec3::Z);
        let mut right = Vec3::Y.cross(forward);
        if right.length_squared() < 1e-8 {
            right = Vec3::X.cross(forward);
        }
        let right = right.normalize();
        let up = forward.cross(right);
        let (sin, cos) = particle.roll.sin_cos();
        let across = right * cos - up * sin;
        let above = right * sin + up * cos;
        let (rx, ry) = (across * particle.half.x, above * particle.half.y);
        let mut group = MeshGroup {
            transparent: true,
            alpha: particle.alpha.clamp(0.0, 1.0),
            depth_test: true,
            ..MeshGroup::default()
        };
        group.push_quad(
            (particle.pos - rx - ry).into(),
            (particle.pos + rx - ry).into(),
            (particle.pos + rx + ry).into(),
            (particle.pos - rx + ry).into(),
            particle.color,
        );
        groups.push(group);
    }
    groups
}

const ENEMY: Rgb = [0.55, 0.26, 0.16];
const TALKER: Rgb = [0.32, 0.42, 0.82];
const SHIP: Rgb = [0.58, 0.44, 0.24];
const BOMB: Rgb = [0.18, 0.18, 0.22];
const ARROW: Rgb = [0.86, 0.82, 0.66];
const BOOM: Rgb = [0.72, 0.30, 0.52];
const BALLOON: Rgb = [0.86, 0.44, 0.52];
const WARSHIP: Rgb = [0.30, 0.26, 0.32];
const EMBER: Rgb = [0.94, 0.52, 0.18];
const SEAGULL: Rgb = [0.94, 0.94, 0.90];
const SCENERY: Rgb = [0.44, 0.62, 0.34];
const SPEAR: Rgb = [0.70, 0.66, 0.52];

pub fn item_hex(kind: crate::sim::item::Kind) -> &'static str {
    match kind {
        crate::sim::item::Kind::Bomb => "#2E3138",
        crate::sim::item::Kind::Arrow => "#C9C4B4",
        crate::sim::item::Kind::Boomerang => "#B84C85",
        crate::sim::item::Kind::Hookshot => "#7C8C9C",
    }
}
const HEART: Rgb = [0.86, 0.20, 0.22];
const RUPEE: Rgb = [0.24, 0.72, 0.32];
const RELIC: Rgb = [0.90, 0.52, 0.86];
const PIECE_SIZES: [f32; 2] = [14.0, 20.0];

fn pickup_look(item: u8) -> (Rgb, f32) {
    match item {
        0 => (HEART, 10.0),
        0x01..=0x06 | 0x0F => (RUPEE, 10.0),
        0x07 => (RELIC, PIECE_SIZES[0]),
        0x08 => (RELIC, PIECE_SIZES[1]),
        0x0B..=0x0E => (BOMB, 12.0),
        0x10..=0x12 => (ARROW, 10.0),
        0x2D => (BOOM, 14.0),
        _ => (RELIC, 10.0),
    }
}

fn actor_look(actor: &ActorView) -> Rgb {
    match actor.kind {
        ActorKind::Enemy => ENEMY,
        ActorKind::Talker => TALKER,
        ActorKind::Ship => SHIP,
        ActorKind::Bomb => BOMB,
        ActorKind::Arrow => ARROW,
        ActorKind::Boomerang => BOOM,
        ActorKind::Spear => SPEAR,
        ActorKind::Balloon => BALLOON,
        ActorKind::Warship => WARSHIP,
        ActorKind::Cannon => BOMB,
        ActorKind::Fire => EMBER,
        ActorKind::Gull => SEAGULL,
        ActorKind::Pickup => pickup_look(actor.item).0,
        ActorKind::Scenery => SCENERY,
        ActorKind::Wood => [0.42, 0.27, 0.13],
    }
}

fn actors_group(snapshot: &SceneSnapshot, eye: Vec3) -> MeshGroup {
    let mut group = MeshGroup::default();
    for actor in &snapshot.actors {
        // Modelled actors are drawn from their own BDL/BMD instead of a box. `modeled` is set
        // only when a publisher found both a loaded model and a matching BCK morph, so an actor
        // whose model failed to load keeps its box and never disappears entirely.
        if actor.modeled {
            continue;
        }
        group.push_box(
            actor.pos.x,
            actor.pos.y,
            actor.pos.z,
            actor.half * 2.0,
            actor.height,
            actor.half * 2.0,
            actor_look(actor),
            eye,
        );
    }
    group.depth_test = true;
    group
}

fn room_group(
    room: &RoomMesh,
    group: &RoomGroup,
    index: usize,
    env_tint: [f32; 3],
    material: Option<usize>,
    tick: u64,
) -> MeshGroup {
    if std::env::var_os("CS_GROUP_ID").is_some() {
        // Debug view: one flat colour per room group, so a frame's dominant
        // colour names the group that covers it.
        let color = [
            ((index % 5) as f32) / 4.0,
            (((index / 5) % 5) as f32) / 4.0,
            (((index / 25) % 5) as f32) / 4.0,
        ];
        let mut out = MeshGroup::default();
        let positions = &group.positions;
        for triangle in group.indices.chunks(3) {
            let point = |vertex: u32| {
                positions
                    .get(vertex as usize)
                    .copied()
                    .unwrap_or([0.0, 0.0, 0.0])
            };
            if let [a, b, c] = triangle {
                out.push_tri(point(*a), point(*b), point(*c), color);
            }
        }
        out.depth_test = group.z_compare;
        return out;
    }
    if std::env::var_os("CS_NO_WATER").is_some()
        && group
            .texture_page
            .and_then(|page| room.texture_names.get(page as usize))
            .is_some_and(|name| {
                name.contains("umi") || name.contains("mizu") || name.contains("nami")
            })
    {
        return MeshGroup::default();
    }
    let (indices, cull_mode) = group_indices(group);
    // An untextured group's TEV output is the raster colour combined with the
    // material registers; the room path does not decode those registers, so the
    // background light register stands in for them. Without it the sea plane
    // draws white (`group 15` in sea room 44 is a 100000-unit untextured quad).
    let colors = if group.texture_page.is_none() {
        group
            .colors
            .iter()
            .map(|color| {
                [
                    color[0] * env_tint[0],
                    color[1] * env_tint[1],
                    color[2] * env_tint[2],
                ]
            })
            .collect()
    } else {
        group.colors.clone()
    };
    MeshGroup {
        positions: group.positions.clone(),
        colors,
        alphas: group.alphas.clone(),
        normals: if group.lit {
            group.normals.clone()
        } else {
            Vec::new()
        },
        uvs: animated_uvs(room, group, tick),
        indices,
        texture_page: group.texture_page.unwrap_or(0),
        material_index: material.unwrap_or(usize::MAX),
        alpha_cutoff: alpha_cutoff(group.alpha_test.as_ref()),
        depth_test: group.z_compare,
        transparent: transparent(group),
        cull_mode,
        ..MeshGroup::default()
    }
}

fn sea_far_group(
    sea: &SeaView,
    eye: Vec3,
    page: Option<u32>,
    material: Option<usize>,
) -> MeshGroup {
    // tww d_a_sea.cpp:927-1190 and wwhd d_a_sea.cpp:1514-1810: four flat
    // skirt bands carry the surface from the wave grid to the horizon.
    use crate::sim::sea::{BASE_HEIGHT, GRID_CELLS, GRID_SIZE};
    let mut group = MeshGroup {
        alpha: 1.0,
        depth_test: true,
        texture_page: page.unwrap_or(0),
        material_index: material.unwrap_or(usize::MAX),
        ..MeshGroup::default()
    };
    let half_grid = GRID_CELLS as f32 * GRID_SIZE * 0.5;
    let far = 450_000.0;
    let step = 225_000.0;
    let normal = [0.0, 1.0, 0.0];
    let uv = |x: f32, z: f32| {
        let wrap = |value: f32| (value / 2000.0).rem_euclid(1.0);
        [wrap(x), wrap(z)]
    };
    let mut strip = |x0: f32, z0: f32, x1: f32, z1: f32| {
        let corners = [
            [x0, BASE_HEIGHT, z1],
            [x1, BASE_HEIGHT, z1],
            [x1, BASE_HEIGHT, z0],
            [x0, BASE_HEIGHT, z0],
        ];
        let tex = [uv(x0, z1), uv(x1, z1), uv(x1, z0), uv(x0, z0)];
        if page.is_some() {
            group.push_quad_lit_textured(
                corners[0], corners[1], corners[2], corners[3], sea.color, normal, tex,
            );
        } else {
            group.push_quad_lit(
                corners[0], corners[1], corners[2], corners[3], sea.color, normal,
            );
        }
    };
    for sign in [-1.0, 1.0] {
        for band in 0..2 {
            let near = half_grid + band as f32 * step;
            let far_edge = (near + step).min(far);
            if near >= far_edge {
                continue;
            }
            let (z0, z1) = if sign < 0.0 {
                (-far_edge, -near)
            } else {
                (near, far_edge)
            };
            strip(
                sea.origin.x - far,
                z0 + sea.origin.y,
                sea.origin.x + far,
                z1 + sea.origin.y,
            );
            let (x0, x1) = if sign < 0.0 {
                (-far_edge, -near)
            } else {
                (near, far_edge)
            };
            strip(
                x0 + sea.origin.x,
                sea.origin.y - far,
                x1 + sea.origin.x,
                sea.origin.y + far,
            );
        }
    }
    let _ = eye;
    group
}

fn sea_group(sea: &SeaView, eye: Vec3, page: Option<u32>, material: Option<usize>) -> MeshGroup {
    use crate::sim::sea::GRID_SIZE;
    let reach = 450_000.0f32 * 450_000.0;
    let mut group = MeshGroup {
        material_index: material.unwrap_or(usize::MAX),
        ..MeshGroup::default()
    };
    for z in 0..sea.side.saturating_sub(1) {
        for x in 0..sea.side.saturating_sub(1) {
            let x0 = sea.origin.x + x as f32 * GRID_SIZE;
            let z0 = sea.origin.y + z as f32 * GRID_SIZE;
            let x1 = x0 + GRID_SIZE;
            let z1 = z0 + GRID_SIZE;
            let dx = (x0 + x1) * 0.5 - eye.x;
            let dz = (z0 + z1) * 0.5 - eye.z;
            if dx * dx + dz * dz > reach {
                continue;
            }
            let corners = [
                [x0, sea.heights[(z + 1) * sea.side + x], z1],
                [x1, sea.heights[(z + 1) * sea.side + x + 1], z1],
                [x1, sea.heights[z * sea.side + x + 1], z0],
                [x0, sea.heights[z * sea.side + x], z0],
            ];
            let first = [
                corners[1][0] - corners[0][0],
                corners[1][1] - corners[0][1],
                corners[1][2] - corners[0][2],
            ];
            let second = [
                corners[3][0] - corners[0][0],
                corners[3][1] - corners[0][1],
                corners[3][2] - corners[0][2],
            ];
            let normal = [
                first[1] * second[2] - first[2] * second[1],
                first[2] * second[0] - first[0] * second[2],
                first[0] * second[1] - first[1] * second[0],
            ];
            let length =
                (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
            let normal = [normal[0] / length, normal[1] / length, normal[2] / length];
            // One texture repeat per grid cell, scrolled by the frame's wave phase so the
            // surface reads as moving water rather than a flat sheet (`d_a_sea.cpp:113-130`).
            // Retail tex0 uses world XZ scaled by 1/2000 (`d_a_sea.cpp:866`);
            // the warp and both scrolls are applied by the fragment stage.
            let u0 = x0 / 2000.0;
            let v0 = z0 / 2000.0;
            let uv = [
                [u0, v0],
                [u0 + GRID_SIZE / 2000.0, v0],
                [u0 + GRID_SIZE / 2000.0, v0 + GRID_SIZE / 2000.0],
                [u0, v0 + GRID_SIZE / 2000.0],
            ];
            if page.is_some() {
                group.push_quad_lit_textured(
                    corners[0], corners[1], corners[2], corners[3], sea.color, normal, uv,
                );
            } else {
                group.push_quad_lit(
                    corners[0], corners[1], corners[2], corners[3], sea.color, normal,
                );
            }
        }
    }
    group.texture_page = page.unwrap_or(0);
    group.depth_test = true;
    group
}

fn animated_uvs(room: &RoomMesh, group: &RoomGroup, tick: u64) -> Vec<[f32; 2]> {
    let (Some(binding), Some(page)) = (group.anim, group.texture_page) else {
        return group.uvs.clone();
    };
    let (Some(animation), Some(&placement)) = (
        room.animations.get(binding.set as usize),
        room.uv_placements.get(page as usize),
    ) else {
        return group.uvs.clone();
    };
    let matrix = match animation.uv_transform(binding.track, animation.frame_at(tick)) {
        Some(matrix) => matrix,
        None => return group.uvs.clone(),
    };
    group
        .uvs
        .iter()
        .map(|uv| {
            let u = (uv[0] / placement[0]) + placement[2];
            let v = (uv[1] / placement[1]) + placement[3];
            let mapped_u = matrix.a * u + matrix.b * v + matrix.tx;
            let mapped_v = matrix.c * u + matrix.d * v + matrix.ty;
            [
                (mapped_u - placement[2]) * placement[0],
                (mapped_v - placement[3]) * placement[1],
            ]
        })
        .collect()
}

/// Static tufts for the registered scenery instances. Retail draws compiled
/// display lists per kind (`d_grass.cpp:266-310`); the port has no compiled
/// geometry for them, so each instance is a small crossed-quad tuft with
/// vertex-colour shading in the same silhouette family.
fn scenery_group(snapshot: &SceneSnapshot) -> MeshGroup {
    let mut group = MeshGroup {
        depth_test: true,
        ..MeshGroup::default()
    };
    let blade = |group: &mut MeshGroup, pos: Vec3, yaw: f32, tip: [f32; 3]| {
        let (sin, cos) = yaw.sin_cos();
        let dir = Vec3::new(cos, 0.0, sin);
        let b0 = pos - dir * 6.0;
        let b1 = pos + dir * 6.0;
        let t = pos + Vec3::Y * 122.0 + dir * 16.0;
        let base = [tip[0] * 0.35, tip[1] * 0.35, tip[2] * 0.35];
        let mid_c = [tip[0] * 0.7, tip[1] * 0.7, tip[2] * 0.7];
        let a = [b0.x, b0.y, b0.z];
        let b = [b1.x, b1.y, b1.z];
        let m = [pos.x + dir.x * 8.0, pos.y + 64.0, pos.z + dir.z * 8.0];
        let tp = [t.x, t.y, t.z];
        group.push_tri(a, b, m, base);
        group.push_tri(a, m, tp, mid_c);
        group.push_tri(b, tp, m, mid_c);
    };
    for instance in &snapshot.scenery {
        let pos = instance.pos;
        let seed = (pos.x * 0.013 + pos.z * 0.029).fract() * std::f32::consts::TAU;
        match instance.kind {
            1 => {
                let top = pos + Vec3::Y * 520.0;
                let trunk_c: Rgb = [0.16, 0.10, 0.05];
                for k in 0..4 {
                    let a0 = seed + k as f32 * std::f32::consts::FRAC_PI_2;
                    let (s0, c0) = a0.sin_cos();
                    let a1 = a0 + std::f32::consts::FRAC_PI_2;
                    let (s1, c1) = a1.sin_cos();
                    let b0 = pos + Vec3::new(c0 * 30.0, 0.0, s0 * 30.0);
                    let b1 = pos + Vec3::new(c1 * 30.0, 0.0, s1 * 30.0);
                    let t0 = top + Vec3::new(c0 * 16.0, 0.0, s0 * 16.0);
                    let t1 = top + Vec3::new(c1 * 16.0, 0.0, s1 * 16.0);
                    group.push_quad(
                        [b0.x, b0.y, b0.z],
                        [b1.x, b1.y, b1.z],
                        [t1.x, t1.y, t1.z],
                        [t0.x, t0.y, t0.z],
                        trunk_c,
                    );
                }
                let leaf: Rgb = [0.05, 0.14, 0.03];
                for k in 0..3 {
                    let yaw = seed + k as f32 * std::f32::consts::PI / 3.0;
                    let (sin, cos) = yaw.sin_cos();
                    let dir = Vec3::new(cos, 0.0, sin);
                    let c = top + Vec3::Y * 130.0;
                    let a = c - dir * 230.0 - Vec3::Y * 30.0;
                    let b = c + dir * 230.0 - Vec3::Y * 30.0;
                    let t = c + Vec3::Y * 120.0;
                    group.push_tri([a.x, a.y, a.z], [b.x, b.y, b.z], [t.x, t.y, t.z], leaf);
                    group.push_tri([b.x, b.y, b.z], [a.x, a.y, a.z], [t.x, t.y, t.z], leaf);
                }
            }
            2 | 3 => {
                let head_c: Rgb = if instance.kind == 2 {
                    [0.55, 0.55, 0.50]
                } else {
                    [0.72, 0.30, 0.38]
                };
                blade(&mut group, pos, seed, [0.10, 0.22, 0.05]);
                for k in 0..2 {
                    let yaw = seed + k as f32 * std::f32::consts::FRAC_PI_2;
                    let (sin, cos) = yaw.sin_cos();
                    let dir = Vec3::new(cos, 0.0, sin);
                    let c = pos + Vec3::Y * 62.0;
                    let a = c - dir * 9.0;
                    let b = c + dir * 9.0;
                    let t = c + Vec3::Y * 12.0;
                    group.push_tri([a.x, a.y, a.z], [b.x, b.y, b.z], [t.x, t.y, t.z], head_c);
                    group.push_tri([b.x, b.y, b.z], [a.x, a.y, a.z], [t.x, t.y, t.z], head_c);
                }
            }
            _ => {
                for k in 0..7 {
                    blade(
                        &mut group,
                        pos,
                        seed + k as f32 * std::f32::consts::TAU / 7.0,
                        [0.16, 0.34, 0.06],
                    );
                }
            }
        }
    }
    group
}

fn ground_group(snapshot: &SceneSnapshot) -> MeshGroup {
    let mut group = MeshGroup::default();
    let (x0, z0) = (snapshot.bounds_min.x, snapshot.bounds_min.y);
    let (x1, z1) = (snapshot.bounds_max.x, snapshot.bounds_max.y);
    let y = snapshot.ground_y;
    group.push_quad([x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0], GROUND);
    group.depth_test = true;
    group
}

fn walls_group(snapshot: &SceneSnapshot, eye: Vec3) -> MeshGroup {
    let mut group = MeshGroup::default();
    let (x0, z0) = (snapshot.bounds_min.x, snapshot.bounds_min.y);
    let (x1, z1) = (snapshot.bounds_max.x, snapshot.bounds_max.y);
    let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
    let (width, depth) = (x1 - x0, z1 - z0);
    let y = snapshot.ground_y;
    group.push_box(
        cx,
        y,
        z0,
        width + WALL_THICKNESS,
        WALL_HEIGHT,
        WALL_THICKNESS,
        WALL,
        eye,
    );
    group.push_box(
        cx,
        y,
        z1,
        width + WALL_THICKNESS,
        WALL_HEIGHT,
        WALL_THICKNESS,
        WALL,
        eye,
    );
    group.push_box(
        x0,
        y,
        cz,
        WALL_THICKNESS,
        WALL_HEIGHT,
        depth + WALL_THICKNESS,
        WALL,
        eye,
    );
    group.push_box(
        x1,
        y,
        cz,
        WALL_THICKNESS,
        WALL_HEIGHT,
        depth + WALL_THICKNESS,
        WALL,
        eye,
    );
    group.depth_test = true;
    group
}

/// The title scene's ship, subtitle and kirari models. The GameCube creates all three from
/// `Tlogo.arc` (`tww/src/d/actor/d_a_title.cpp:124-140`; the ids are
/// `dRes_ID_TLOGO_BDL_TITLE_SHIP_e=0xD`, `_SUBTITLE_START_ANIM_e=0xC`,
/// `_SUBTITLE_KIRARI_e=0xB` in `Tlogo.h`).
pub struct TitleModels {
    pub ship: RoomMesh,
    pub subtitle: RoomMesh,
    pub kirari: RoomMesh,
}

impl TitleModels {
    pub fn load() -> Option<Self> {
        Some(Self {
            ship: crate::assets::load_actor_model_entry("Tlogo", "title_ship.bdl")?,
            subtitle: crate::assets::load_actor_model_entry("Tlogo", "subtitle_start_anim.bdl")?,
            kirari: crate::assets::load_actor_model_entry("Tlogo", "subtitle_kirari.bdl")?,
        })
    }
}

/// Build the title frame from the same `NpcDraw` groups the in-game scene uses, placing each
/// model at the transform the ported `Title::set_mtx` publishes
/// (`tww/src/d/actor/d_a_title.cpp:565-574`, HD `hd_scene_title.cpp:141-173`).
pub fn build_title_frame(
    snapshot: &SceneSnapshot,
    cam: OrbitCamera,
    title: &crate::sim::title::Title,
    models: &TitleModels,
) -> Frame3d {
    let npcs = [
        NpcDraw {
            mesh: &models.ship,
            anim: None,
            pos: title.ship_base,
            yaw: f32::from(title.ship_rotate_y) * core::f32::consts::TAU / 65536.0f32,
            joint_control: None,
            cloth: None,
            cloth_local: None,
            btp: None,
        },
        NpcDraw {
            mesh: &models.subtitle,
            anim: None,
            pos: title.subtitle_base,
            yaw: f32::from(title.subtitle_rotate_y) * core::f32::consts::TAU / 65536.0f32,
            joint_control: None,
            cloth: None,
            cloth_local: None,
            btp: None,
        },
        NpcDraw {
            mesh: &models.kirari,
            anim: None,
            pos: title.kirari_base,
            yaw: 0.0,
            joint_control: None,
            cloth: None,
            cloth_local: None,
            btp: None,
        },
    ];
    build_frame_with_actor(
        snapshot,
        cam,
        None,
        None,
        None,
        None,
        None,
        None,
        &[],
        &npcs,
        None,
        &[],
        None,
        None,
        None,
    )
}
