use glam::Mat4;

const HEADER_LEN: usize = 0x20;
const BLOCK_LEN: usize = 8;
const MAGIC: [u8; 8] = *b"J3D2bdl4";
/// The older `.bmd` sibling: the same block layout without the DL extensions, used by NPC bodies
/// such as Chuchu (`J3DModelLoader.h`, `d_a_cc.cpp:2376`). The parser reads only blocks both carry.
const BMD_MAGIC: [u8; 8] = *b"J3D2bmd3";
const FORM_STRIDE: usize = 0x10;
const DESCRIPTOR_STRIDE: usize = 8;
const JOINT_INIT_STRIDE: usize = 0x40;
const SHAPE_INIT_STRIDE: usize = 0x28;
const SHAPE_GROUP_STRIDE: usize = 8;
const POSITION_STRIDE: usize = 12;
const COLOR_STRIDE: usize = 4;
const NORMAL_STRIDE_S16: usize = 6;
const NORMAL_STRIDE_F32: usize = 12;
const ATTRIBUTE_TERM: u32 = 0xFF;
const ATTRIBUTE_MATRIX: u32 = 0;
const ATTRIBUTE_POSITION: u32 = 9;
const ATTRIBUTE_NORMAL: u32 = 10;
const ATTRIBUTE_COLOR0: u32 = 11;
const ATTRIBUTE_TEX0: u32 = 13;
const DESCRIPTOR_WIDTHS: [usize; 4] = [0, 1, 1, 2];
const TYPE_S16: u32 = 3;
const TYPE_F32: u32 = 4;
const TYPE_RGBA8: u32 = 5;
const COMPONENT_ONE: u32 = 1;
const POSITION_FORM: (u32, u32) = (COMPONENT_ONE, TYPE_F32);
const COLOR_FORM: (u32, u32) = (COMPONENT_ONE, TYPE_RGBA8);
const TEXCOORD_FORM: (u32, u32) = (COMPONENT_ONE, TYPE_S16);
const NORMAL_FORM_S16: (u32, u32) = (0, TYPE_S16);
const NORMAL_FORM_F32: (u32, u32) = (0, TYPE_F32);
const TEXCOORD_STRIDE: usize = 4;
const TEXTURE_STRIDE: usize = 0x20;
const TEXTURE_IMAGE_OFFSET: usize = 0x1C;
const TLUT_FORMAT_OFFSET: usize = 0x09;
const TLUT_COUNT_OFFSET: usize = 0x0A;
const TLUT_PALETTE_OFFSET: usize = 0x0C;
const TLUT_IA8: u8 = 0;
const TLUT_RGB565: u8 = 1;
/// One GX vertex-colour channel (authored sRGB, `0..=1`) as the linear value
/// the renderer shades with; its target is sRGB-encoded, so feeding the raw
/// channel would encode it twice.
fn srgb_linear(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

const MATERIAL_INIT_STRIDE: usize = 0x14C;
const MATERIAL_TEX_NO: usize = 0x084;
/// `J3DTevBlock::mTexNo[8]`'s slot count (`J3DMatBlock.h:304`).
pub const TEX_UNITS: usize = 8;
/// `J3DTexGenBlock::mTexCoord[8]` - one texture coordinate per texgen (`J3DMatBlock.h`), each
/// holding the `GX_TEXMTX*` it reads (`J3DMaterialFactory::newTexCoord`, `:482-488`).
pub const TEX_COORDS: usize = 8;
/// `J3DTexGenBlock::mTexMtx[8]` - the texture matrices a `btk` animates
/// (`J3DMaterialFactory::newTexMtx`, `:490-497`).
pub const TEX_MTX_SLOTS: usize = 8;
/// `J3DTevBlock::mTevColor[4]` and `mTevKColor[4]` (`J3DMatBlock.h:308-309`).
const TEV_COLOR_MAX: usize = 4;
const TEV_K_COLOR_MAX: usize = 4;
const MATERIAL_COLOR_CHAN_NUM: usize = 0x002;
const MATERIAL_COLOR_CHAN_IDX: usize = 0x00C;
const COLOR_CHAN_STRIDE: usize = 8;
const COLOR_CHAN_MAX: usize = 4;
/// `J3DMaterialInitData::mAlphaCompIdx` (`J3DMaterialFactory.h:76`).
const MATERIAL_ALPHA_COMP_IDX: usize = 0x146;
/// `J3DAlphaCompInfo` (`J3DStruct.h:261-270`).
const ALPHA_COMP_STRIDE: usize = 8;
/// `J3DMaterialBlock::mpZModeInfo` (`J3DModelLoader.h:64`).
const MATERIAL_Z_MODE_TABLE: usize = 0x74;
/// `J3DMaterialBlock::mpBlendInfo` (`J3DModelLoader.h:66`).
const MATERIAL_BLEND_TABLE: usize = 0x70;
/// `J3DMaterialInitData::mZModeIdx` (`J3DMaterialFactory.h:55`).
const MATERIAL_Z_MODE_IDX: usize = 0x06;
/// `J3DMaterialInitData::mBlendIdx` (`J3DMaterialFactory.h:77`).
const MATERIAL_BLEND_IDX: usize = 0x148;
/// `J3DZModeInfo` (`J3DStruct.h:254-259`).
const Z_MODE_STRIDE: usize = 4;
/// `J3DBlendInfo` (`J3DStruct.h:230-235`).
const BLEND_STRIDE: usize = 4;
/// `GX_BM_NONE` (`GXEnum.h:147`).
pub const GX_BM_NONE: u8 = 0;
/// `GX_BM_BLEND` (`GXEnum.h:148`).
pub const GX_BM_BLEND: u8 = 1;
/// `J3DMaterialInitData::mTexNoIdx[i]`'s "no texture" value (`J3DMaterialFactory.cpp:509-515`).
pub const MATERIAL_UNTEXTURED: u16 = 0xFFFF;
const MATERIAL_TEX_GEN_NUM: usize = 0x003;
const MATERIAL_TEV_STAGE_NUM: usize = 0x004;
const MATERIAL_TEX_COORD_IDX: usize = 0x028;
const MATERIAL_TEV_ORDER_IDX: usize = 0x0BC;
const TEX_COORD_STRIDE: usize = 4;
const TEV_ORDER_STRIDE: usize = 4;
/// `J3DTevStageInfo` entry size (`J3DTevs.h:171-192`).
const TEV_STAGE_INFO: usize = 0x14;
/// The blitting-processor register file a material's TEV state is decoded into
/// (`crate::gx_decode::BpState`).
const BP_WORDS: usize = 256;
const MATERIAL_TEV_KCOLOR_IDX: usize = 0x094;
const MATERIAL_TEV_KCOLOR_SEL: usize = 0x09C;
const MATERIAL_TEV_KALPHA_SEL: usize = 0x0AC;
const MATERIAL_TEV_COLOR_IDX: usize = 0x0DC;
const MATERIAL_TEV_STAGE_IDX: usize = 0x0E4;
const TEX_GEN_MAX: u8 = 8;
const TEV_STAGE_MAX: u8 = 16;
const GX_TEXMTX0: u8 = 30;
const GX_IDENTITY: u8 = 60;
const WRAP_CLAMP: u8 = 0;
const WRAP_REPEAT: u8 = 1;
const WRAP_MIRROR: u8 = 2;
const BOX_SAMPLES: usize = 16;
pub const LAYER_SIZE: u32 = 512;
const HIERARCHY_END: u16 = 0;
const HIERARCHY_BEGIN_CHILD: u16 = 1;
const HIERARCHY_END_CHILD: u16 = 2;
const HIERARCHY_JOINT: u16 = 0x10;
const HIERARCHY_MATERIAL: u16 = 0x11;
const HIERARCHY_SHAPE: u16 = 0x12;
const PARENT_UNSET: i32 = -1;
const PARENT_ROOT: i32 = -2;
const JOINT_SCALE: usize = 4;
const JOINT_ROTATION: usize = 0x10;
const JOINT_TRANSLATION: usize = 0x18;
const TRIG_SHIFT: u32 = 4;
const TRIG_ENTRIES: f64 = 4096.0;
const TRIG_QUARTER: u32 = 1024;
const PARENT_NONE: u16 = 0xFFFF;
const SHAPE_MATRIX_DIRECT: u8 = 0;
const SHAPE_MATRIX_MULTI: u8 = 3;
const MATRIX_INDEX_DIVISOR: u32 = 3;
const MATRIX_UNSET: u16 = 0xFFFF;
/// `J3DJointBlock::mpNameTable` (`J3DJointFactory.h:33`): the `ResNTAB` the loader turns into
/// `J3DModelData::getJointName()` (`J3DModelLoader.cpp:370-383`).
const JOINT_NAME_TABLE: usize = 0x14;
/// `ResNTAB::Entry` (`JUTNameTab.h:9-12`): the key code and the string offset of one name.
const NAME_ENTRY_STRIDE: usize = 4;
const NAME_ENTRY_OFFSET: usize = 2;
const SHAPE_INDEX_TABLE: usize = 0x1C;
const SHAPE_INIT_MATRIX_SLOTS: usize = 0x02;
const SHAPE_INIT_MATRIX_FIRST: usize = 0x04;
const ENVELOPE_TABLE_COUNT: usize = 0x08;
const ENVELOPE_TABLE_MIXES: usize = 0x0C;
const ENVELOPE_TABLE_INDEX: usize = 0x10;
const ENVELOPE_TABLE_WEIGHT: usize = 0x14;
const EVP1_INVERSE_TABLE: usize = 0x18;
pub const SKIN_INFLUENCES: usize = 4;
const COMMAND_NOP: u8 = 0x00;
const COMMAND_QUADS: u8 = 0x80;
const COMMAND_TRIANGLES: u8 = 0x90;
const COMMAND_STRIP: u8 = 0x98;
const COMMAND_FAN: u8 = 0xA0;
const COMMAND_LINES: u8 = 0xA8;
const COMMAND_LINE_STRIP: u8 = 0xB0;
const COMMAND_POINTS: u8 = 0xB8;
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BdlError {
    Truncated,
    Magic,
    Block,
    Hierarchy,
    Transform,
    Envelope,
    Descriptor,
    Shape,
    Command,
    Range,
    Texture,
}

impl BdlError {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Truncated => "bdl data truncated",
            Self::Magic => "bdl magic mismatch",
            Self::Block => "bdl block table invalid",
            Self::Hierarchy => "bdl joint hierarchy invalid",
            Self::Transform => "bdl joint transform unsupported",
            Self::Envelope => "bdl envelope matrix unsupported",
            Self::Descriptor => "bdl vertex descriptor unsupported",
            Self::Shape => "bdl shape matrix unsupported",
            Self::Command => "bdl display list command unsupported",
            Self::Range => "bdl index out of range",
            Self::Texture => "bdl texture format unsupported",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimBinding {
    pub set: u32,
    pub track: u32,
}

#[derive(Debug, Clone, Default)]
pub struct RoomMesh {
    pub groups: Vec<RoomGroup>,
    pub textures: Vec<RoomTexture>,
    /// TEX1's `JUTNameTab`, in texture order (`J3DModelLoader.cpp:493-502`).
    pub texture_names: Vec<String>,
    pub uv_placements: Vec<[f32; 4]>,
    pub animations: Vec<crate::j3d::btk::TextureAnimation>,
    /// `J3DModelData`'s material table (`J3DMaterialAttach`): one [`MaterialSlot`] per `MAT3`
    /// material, in material order, which is the order `JUTNameTab::getIndex` and every animation
    /// name lookup answer in.
    pub materials: Vec<MaterialSlot>,
    pub joints: Vec<[f32; 3]>,
    /// Bind-pose world matrix per joint, each the product of its ancestors'
    /// locals. [`RoomMesh::joint_locals`] recovers the per-joint factor these
    /// were composed from, which is what an animation delta multiplies against.
    pub joint_matrices: Vec<Mat4>,
    /// `EVP1`'s `mpInvJointMtx` (`J3DEnvelopBlock`, `J3DModelLoader.h:32`), the inverse bind
    /// matrix the vertex shader concatenates with the animated joint world. It is not always the
    /// inverse of the `JNT1` bind world: the joint init rotations are not the skin bind rotations.
    pub inverse_bind: Vec<Mat4>,
    pub joint_parents: Vec<u16>,
    /// `J3DModelData::getJointName()` (`J3DModelData.h:59`), the `JNT1` block's `ResNTAB`
    /// (`J3DJointFactory.h:33`, `JUTNameTab.h:6-17`) in joint order: entry `i` is joint `i`'s
    /// name, which is the index `JUTNameTab::getIndex` answers with (`JUTNameTab.cpp:368-378`).
    /// Empty for a model whose block carries no name table (`J3DModelLoader.cpp:373-379`).
    pub joint_names: Vec<String>,
}

impl RoomMesh {
    /// Per-joint bind local, recovered as `inverse(parent_world) * joint_matrices[j]`.
    /// The root's local is its own world matrix.
    pub fn joint_locals(&self) -> Vec<Mat4> {
        let inverse = |world: &Mat4| world.try_inverse().unwrap_or(Mat4::IDENTITY);
        self.joint_matrices
            .iter()
            .enumerate()
            .map(|(joint, world)| {
                let parent = self.joint_parents.get(joint).copied().unwrap_or(u16::MAX);
                match usize::try_from(parent) {
                    // bdl.rs walks parents top-down, so a parent always sorts
                    // before its child and the bind chain is already built.
                    Ok(parent) if parent < joint => {
                        let parent_world = self.joint_matrices[parent];
                        inverse(&parent_world) * *world
                    }
                    _ => *world,
                }
            })
            .collect()
    }

    /// `JUTNameTab::getIndex(name)` - `JUTNameTab.cpp:368-378`, the answer behind
    /// `dDemo_actor_c::JSGFindNodeID` (`d_demo.h:84-87`). The reference searches the name table
    /// with `calcKeyCode` as a fast-path filter and `strcmp` for the verdict, so the verdict is
    /// the byte equality below; retail's `-1` for a miss is [`Option::None`].
    pub fn find_node_id(&self, name: &[u8]) -> Option<u32> {
        let index = self
            .joint_names
            .iter()
            .position(|joint| joint.as_bytes() == name)?;
        u32::try_from(index).ok()
    }

    /// The matrix half of `dDemo_actor_c::JSGGetNodeTransformation` (`d_demo.h:88-92`), which
    /// reads `mModel->getAnmMtx(no)` (`J3DModel.h:75`). The port's `JNT1` walk answers with the
    /// node transforms that block carries; a node past the joint array is the reference's
    /// out-of-range read, so it answers nothing.
    pub fn node_transform(&self, node: u32) -> Option<Mat4> {
        self.joint_matrices
            .get(usize::try_from(node).ok()?)
            .copied()
    }
}

#[derive(Debug, Clone)]
pub struct RoomGroup {
    pub positions: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 3]>,
    /// Per-vertex alpha (`VA_COLOR0`'s fourth component), the rasterizer alpha
    /// TEV stages read as `GX_CA_RAS`. Empty on groups built without colours.
    pub alphas: Vec<f32>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub joint_indices: Vec<[u16; SKIN_INFLUENCES]>,
    pub joint_weights: Vec<[f32; SKIN_INFLUENCES]>,
    /// The joint a direct-matrix shape hangs off (`layout.matrix_field == None`,
    /// `J3DShapeMtx`'s `mUseMtxIndex`); the shape's positions are already in that joint's bind
    /// space, so an animated pose applies `pose[joint] * inverse(bind[joint])`.
    pub direct_joint: Option<u16>,
    pub texture_page: Option<u32>,
    pub lit: bool,
    /// `J3DColorBlock::getCullMode()` (`J3DMatBlock.h:1161`), a `GXCullMode`
    /// (`GXEnum.h:16-21`): 0 none, 1 front, 2 back, 3 all.
    pub cull: Option<u8>,
    /// The material's own alpha test, `None` when the material has none.
    pub alpha_test: Option<AlphaTest>,
    /// `J3DZModeInfo::mCompareEnable` (`J3DStruct.h:255`): whether the material's Z test is
    /// on. Link's eye materials turn it off (`cl.bdl`'s `eyeL`/`eyeR`), so the eye draws over
    /// the face it is modelled into instead of being hidden by it.
    pub z_compare: bool,
    /// `J3DZModeInfo::mUpdateEnable` (`J3DStruct.h:257`): whether the material writes depth.
    pub z_update: bool,
    /// `J3DBlendInfo::mBlendMode` (`J3DStruct.h:231`): `GX_BM_NONE` or `GX_BM_BLEND`.
    pub blend: u8,
    pub anim: Option<AnimBinding>,
    /// The shape's material slot, so material-scoped animations (e.g. the master grip's BRK
    /// shine) can target this group (`J3DShape::getMaterialID`).
    pub material: Option<u16>,
    /// Which of the room's four BG slots this group's model came from:
    /// `daBg_c::draw` lights `model.bdl`..`model3.bdl` with `TEV_TYPE_BG0 + i`
    /// (`tww/src/d/actor/d_a_bg.cpp:276`).
    pub bg: u8,
}

impl Default for RoomGroup {
    /// The default Z mode, `j3dDefaultZModeID` (`J3DTevs.cpp:311`): the Z test compares and
    /// writes, and the default blend is opaque (`J3DPEBlockOpa::load`,
    /// `J3DMatBlock.cpp:1454-1460`).
    fn default() -> Self {
        Self {
            positions: Vec::new(),
            colors: Vec::new(),
            alphas: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            joint_indices: Vec::new(),
            joint_weights: Vec::new(),
            direct_joint: None,
            texture_page: None,
            lit: false,
            cull: None,
            alpha_test: None,
            z_compare: true,
            z_update: true,
            blend: GX_BM_NONE,
            anim: None,
            material: None,
            bg: 0,
        }
    }
}

/// `J3DAlphaComp` (`J3DMatBlock.h:704-759`): the alpha compare the material's
/// `J3DPEBlock` loads (`J3DAlphaComp::load`, `J3DMatBlock.h:745-747`).
///
/// The two compares run on the fragment's alpha against their own reference,
/// and `op` combines them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlphaTest {
    /// `J3DAlphaCompInfo::mComp0` (`J3DStruct.h:262`), a `GXCompare`.
    pub comp0: u8,
    /// `J3DAlphaCompInfo::mRef0`.
    pub ref0: u8,
    /// `J3DAlphaCompInfo::mOp`, a `GXAlphaOp`.
    pub op: u8,
    /// `J3DAlphaCompInfo::mComp1`, a `GXCompare`.
    pub comp1: u8,
    /// `J3DAlphaCompInfo::mRef1`.
    pub ref1: u8,
}

/// One `GXCompare` (`GXEnum.h:465-474`) of an alpha test.
fn alpha_compare(comp: u8, value: u8, reference: u8) -> bool {
    match comp {
        0 => false,
        1 => value < reference,
        2 => value == reference,
        3 => value <= reference,
        4 => value > reference,
        5 => value != reference,
        6 => value >= reference,
        _ => true,
    }
}

impl AlphaTest {
    /// Whether a fragment with this alpha survives the test: the two compares
    /// combined by `op` (`J3DAlphaComp::load`, `J3DMatBlock.h:745-747`).
    pub fn passes(&self, alpha: u8) -> bool {
        let first = alpha_compare(self.comp0, alpha, self.ref0);
        let second = alpha_compare(self.comp1, alpha, self.ref1);
        match self.op {
            0 => first && second,
            1 => first || second,
            2 => first != second,
            _ => first == second,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RoomTexture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl RoomMesh {
    pub fn append(&mut self, mut part: RoomMesh) {
        let page_base = self.textures.len() as u32;
        let animation_base = self.animations.len() as u32;
        let joint_base = self.joints.len() as u16;
        let material_base = self.materials.len() as u16;
        for group in &mut part.groups {
            if let Some(page) = group.texture_page.as_mut() {
                *page += page_base;
            }
            if let Some(binding) = group.anim.as_mut() {
                binding.set += animation_base;
            }
            if let Some(joint) = group.direct_joint.as_mut() {
                *joint += joint_base;
            }
            if let Some(material) = group.material.as_mut() {
                *material += material_base;
            }
            for (indices, weights) in group.joint_indices.iter_mut().zip(&group.joint_weights) {
                for (index, weight) in indices.iter_mut().zip(weights) {
                    if *weight > 0.0 && *index != PARENT_NONE {
                        *index += joint_base;
                    }
                }
            }
        }
        for material in &mut part.materials {
            for unit in material.tex_nos.iter_mut().flatten() {
                *unit += page_base as u16;
            }
        }
        for parent in &mut part.joint_parents {
            if *parent != PARENT_NONE {
                *parent += joint_base;
            }
        }
        self.uv_placements.append(&mut part.uv_placements);
        self.animations.append(&mut part.animations);
        self.groups.append(&mut part.groups);
        self.materials.append(&mut part.materials);
        self.textures.append(&mut part.textures);
        self.texture_names.append(&mut part.texture_names);
        self.joints.append(&mut part.joints);
        self.joint_matrices.append(&mut part.joint_matrices);
        self.inverse_bind.append(&mut part.inverse_bind);
        self.joint_parents.append(&mut part.joint_parents);
        self.joint_names.append(&mut part.joint_names);
    }
}

pub fn parse(
    data: &[u8],
    origin: [f32; 2],
    angle: f32,
    animation: Option<&crate::j3d::btk::TextureAnimation>,
) -> Result<RoomMesh, BdlError> {
    let blocks = Blocks::parse(data)?;
    let Joints {
        worlds,
        matrices,
        parents,
        names,
        material_nodes,
    } = read_joints(data, &blocks)?;
    let draw_joints = read_draw_joints(data, &blocks, worlds.len())?;
    let envelopes = read_envelopes(data, &blocks, worlds.len())?;
    let inverse_bind = read_inverse_bind(data, &blocks, worlds.len())?;
    let vertices = read_vertex_arrays(data, &blocks)?;
    let materials = read_materials(data, &blocks)?;
    let (textures, texture_names) = read_textures(data, &blocks)?;
    let (sin, cos) = angle.sin_cos();
    let context = ShapeContext {
        data,
        vertices: &vertices,
        origin,
        sin,
        cos,
        animation,
    };
    let mut mesh = RoomMesh::default();
    mesh.joints = worlds;
    mesh.joint_parents = parents;
    mesh.joint_names = names;
    mesh.materials = materials.iter().map(MaterialBinding::slot).collect();
    mesh.texture_names = texture_names;
    if let Some(animation) = animation {
        mesh.animations.push(animation.clone());
    }
    read_shapes(
        &context,
        &blocks,
        &matrices,
        &inverse_bind,
        &draw_joints,
        &envelopes,
        &material_nodes,
        &materials,
        textures.len(),
        &mut mesh,
    )?;
    mesh.joint_matrices = matrices;
    mesh.inverse_bind = inverse_bind;
    bake_textures(&mut mesh, &textures);
    Ok(mesh)
}

fn at(base: usize, offset: usize) -> Result<usize, BdlError> {
    base.checked_add(offset).ok_or(BdlError::Truncated)
}

fn read_u16(data: &[u8], start: usize) -> Result<u16, BdlError> {
    let end = start.checked_add(2).ok_or(BdlError::Truncated)?;
    let bytes = data.get(start..end).ok_or(BdlError::Truncated)?;
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_i16(data: &[u8], start: usize) -> Result<i16, BdlError> {
    let end = start.checked_add(2).ok_or(BdlError::Truncated)?;
    let bytes = data.get(start..end).ok_or(BdlError::Truncated)?;
    Ok(i16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], start: usize) -> Result<u32, BdlError> {
    let end = start.checked_add(4).ok_or(BdlError::Truncated)?;
    let bytes = data.get(start..end).ok_or(BdlError::Truncated)?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_f32(data: &[u8], start: usize) -> Result<f32, BdlError> {
    let end = start.checked_add(4).ok_or(BdlError::Truncated)?;
    let bytes = data.get(start..end).ok_or(BdlError::Truncated)?;
    Ok(f32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn trig_entry(index: u32) -> f32 {
    (f64::from(index) * (std::f64::consts::TAU / TRIG_ENTRIES)).sin() as f32
}

fn trig_index(value: i16) -> u32 {
    u32::from(value as u16) >> TRIG_SHIFT
}

fn trig_sin(value: i16) -> f32 {
    trig_entry(trig_index(value))
}

fn trig_cos(value: i16) -> f32 {
    trig_entry(trig_index(value) + TRIG_QUARTER)
}

fn joint_matrix(scale: [f32; 3], rotation: [i16; 3], translation: [f32; 3]) -> Mat4 {
    let sx = trig_sin(rotation[0]);
    let cx = trig_cos(rotation[0]);
    let sy = trig_sin(rotation[1]);
    let cy = trig_cos(rotation[1]);
    let sz = trig_sin(rotation[2]);
    let cz = trig_cos(rotation[2]);
    let mut rows = [[0.0_f32; 4]; 4];
    rows[2][0] = -sy;
    rows[0][0] = cz * cy;
    rows[1][0] = sz * cy;
    rows[2][1] = cy * sx;
    rows[2][2] = cy * cx;
    let cxsz = cx * sz;
    let sxcz = sx * cz;
    rows[0][1] = sxcz * sy - cxsz;
    rows[1][2] = cxsz * sy - sxcz;
    let sxsz = sx * sz;
    let cxcz = cx * cz;
    rows[0][2] = cxcz * sy + sxsz;
    rows[1][1] = sxsz * sy + cxcz;
    rows[3] = [0.0, 0.0, 0.0, 1.0];
    for row in rows.iter_mut().take(3) {
        row[0] *= scale[0];
        row[1] *= scale[1];
        row[2] *= scale[2];
    }
    rows[0][3] = translation[0];
    rows[1][3] = translation[1];
    rows[2][3] = translation[2];
    Mat4::from_cols_array_2d(&rows).transpose()
}

struct Blocks {
    entries: Vec<([u8; 4], usize, usize)>,
}

impl Blocks {
    fn parse(data: &[u8]) -> Result<Self, BdlError> {
        if data.len() < HEADER_LEN {
            return Err(BdlError::Truncated);
        }
        if data[..8] != MAGIC && data[..8] != BMD_MAGIC {
            return Err(BdlError::Magic);
        }
        let count = read_u32(data, 12)? as usize;
        if count > data.len() / BLOCK_LEN {
            return Err(BdlError::Block);
        }
        let mut entries = Vec::with_capacity(count);
        let mut cursor = HEADER_LEN;
        for _ in 0..count {
            let tag_bytes = data.get(cursor..cursor + 4).ok_or(BdlError::Block)?;
            let mut tag = [0_u8; 4];
            tag.copy_from_slice(tag_bytes);
            let size = read_u32(data, cursor + 4)? as usize;
            if size < BLOCK_LEN {
                return Err(BdlError::Block);
            }
            let end = cursor.checked_add(size).ok_or(BdlError::Block)?;
            if end > data.len() {
                return Err(BdlError::Block);
            }
            entries.push((tag, cursor, end));
            cursor = end;
        }
        Ok(Self { entries })
    }

    fn get(&self, tag: &[u8; 4]) -> Option<(usize, usize)> {
        self.entries
            .iter()
            .find(|(candidate, _, _)| candidate == tag)
            .map(|&(_, start, end)| (start, end))
    }

    fn find(&self, tag: &[u8; 4]) -> Result<(usize, usize), BdlError> {
        self.get(tag).ok_or(BdlError::Block)
    }
}

/// What one `JNT1` walk yields: the joint locals composed into bind-pose world matrices, the
/// per-joint parent link, the `ResNTAB` name table in joint order, and the `SHP1` material
/// attachment the `INF1` hierarchy carries.
struct Joints {
    worlds: Vec<[f32; 3]>,
    matrices: Vec<Mat4>,
    parents: Vec<u16>,
    names: Vec<String>,
    material_nodes: Vec<(u16, Option<u16>)>,
}

/// `J3DModelLoader::readJoint`'s name half - `J3DModelLoader.cpp:370-383`: the `JNT1` block's
/// `mpNameTable` is a `ResNTAB` (`JUTNameTab.h:6-17`) whose `mEntryNum` entries are the joint
/// names in joint order. A block with no name table leaves the model's `mJointName` NULL
/// (`:373-379`), which is an empty name list here. Each entry's `mOffs` is relative to the table
/// itself (`ResNTAB::getName`, `JUTNameTab.h:14-16`).
fn read_joint_names(
    data: &[u8],
    joint_start: usize,
    joint_end: usize,
) -> Result<Vec<String>, BdlError> {
    let table = read_u32(data, at(joint_start, JOINT_NAME_TABLE)?)?;
    if table == 0 {
        return Ok(Vec::new());
    }
    let base = at(joint_start, table as usize)?;
    let count = usize::from(read_u16(data, base)?);
    if at(base, 4 + count * NAME_ENTRY_STRIDE)? > joint_end {
        return Err(BdlError::Block);
    }
    let mut names = Vec::with_capacity(count);
    for entry in 0..count {
        let offset = usize::from(read_u16(
            data,
            at(base, 4 + entry * NAME_ENTRY_STRIDE + NAME_ENTRY_OFFSET)?,
        )?);
        let string = at(base, offset)?;
        if string >= joint_end {
            return Err(BdlError::Block);
        }
        let bytes = data.get(string..joint_end).ok_or(BdlError::Truncated)?;
        let length = bytes
            .iter()
            .position(|&byte| byte == 0)
            .ok_or(BdlError::Block)?;
        let name = std::str::from_utf8(&bytes[..length]).map_err(|_| BdlError::Block)?;
        names.push(name.to_owned());
    }
    Ok(names)
}

fn read_joints(data: &[u8], blocks: &Blocks) -> Result<Joints, BdlError> {
    let (joint_start, joint_end) = blocks.find(b"JNT1")?;
    let names = read_joint_names(data, joint_start, joint_end)?;
    let joint_count = usize::from(read_u16(data, joint_start + 8)?);
    let init_start = at(
        joint_start,
        read_u32(data, at(joint_start, 0x0C)?)? as usize,
    )?;
    let index_start = at(
        joint_start,
        read_u32(data, at(joint_start, 0x10)?)? as usize,
    )?;
    let init_len = index_start.checked_sub(init_start).ok_or(BdlError::Block)?;
    if init_len != joint_count * JOINT_INIT_STRIDE {
        return Err(BdlError::Block);
    }
    let mut locals = Vec::new();
    for joint in 0..joint_count {
        let slot = usize::from(read_u16(data, at(index_start, joint * 2)?)?);
        if slot >= joint_count {
            return Err(BdlError::Range);
        }
        let init = at(init_start, slot * JOINT_INIT_STRIDE)?;
        let scale = [
            read_f32(data, at(init, JOINT_SCALE)?)?,
            read_f32(data, at(init, JOINT_SCALE + 4)?)?,
            read_f32(data, at(init, JOINT_SCALE + 8)?)?,
        ];
        let rotation = [
            read_i16(data, at(init, JOINT_ROTATION)?)?,
            read_i16(data, at(init, JOINT_ROTATION + 2)?)?,
            read_i16(data, at(init, JOINT_ROTATION + 4)?)?,
        ];
        let translation = [
            read_f32(data, at(init, JOINT_TRANSLATION)?)?,
            read_f32(data, at(init, JOINT_TRANSLATION + 4)?)?,
            read_f32(data, at(init, JOINT_TRANSLATION + 8)?)?,
        ];
        locals.push(joint_matrix(scale, rotation, translation));
    }

    let (hierarchy_start, hierarchy_end) = blocks.find(b"INF1")?;
    let mut cursor = at(
        hierarchy_start,
        read_u32(data, at(hierarchy_start, 0x14)?)? as usize,
    )?;
    if cursor > hierarchy_end {
        return Err(BdlError::Hierarchy);
    }
    let mut parents = vec![PARENT_UNSET; joint_count];
    let mut stack = vec![(PARENT_ROOT, PARENT_ROOT)];
    let mut material_nodes = Vec::new();
    let mut current_material = None;
    loop {
        if cursor + 4 > hierarchy_end {
            return Err(BdlError::Hierarchy);
        }
        let kind = read_u16(data, cursor)?;
        let value = read_u16(data, cursor + 2)?;
        cursor += 4;
        match kind {
            HIERARCHY_END => break,
            HIERARCHY_BEGIN_CHILD => {
                let current = stack.last().copied().ok_or(BdlError::Hierarchy)?.1;
                stack.push((current, current));
            }
            HIERARCHY_END_CHILD => {
                if stack.len() <= 1 {
                    return Err(BdlError::Hierarchy);
                }
                stack.pop();
            }
            HIERARCHY_JOINT => {
                let (parent, _) = stack.last().copied().ok_or(BdlError::Hierarchy)?;
                let joint = usize::from(value);
                if joint >= joint_count || parents[joint] != PARENT_UNSET {
                    return Err(BdlError::Hierarchy);
                }
                parents[joint] = parent;
                let top = stack.last_mut().ok_or(BdlError::Hierarchy)?;
                top.1 = joint as i32;
            }
            HIERARCHY_MATERIAL => current_material = Some(value),
            HIERARCHY_SHAPE => material_nodes.push((value, current_material)),
            _ => return Err(BdlError::Hierarchy),
        }
    }
    if parents.contains(&PARENT_UNSET) {
        return Err(BdlError::Hierarchy);
    }

    let mut resolved_matrices: Vec<Option<Mat4>> = vec![None; joint_count];
    for joint in 0..joint_count {
        if resolved_matrices[joint].is_some() {
            continue;
        }
        let mut chain = Vec::new();
        let mut current = joint;
        let mut world = loop {
            if let Some(resolved) = resolved_matrices[current] {
                break resolved;
            }
            let parent = parents[current];
            if parent == PARENT_ROOT {
                let resolved = locals[current];
                resolved_matrices[current] = Some(resolved);
                break resolved;
            }
            if parent < 0 {
                return Err(BdlError::Hierarchy);
            }
            chain.push(current);
            current = parent as usize;
        };
        for member in chain.iter().rev() {
            world *= locals[*member];
            resolved_matrices[*member] = Some(world);
        }
    }
    let matrices = resolved_matrices
        .into_iter()
        .map(|matrix| matrix.ok_or(BdlError::Hierarchy))
        .collect::<Result<Vec<_>, BdlError>>()?;
    let worlds = matrices
        .iter()
        .map(|matrix| [matrix.w_axis.x, matrix.w_axis.y, matrix.w_axis.z])
        .collect();
    let joint_parents = parents
        .iter()
        .map(|&parent| {
            if parent < 0 {
                PARENT_NONE
            } else {
                parent as u16
            }
        })
        .collect();
    Ok(Joints {
        worlds,
        matrices,
        parents: joint_parents,
        names,
        material_nodes,
    })
}

#[derive(Debug, Clone, Copy)]
struct DrawBinding {
    target: u16,
    blended: bool,
}

#[derive(Debug, Clone, Copy, Default)]
struct SkinBinding {
    indices: [u16; SKIN_INFLUENCES],
    weights: [f32; SKIN_INFLUENCES],
    /// The bind world of a whole-joint draw matrix, the matrix the vertex has to
    /// leave the joint's space through before the skin matrix applies.
    ///
    /// `None` for an envelope, whose vertices are in model space already.
    bind: Option<Mat4>,
}

fn read_draw_joints(
    data: &[u8],
    blocks: &Blocks,
    joint_count: usize,
) -> Result<Vec<DrawBinding>, BdlError> {
    let (start, _) = blocks.find(b"DRW1")?;
    let count = usize::from(read_u16(data, start + 8)?);
    let flags_start = at(start, read_u32(data, at(start, 0x0C)?)? as usize)?;
    let index_start = at(start, read_u32(data, at(start, 0x10)?)? as usize)?;
    let mut joints = Vec::with_capacity(count);
    for slot in 0..count {
        let flag = *data.get(flags_start + slot).ok_or(BdlError::Truncated)?;
        let target = read_u16(data, at(index_start, slot * 2)?)?;
        if flag == 0 && usize::from(target) >= joint_count {
            return Err(BdlError::Range);
        }
        joints.push(DrawBinding {
            target,
            blended: flag != 0,
        });
    }
    Ok(joints)
}

fn read_envelopes(
    data: &[u8],
    blocks: &Blocks,
    joint_count: usize,
) -> Result<Vec<SkinBinding>, BdlError> {
    let Some((start, end)) = blocks.get(b"EVP1") else {
        return Ok(Vec::new());
    };
    let count = usize::from(read_u16(data, at(start, ENVELOPE_TABLE_COUNT)?)?);
    let mixes_at = at(
        start,
        read_u32(data, at(start, ENVELOPE_TABLE_MIXES)?)? as usize,
    )?;
    let index_at = at(
        start,
        read_u32(data, at(start, ENVELOPE_TABLE_INDEX)?)? as usize,
    )?;
    let weight_at = at(
        start,
        read_u32(data, at(start, ENVELOPE_TABLE_WEIGHT)?)? as usize,
    )?;
    let mut bindings = Vec::with_capacity(count);
    let mut mix = 0_usize;
    for envelope in 0..count {
        let entries = usize::from(
            *data
                .get(at(mixes_at, envelope)?)
                .ok_or(BdlError::Truncated)?,
        );
        if entries == 0 {
            return Err(BdlError::Envelope);
        }
        let mut pairs = Vec::with_capacity(entries);
        for slot in 0..entries {
            let joint = at(index_at, (mix + slot) * 2)?;
            let weight = at(weight_at, (mix + slot) * 4)?;
            if at(joint, 2)? > end || at(weight, 4)? > end {
                return Err(BdlError::Block);
            }
            let index = read_u16(data, joint)?;
            if usize::from(index) >= joint_count {
                return Err(BdlError::Range);
            }
            pairs.push((index, read_f32(data, weight)?));
        }
        mix += entries;
        // `calcWeightEnvelopeMtx` (`tww/src/JSystem/J3DGraphAnimator/J3DModel.cpp:522`) accepts
        // any mix count; the renderer's skin carries four slots, so keep the four strongest and
        // renormalize.
        pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        pairs.truncate(SKIN_INFLUENCES);
        let total: f32 = pairs.iter().map(|pair| pair.1).sum();
        let mut binding = SkinBinding::default();
        for (slot, (index, weight)) in pairs.iter().enumerate() {
            binding.indices[slot] = *index;
            binding.weights[slot] = if total > 0.0 {
                weight / total
            } else {
                f32::from(slot == 0)
            };
        }
        bindings.push(binding);
    }
    Ok(bindings)
}

/// `EVP1`'s `mpInvJointMtx` rows, one 3x4 `Mtx` per joint (`J3DEnvelopBlock`). The vertex
/// pipeline concatenates `worldMtx * invMtx` (`J3DModel.cpp:595`), so this is the bind the skin
/// must cancel, not the inverse of the joint-init world.
fn read_inverse_bind(
    data: &[u8],
    blocks: &Blocks,
    joint_count: usize,
) -> Result<Vec<Mat4>, BdlError> {
    let Some((start, _)) = blocks.get(b"EVP1") else {
        return Ok(Vec::new());
    };
    let table = at(
        start,
        read_u32(data, at(start, EVP1_INVERSE_TABLE)?)? as usize,
    )?;
    let mut out = Vec::with_capacity(joint_count);
    for joint in 0..joint_count {
        let base = at(table, joint * 0x30)?;
        let mut m = [0.0_f32; 12];
        for (slot, value) in m.iter_mut().enumerate() {
            *value = read_f32(data, at(base, slot * 4)?)?;
        }
        out.push(Mat4::from_cols_array(&[
            m[0], m[4], m[8], 0.0, m[1], m[5], m[9], 0.0, m[2], m[6], m[10], 0.0, m[3], m[7],
            m[11], 1.0,
        ]));
    }
    Ok(out)
}

fn skin_binding(
    draw: u16,
    draws: &[DrawBinding],
    envelopes: &[SkinBinding],
    joint_matrices: &[Mat4],
    inverse_bind: &[Mat4],
) -> Result<SkinBinding, BdlError> {
    let entry = *draws.get(usize::from(draw)).ok_or(BdlError::Range)?;
    if !entry.blended {
        let joint = usize::from(entry.target);
        if joint >= joint_matrices.len() {
            return Err(BdlError::Range);
        }
        let mut binding = SkinBinding::default();
        binding.indices[0] = entry.target;
        binding.weights[0] = 1.0;
        // A whole-joint draw matrix is the joint's own world matrix
        // (`J3DModel::calcDrawMtx`, `J3DModel.cpp:787-825`), so its vertices are in the joint's
        // space and the skin matrix has to be taken back out of them first. The skin matrix is
        // the joint's world matrix times `EVP1`'s inverse joint matrix
        // (`J3DModel::calcWeightEnvelopeMtx`, `J3DModel.cpp:574-680`), so the bind world that
        // cancels it is the inverse of that inverse joint matrix.
        binding.bind = Some(if joint < inverse_bind.len() {
            inverse_bind[joint]
                .try_inverse()
                .ok_or(BdlError::Envelope)?
        } else {
            // Without an `EVP1` the skin matrix falls back to the joint's bind world, so the
            // vertex leaves the joint's space through that one. Bounds-check: the title
            // archives carry envelopes whose target need not have a JNT1 row of its own.
            *joint_matrices.get(joint).ok_or(BdlError::Range)?
        });
        return Ok(binding);
    }
    Ok(*envelopes
        .get(usize::from(entry.target))
        .ok_or(BdlError::Range)?)
}

struct VertexArrays {
    position_at: usize,
    position_count: usize,
    color_at: usize,
    color_count: usize,
    normal_at: usize,
    normal_count: usize,
    normal_stride: usize,
    normal_frac: u32,
    texcoord_at: usize,
    texcoord_count: usize,
    texcoord_frac: u32,
}

fn next_relative(data: &[u8], start: usize, after: u32) -> Result<Option<u32>, BdlError> {
    let mut smallest: Option<u32> = None;
    let mut field = after + 4;
    while field < 0x40 {
        let value = read_u32(data, at(start, field as usize)?)?;
        if value != 0 {
            smallest = Some(smallest.map_or(value, |current| current.min(value)));
        }
        field += 4;
    }
    Ok(smallest)
}

fn read_vertex_arrays(data: &[u8], blocks: &Blocks) -> Result<VertexArrays, BdlError> {
    let (start, end) = blocks.find(b"VTX1")?;
    let position_rel = read_u32(data, at(start, 0x0C)?)?;
    let normal_rel = read_u32(data, at(start, 0x10)?)?;
    let color_rel = read_u32(data, at(start, 0x18)?)?;
    let texcoord_rel = read_u32(data, at(start, 0x20)?)?;
    if position_rel == 0 {
        return Err(BdlError::Descriptor);
    }
    let position_end = match next_relative(data, start, 0x0C)? {
        Some(rel) => at(start, rel as usize)?,
        None => end,
    };
    let position_at = at(start, position_rel as usize)?;
    let position_bytes = position_end
        .checked_sub(position_at)
        .ok_or(BdlError::Block)?;
    let position_count = position_bytes / POSITION_STRIDE;

    let (color_at, color_count) = if color_rel == 0 {
        (0, 0)
    } else {
        let color_end = match next_relative(data, start, 0x18)? {
            Some(rel) => at(start, rel as usize)?,
            None => end,
        };
        let color_at = at(start, color_rel as usize)?;
        let color_bytes = color_end.checked_sub(color_at).ok_or(BdlError::Block)?;
        (color_at, color_bytes / COLOR_STRIDE)
    };

    let (normal_at, normal_bytes) = if normal_rel == 0 {
        (0, 0)
    } else {
        let normal_end = match next_relative(data, start, 0x10)? {
            Some(rel) => at(start, rel as usize)?,
            None => end,
        };
        let normal_at = at(start, normal_rel as usize)?;
        let normal_bytes = normal_end.checked_sub(normal_at).ok_or(BdlError::Block)?;
        (normal_at, normal_bytes)
    };

    let (texcoord_at, texcoord_count) = if texcoord_rel == 0 {
        (0, 0)
    } else {
        let texcoord_end = match next_relative(data, start, 0x20)? {
            Some(rel) => at(start, rel as usize)?,
            None => end,
        };
        let texcoord_at = at(start, texcoord_rel as usize)?;
        let texcoord_bytes = texcoord_end
            .checked_sub(texcoord_at)
            .ok_or(BdlError::Block)?;
        (texcoord_at, texcoord_bytes / TEXCOORD_STRIDE)
    };

    let mut position_form = None;
    let mut normal_form = None;
    let mut color_form = None;
    let mut texcoord_form = None;
    let mut normal_frac = 0_u32;
    let mut texcoord_frac = 0_u32;
    let mut cursor = at(start, read_u32(data, at(start, 0x08)?)? as usize)?;
    loop {
        let attribute = read_u32(data, cursor)?;
        let components = read_u32(data, at(cursor, 4)?)?;
        let kind = read_u32(data, at(cursor, 8)?)?;
        if attribute == ATTRIBUTE_TEX0 {
            texcoord_form = Some((components, kind));
            texcoord_frac = u32::from(*data.get(at(cursor, 12)?).ok_or(BdlError::Truncated)?);
        }
        if attribute == ATTRIBUTE_NORMAL {
            normal_form = Some((components, kind));
            normal_frac = u32::from(*data.get(at(cursor, 12)?).ok_or(BdlError::Truncated)?);
        }
        cursor += FORM_STRIDE;
        if attribute == ATTRIBUTE_TERM {
            break;
        }
        if attribute == ATTRIBUTE_POSITION {
            position_form = Some((components, kind));
        }
        if attribute == ATTRIBUTE_COLOR0 {
            color_form = Some((components, kind));
        }
    }
    if position_form != Some(POSITION_FORM) {
        return Err(BdlError::Descriptor);
    }
    if color_rel != 0 && color_form != Some(COLOR_FORM) {
        return Err(BdlError::Descriptor);
    }
    if texcoord_rel != 0 && texcoord_form != Some(TEXCOORD_FORM) {
        return Err(BdlError::Descriptor);
    }
    if texcoord_rel != 0 && texcoord_frac > 31 {
        return Err(BdlError::Descriptor);
    }
    if normal_rel != 0
        && normal_form != Some(NORMAL_FORM_S16)
        && normal_form != Some(NORMAL_FORM_F32)
    {
        return Err(BdlError::Descriptor);
    }
    if normal_rel != 0 && normal_form == Some(NORMAL_FORM_S16) && normal_frac > 31 {
        return Err(BdlError::Descriptor);
    }
    let (normal_stride, normal_count) = if normal_rel == 0 {
        (0, 0)
    } else if normal_form == Some(NORMAL_FORM_F32) {
        (NORMAL_STRIDE_F32, normal_bytes / NORMAL_STRIDE_F32)
    } else {
        (NORMAL_STRIDE_S16, normal_bytes / NORMAL_STRIDE_S16)
    };

    Ok(VertexArrays {
        position_at,
        position_count,
        color_at,
        color_count,
        normal_at,
        normal_count,
        normal_stride,
        normal_frac,
        texcoord_at,
        texcoord_count,
        texcoord_frac,
    })
}

#[derive(Debug, Clone)]
struct MaterialBinding {
    tex_nos: [Option<u16>; TEX_UNITS],
    lit: bool,
    name: Option<String>,
    coord: Option<u8>,
    tex_gen: [Option<u8>; TEX_COORDS],
    cull: u8,
    alpha_test: Option<AlphaTest>,
    z_compare: bool,
    z_update: bool,
    blend: u8,
    model: Option<repame_view3d::ShadingModel>,
}

impl MaterialBinding {
    /// The page a room group samples: the material's first texture unit, the one
    /// `J3DMaterialFactory::newTexNo(idx, 0)` answers with (`J3DMaterialFactory.cpp:509-515`). The
    /// other seven units belong to a multi-texture TEV chain this port's room draw does not build.
    fn page(&self) -> Option<u16> {
        self.tex_nos[0]
    }

    /// The material as the model's material table holds it (`J3DMaterialTable`), the shape the
    /// btp, btk and brk passes write their slots in.
    fn slot(&self) -> MaterialSlot {
        MaterialSlot {
            name: self.name.clone(),
            tex_nos: self.tex_nos,
            coord: self.coord,
            tex_gen: self.tex_gen,
            alpha_test: self.alpha_test,
            model: self.model.clone(),
            ..MaterialSlot::default()
        }
    }

    /// The `GX_TEXMTX*` slot the named coord reads (`J3DTexCoord::getTexGenMtx`), `None` for a
    /// coord the material does not carry or one parked on `GX_IDENTITY`.
    fn coord_matrix(&self) -> Option<u8> {
        let coord = self.coord?;
        self.tex_gen.get(usize::from(coord)).copied().flatten()
    }

    /// `J3DMaterialTable::setTexMtxAnimator`'s entry-to-material answer for this material
    /// (`J3DMaterialAttach.cpp:284-304`): the track of `animation` the room draw follows. The
    /// reference writes the animation's own `texMtxID` into the material's matching tex-coord slot
    /// (`:289`, `:294`); a room group carries one uv set, so this port follows the coord its first
    /// textured TEV stage reads, and the matrix that coord starts on when the animation does not
    /// key it.
    fn animation_track(&self, animation: &crate::j3d::btk::TextureAnimation) -> Option<u32> {
        let name = self.name.as_deref()?;
        let coord = self.coord?;
        let slot = if animation.has_track(name, coord) {
            coord
        } else {
            self.coord_matrix()?
        };
        animation.track(name, slot)
    }
}

/// One `J3DMaterial`: the lookups the animation passes key on and the three slots they write.
///
/// `J3DMaterialAnm` is the reference's per-material half (`J3DMaterialAnm.h:168-175`), an array of
/// animator pointers per slot, and `J3DMaterialAnm::calc` (`J3DMaterialAnm.cpp:51-76`) is where
/// they land: the texture units on the `TevBlock` (`:60`), the texture matrix SRT (`:71-75`), and
/// the TEV colour registers (`:63-70`). This holds the landing sites, so a pass leaves the same
/// values behind as the reference's `calc` and the draw reads the animated material.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialSlot {
    /// `J3DModelData::getMaterialName()` entry (`JUTNameTab::getIndex`, `J3DMaterialAttach.cpp:265`).
    pub name: Option<String>,
    /// `J3DTevBlock::getTexNo(i)` over the eight units (`J3DMatBlock.h:304`, the `mTexNoIdx[8]`
    /// table at `0x084`; `newTexNo`, `J3DMaterialFactory.cpp:509-515`), each the TEX1 index the
    /// unit samples. `None` is the `0xFFFF` hole.
    pub tex_nos: [Option<u16>; TEX_UNITS],
    /// The tex coord slot the material's first textured TEV stage reads, which is the uv set the
    /// room draw samples.
    pub coord: Option<u8>,
    /// `J3DTexCoord::getTexGenMtx()` per coord (`J3DMaterialFactory::newTexCoord`, `:482-488`):
    /// the texture-matrix slot each coord starts on. `setTexMtxAnimator` re-points coord
    /// `texMtxID` at slot `texMtxID` (`GX_TEXMTX0 + texMtxID * 3`, `J3DMaterialAttach.cpp:294`).
    pub tex_gen: [Option<u8>; TEX_COORDS],
    /// `J3DTexMtxInfo::mSRT` (`J3DMaterialAnm.cpp:71-75`): the texture matrix a btk animates, per
    /// matrix slot. `setTexMtxAnimator` registers its animators by the animation's own
    /// `texMtxID` (`J3DMaterialAttach.cpp:289`), which is the slot index here.
    pub tex_mtxs: [Option<crate::j3d::btk::UvMatrix>; TEX_MTX_SLOTS],
    /// The TEV colour registers C0..C3 (`J3DTevBlock::getTevColor(i)`, `J3DMatBlock.h:308`) as a
    /// brk leaves them. `J3DMaterialAnm::calc` only applies the first three (`J3DMaterialAnm.cpp:63`).
    pub tev_colors: [Option<[i16; 4]>; TEV_COLOR_MAX],
    /// The TEV konst registers K0..K3 (`J3DTevBlock::getTevKColor(i)`, `J3DMatBlock.h:309`).
    pub tev_k_colors: [Option<[u8; 4]>; TEV_K_COLOR_MAX],
    /// The material's TEV program decoded from MAT3, `None` when its combiners
    /// name a register [`repame_view3d::ShadingModel`] cannot express.
    pub model: Option<repame_view3d::ShadingModel>,
    /// `J3DPEBlock`'s alpha compare (`J3DMaterialFactory::newAlphaComp`,
    /// `J3DMaterialFactory.cpp:629-635`), `None` when the material has no test.
    pub alpha_test: Option<AlphaTest>,
}
fn material_lit(
    data: &[u8],
    start: usize,
    end: usize,
    init: usize,
    color_chan_num: u32,
    color_chan_info: u32,
) -> Result<bool, BdlError> {
    if color_chan_num == 0 || color_chan_info == 0 {
        return Ok(false);
    }
    let num_table = at(start, color_chan_num as usize)?;
    let info_table = at(start, color_chan_info as usize)?;
    let num_index = usize::from(
        *data
            .get(at(init, MATERIAL_COLOR_CHAN_NUM)?)
            .ok_or(BdlError::Truncated)?,
    );
    // `J3DMaterialFactory::newColorChanNum` (`J3DMaterialFactory.cpp:444-450`): a material that
    // names no channel count has none.
    if num_index == usize::from(u8::MAX) {
        return Ok(false);
    }
    let num_at = at(num_table, num_index)?;
    if at(num_at, 1)? > end {
        return Err(BdlError::Block);
    }
    let channel_count = usize::from(*data.get(num_at).ok_or(BdlError::Truncated)?);
    if channel_count > COLOR_CHAN_MAX {
        return Err(BdlError::Descriptor);
    }
    for channel in 0..channel_count {
        let info_index = usize::from(read_u16(
            data,
            at(init, MATERIAL_COLOR_CHAN_IDX + channel * 2)?,
        )?);
        // `J3DMaterialFactory::newColorChan` (`J3DMaterialFactory.cpp:453-459`): a channel the
        // material does not name is the default one, which is off.
        if info_index == usize::from(u16::MAX) {
            continue;
        }
        let info = at(info_table, info_index * COLOR_CHAN_STRIDE)?;
        if at(info, COLOR_CHAN_STRIDE)? > end {
            return Err(BdlError::Block);
        }
        if *data.get(info).ok_or(BdlError::Truncated)? != 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `J3DMaterialFactory::newAlphaComp` (`J3DMaterialFactory.cpp:629-635`): the material's own
/// alpha compare, which its `J3DPEBlock` loads (`J3DAlphaComp::load`, `J3DMatBlock.h:745-747`).
///
/// A material that names no compare has the default one, `j3dDefaultAlphaCmpID`
/// (`J3DTevs.cpp:311`), which compares `ALWAYS` against `ALWAYS` and keeps every fragment.
fn material_alpha_test(
    data: &[u8],
    start: usize,
    end: usize,
    init: usize,
    alpha_comp_table: u32,
) -> Result<Option<AlphaTest>, BdlError> {
    if alpha_comp_table == 0 {
        return Ok(None);
    }
    let index = usize::from(read_u16(data, at(init, MATERIAL_ALPHA_COMP_IDX)?)?);
    if index == usize::from(u16::MAX) {
        return Ok(None);
    }
    let table = at(start, alpha_comp_table as usize)?;
    let info = at(table, index * ALPHA_COMP_STRIDE)?;
    if at(info, ALPHA_COMP_STRIDE)? > end {
        return Err(BdlError::Block);
    }
    let byte = |offset: usize| -> Result<u8, BdlError> {
        Ok(*data.get(at(info, offset)?).ok_or(BdlError::Truncated)?)
    };
    Ok(Some(AlphaTest {
        comp0: byte(0)?,
        ref0: byte(1)?,
        op: byte(2)?,
        comp1: byte(3)?,
        ref1: byte(4)?,
    }))
}

/// `J3DMaterialFactory::newZMode` (`J3DMaterialFactory.cpp:646-652`): the material's own Z mode,
/// which the game reads back through `J3DZMode::getCompareEnable` (`J3DMatBlock.h:631`).
///
/// A material that names no mode has the default one, `j3dDefaultZModeID` (`J3DTevs.cpp:311`),
/// which the Z mode table answers with compare on, `LEQUAL` and depth writes on
/// (`makeZModeTable`, `J3DTevs.cpp:270-282`).
///
/// The compare enable is what separates Link's eye materials from the rest of the model: they
/// turn it off, so the eye draws over the face it is modelled into rather than behind it.
fn material_z_mode(
    data: &[u8],
    start: usize,
    end: usize,
    init: usize,
    z_mode_table: u32,
) -> Result<(bool, bool), BdlError> {
    if z_mode_table == 0 {
        return Ok((true, true));
    }
    let index = usize::from(block_byte(data, init, MATERIAL_Z_MODE_IDX, end)?);
    if index == usize::from(u8::MAX) {
        return Ok((true, true));
    }
    let table = at(start, z_mode_table as usize)?;
    let info = at(table, index * Z_MODE_STRIDE)?;
    if at(info, Z_MODE_STRIDE)? > end {
        return Err(BdlError::Block);
    }
    let byte = |offset: usize| -> Result<u8, BdlError> {
        Ok(*data.get(at(info, offset)?).ok_or(BdlError::Truncated)?)
    };
    Ok((byte(0)? != 0, byte(2)? != 0))
}

/// `J3DMaterialFactory::newBlend` (`J3DMaterialFactory.cpp:636-642`): the material's own blend
/// mode, which the game reads back through `J3DBlend::getType` (`J3DMatBlock.h:668`).
///
/// A material that names no blend has the default one, `j3dDefaultBlendInfo`
/// (`J3DTevs.cpp:308`), which blends with the source alpha.
fn material_blend(
    data: &[u8],
    start: usize,
    end: usize,
    init: usize,
    blend_table: u32,
) -> Result<u8, BdlError> {
    if blend_table == 0 {
        return Ok(GX_BM_BLEND);
    }
    let index = usize::from(read_u16(data, at(init, MATERIAL_BLEND_IDX)?)?);
    if index == usize::from(u16::MAX) {
        return Ok(GX_BM_BLEND);
    }
    let table = at(start, blend_table as usize)?;
    let info = at(table, index * BLEND_STRIDE)?;
    if at(info, BLEND_STRIDE)? > end {
        return Err(BdlError::Block);
    }
    Ok(*data.get(at(info, 0)?).ok_or(BdlError::Truncated)?)
}

fn read_material_names(
    data: &[u8],
    start: usize,
    end: usize,
    table: usize,
    count: usize,
) -> Result<Vec<String>, BdlError> {
    let base = at(start, table)?;
    if at(base, 4)? > end {
        return Err(BdlError::Block);
    }
    if usize::from(read_u16(data, base)?) < count {
        return Err(BdlError::Block);
    }
    if at(base, 4 + count * 4)? > end {
        return Err(BdlError::Block);
    }
    let mut names = Vec::with_capacity(count);
    for material in 0..count {
        let offset = usize::from(read_u16(data, at(base, 4 + material * 4 + 2)?)?);
        let string = at(base, offset)?;
        if string >= end {
            return Err(BdlError::Block);
        }
        let bytes = data.get(string..end).ok_or(BdlError::Truncated)?;
        let length = bytes
            .iter()
            .position(|&byte| byte == 0)
            .ok_or(BdlError::Block)?;
        let name = std::str::from_utf8(&bytes[..length]).map_err(|_| BdlError::Block)?;
        names.push(name.to_owned());
    }
    Ok(names)
}

fn block_byte(data: &[u8], base: usize, offset: usize, end: usize) -> Result<u8, BdlError> {
    let position = at(base, offset)?;
    if position >= end {
        return Err(BdlError::Block);
    }
    data.get(position).copied().ok_or(BdlError::Truncated)
}

fn material_coord(
    data: &[u8],
    start: usize,
    end: usize,
    init: usize,
    tex_gen_num_table: u32,
    tex_coord_table: u32,
    tev_order_table: u32,
    tev_stage_table: u32,
    tex_no_count: usize,
) -> Result<(Option<u8>, [Option<u8>; TEX_COORDS]), BdlError> {
    if tex_gen_num_table == 0
        || tex_coord_table == 0
        || tev_order_table == 0
        || tev_stage_table == 0
    {
        return Ok((None, [None; TEX_COORDS]));
    }
    let tex_gen_num_index = usize::from(block_byte(data, init, MATERIAL_TEX_GEN_NUM, end)?);
    let tex_gen_num_table_at = at(start, tex_gen_num_table as usize)?;
    let tex_gen_num = block_byte(data, tex_gen_num_table_at, tex_gen_num_index, end)?;
    if tex_gen_num > TEX_GEN_MAX {
        return Err(BdlError::Descriptor);
    }
    let stage_num_index = usize::from(block_byte(data, init, MATERIAL_TEV_STAGE_NUM, end)?);
    let stage_num_table_at = at(start, tev_stage_table as usize)?;
    let stage_num = block_byte(data, stage_num_table_at, stage_num_index, end)?;
    if stage_num > TEV_STAGE_MAX {
        return Err(BdlError::Descriptor);
    }
    // `J3DMaterialFactory::countStages` (`J3DMaterialFactory.cpp:87-107`): the material's stage
    // count is the larger of its own stage count and the number of texture units it names.
    let stage_count = usize::from(stage_num)
        .max(tex_no_count)
        .min(TEV_STAGE_MAX as usize);
    let tex_gen = material_tex_gen(data, start, end, init, tex_gen_num, tex_coord_table)?;
    let tev_order_table_at = at(start, tev_order_table as usize)?;
    let mut coord = None;
    for stage in 0..stage_count {
        if at(init, MATERIAL_TEV_ORDER_IDX + stage * 2 + 2)? > end {
            return Err(BdlError::Block);
        }
        let order_index = usize::from(read_u16(
            data,
            at(init, MATERIAL_TEV_ORDER_IDX + stage * 2)?,
        )?);
        // `J3DMaterialFactory::newTevOrder` (`J3DMaterialFactory.cpp:518-524`): a stage that names
        // no order gets the default one, whose texture map is `GX_TEXMAP_NULL`
        // (`j3dDefaultTevOrderInfoNull`, `J3DTevs.cpp:301`), so it samples nothing.
        if order_index == usize::from(u16::MAX) {
            continue;
        }
        let order = at(tev_order_table_at, order_index * TEV_ORDER_STRIDE)?;
        if at(order, TEV_ORDER_STRIDE)? > end {
            return Err(BdlError::Block);
        }
        if block_byte(data, order, 1, end)? != 0 {
            continue;
        }
        let slot = block_byte(data, order, 0, end)?;
        if usize::from(slot) >= usize::from(tex_gen_num) {
            return Err(BdlError::Descriptor);
        }
        coord = Some(slot);
        break;
    }
    Ok((coord, tex_gen))
}

/// `J3DMaterialFactory::newTexCoord` for the material's own texgen count (`:482-488`,
/// `countTexGens` `:80-85`): each coord's `mTexCoordIdx` entry indexes the material's texture
/// coordinate table, whose matrix byte is the `GX_TEXMTX*` the coord reads. A coord the material
/// does not carry, an `0xFFFF` entry and a matrix that is not a `GX_TEXMTX*` (the `GX_IDENTITY`
/// park) all answer `None`.
fn material_tex_gen(
    data: &[u8],
    start: usize,
    end: usize,
    init: usize,
    tex_gen_num: u8,
    tex_coord_table: u32,
) -> Result<[Option<u8>; TEX_COORDS], BdlError> {
    let mut tex_gen = [None; TEX_COORDS];
    let info_table_at = at(start, tex_coord_table as usize)?;
    for coord in 0..usize::from(tex_gen_num).min(TEX_COORDS) {
        if at(init, MATERIAL_TEX_COORD_IDX + coord * 2 + 2)? > end {
            return Err(BdlError::Block);
        }
        let info_index = usize::from(read_u16(
            data,
            at(init, MATERIAL_TEX_COORD_IDX + coord * 2)?,
        )?);
        if info_index == usize::from(u16::MAX) {
            continue;
        }
        let info = at(info_table_at, info_index * TEX_COORD_STRIDE)?;
        if at(info, TEX_COORD_STRIDE)? > end {
            return Err(BdlError::Block);
        }
        let matrix = block_byte(data, info, 2, end)?;
        tex_gen[coord] = match matrix.checked_sub(GX_TEXMTX0) {
            Some(offset) if matrix < GX_IDENTITY && offset % 3 == 0 => Some((offset / 3) as u8),
            _ => None,
        };
    }
    Ok(tex_gen)
}

fn material_anim(
    animation: &crate::j3d::btk::TextureAnimation,
    binding: &MaterialBinding,
) -> Option<AnimBinding> {
    let track = binding.animation_track(animation)?;
    Some(AnimBinding { set: 0, track })
}

/// `J3DMaterialFactory::newTevBlock` (`J3DMaterialFactory.cpp:155-262`): the
/// material's TEV program as the blitting-processor words a
/// [`crate::gx_decode::BpState`] reads. The init indices select stage, order
/// and colour entries, and each entry is packed exactly the way
/// `J3DTevStage::load` (`J3DTevs.h:107-115`) packs its BP command:
/// `op << 16 | ab << 8 | cd` for colour, `op << 16 | ab << 8 | swap` for alpha.
#[allow(clippy::too_many_arguments)]
fn material_shading_model(
    data: &[u8],
    start: usize,
    end: usize,
    init: usize,
    stage_num_table: u32,
    stage_info_table: u32,
    order_table: u32,
    color_table: u32,
    kcolor_table: u32,
) -> Option<repame_view3d::ShadingModel> {
    if stage_num_table == 0 || stage_info_table == 0 || order_table == 0 {
        return None;
    }
    let stage_num_index = block_byte(data, init, MATERIAL_TEV_STAGE_NUM, end).ok()?;
    let stage_num_at = at(start, stage_num_table as usize).ok()?;
    let stage_count =
        usize::from(block_byte(data, stage_num_at, usize::from(stage_num_index), end).ok()?);
    if stage_count == 0 || stage_count > usize::from(TEV_STAGE_MAX) {
        return None;
    }
    let stage_info_at = at(start, stage_info_table as usize).ok()?;
    let order_at = at(start, order_table as usize).ok()?;
    let mut words = [0u32; BP_WORDS];

    // `GXSetNumTevStages`: the count lives in GenMode bits 10..=13.
    words[0x00] = ((stage_count as u32 - 1) & 0xF) << 10;

    for stage in 0..stage_count {
        let order_index =
            usize::from(read_u16(data, at(init, MATERIAL_TEV_ORDER_IDX + stage * 2).ok()?).ok()?);
        if order_index != usize::from(u16::MAX) {
            let entry = at(order_at, order_index * TEV_ORDER_STRIDE).ok()?;
            let texmap = u32::from(block_byte(data, entry, 1, end).ok()?);
            let shift = if stage % 2 == 0 { 0 } else { 12 };
            words[0x28 + stage / 2] |= texmap << shift;
        }

        let info_index =
            usize::from(read_u16(data, at(init, MATERIAL_TEV_STAGE_IDX + stage * 2).ok()?).ok()?);
        let info = at(stage_info_at, info_index * TEV_STAGE_INFO).ok()?;
        let field =
            |offset: usize| -> u32 { block_byte(data, info, offset, end).map_or(0, u32::from) };

        let op = field(5);
        let mut color_op = (op & 1) << 2;
        if op <= 1 {
            color_op |= field(6) & 3;
            color_op |= (field(7) & 3) << 4;
        } else {
            color_op |= ((op >> 1) & 3) << 4;
            color_op |= 3;
        }
        color_op |= (field(8) & 1) << 3;
        color_op |= (field(9) & 3) << 6;
        let color_ab = (field(1) << 4) | field(2);
        let color_cd = (field(3) << 4) | field(4);
        words[0xC0 + stage * 2] = color_op << 16 | color_ab << 8 | color_cd;

        let alpha_code = field(14);
        let mut alpha_op = (alpha_code & 1) << 2;
        if alpha_code <= 1 {
            alpha_op |= field(15) & 3;
            alpha_op |= (field(16) & 3) << 4;
        } else {
            alpha_op |= ((alpha_code >> 1) & 3) << 4;
            alpha_op |= 3;
        }
        alpha_op |= (field(17) & 1) << 3;
        alpha_op |= (field(18) & 3) << 6;
        let alpha_ab = (field(10) & 7) << 5 | (field(11) & 7) << 2 | ((field(12) >> 1) & 3);
        let swap = ((field(12) & 1) << 7) | ((field(13) & 7) << 4);
        words[0xC1 + stage * 2] = alpha_op << 16 | alpha_ab << 8 | swap;

        let ksel_word = 0xF6 + stage / 2;
        let (color_shift, alpha_shift) = if stage % 2 == 0 {
            (4u32, 9u32)
        } else {
            (14, 19)
        };
        let color = u32::from(block_byte(data, init, MATERIAL_TEV_KCOLOR_SEL + stage, end).ok()?);
        let alpha = u32::from(block_byte(data, init, MATERIAL_TEV_KALPHA_SEL + stage, end).ok()?);
        words[ksel_word] |= (color & 0xF) << color_shift | (alpha & 0xF) << alpha_shift;
    }

    if color_table != 0 {
        let colors = at(start, color_table as usize).ok()?;
        for reg in 0..4 {
            let index = read_u16(data, at(init, MATERIAL_TEV_COLOR_IDX + reg * 2).ok()?).ok()?;
            if index == u16::MAX {
                continue;
            }
            let entry = at(colors, usize::from(index) * 8).ok()?;
            let value = |offset: usize| -> u32 {
                i16::from_be_bytes([
                    *data.get(entry + offset).unwrap_or(&0),
                    *data.get(entry + offset + 1).unwrap_or(&0),
                ]) as u32
                    & 0x7FF
            };
            let (r, g, b, a) = (value(0), value(2), value(4), value(6));
            words[0xE0 + reg * 2] = r | a << 12;
            words[0xE1 + reg * 2] = b | g << 12;
        }
    }
    if kcolor_table != 0 {
        let colors = at(start, kcolor_table as usize).ok()?;
        for reg in 0..4 {
            let index = read_u16(data, at(init, MATERIAL_TEV_KCOLOR_IDX + reg * 2).ok()?).ok()?;
            if index == u16::MAX {
                continue;
            }
            let entry = at(colors, usize::from(index) * 4).ok()?;
            let value = |offset: usize| -> u32 {
                u32::from(data.get(entry + offset).copied().unwrap_or(0))
            };
            let (r, g, b, a) = (value(0), value(1), value(2), value(3));
            words[0xE0 + reg * 2] = r | a << 12 | (1 << 23);
            words[0xE1 + reg * 2] = b | g << 12;
        }
    }

    crate::gx_decode::BpState::from_words(&words)
        .shading_model()
        .ok()
}

fn read_materials(data: &[u8], blocks: &Blocks) -> Result<Vec<MaterialBinding>, BdlError> {
    let Some((start, end)) = blocks.get(b"MAT3") else {
        return Ok(Vec::new());
    };
    let count = usize::from(read_u16(data, at(start, 8)?)?);
    let init_table = at(start, read_u32(data, at(start, 0x0C)?)? as usize)?;
    let index_table = at(start, read_u32(data, at(start, 0x10)?)? as usize)?;
    let cull_offset = read_u32(data, at(start, 0x1C)?)?;
    let cull_table = if cull_offset == 0 {
        None
    } else {
        Some(at(start, cull_offset as usize)?)
    };
    let texno_table = at(start, read_u32(data, at(start, 0x48)?)? as usize)?;
    let color_chan_num = read_u32(data, at(start, 0x24)?)?;
    let color_chan_info = read_u32(data, at(start, 0x28)?)?;
    let name_table = read_u32(data, at(start, 0x14)?)?;
    let tex_gen_num_table = read_u32(data, at(start, 0x34)?)?;
    let tex_coord_table = read_u32(data, at(start, 0x38)?)?;
    let tev_order_table = read_u32(data, at(start, 0x4C)?)?;
    let tev_color_table = read_u32(data, at(start, 0x50)?)?;
    let tev_kcolor_table = read_u32(data, at(start, 0x54)?)?;
    let tev_stage_table = read_u32(data, at(start, 0x58)?)?;
    let tev_stage_info_table = read_u32(data, at(start, 0x5C)?)?;
    let alpha_comp_table = read_u32(data, at(start, 0x6C)?)?;
    let z_mode_table = read_u32(data, at(start, MATERIAL_Z_MODE_TABLE)?)?;
    let blend_table = read_u32(data, at(start, MATERIAL_BLEND_TABLE)?)?;
    let names = if name_table == 0 {
        Vec::new()
    } else {
        read_material_names(data, start, end, name_table as usize, count)?
    };
    let mut materials = Vec::with_capacity(count);
    for material in 0..count {
        let slot = usize::from(read_u16(data, at(index_table, material * 2)?)?);
        let init = at(init_table, slot * MATERIAL_INIT_STRIDE)?;
        if at(init, MATERIAL_TEX_NO + TEX_UNITS * 2)? > end {
            return Err(BdlError::Block);
        }
        let mut tex_nos = [None; TEX_UNITS];
        for (unit, target) in tex_nos.iter_mut().enumerate() {
            let texno = read_u16(data, at(init, MATERIAL_TEX_NO + unit * 2)?)?;
            if texno == MATERIAL_UNTEXTURED {
                continue;
            }
            let binding = at(texno_table, usize::from(texno) * 2)?;
            if at(binding, 2)? > end {
                return Err(BdlError::Block);
            }
            *target = Some(read_u16(data, binding)?);
        }
        let lit = material_lit(data, start, end, init, color_chan_num, color_chan_info)?;
        let cull_index = block_byte(data, init, 1, end)?;
        let cull = match cull_table {
            Some(table) if cull_index != 0xFF => {
                block_byte(data, table, usize::from(cull_index), end)?
            }
            _ => 0xFF,
        };
        let alpha_test = material_alpha_test(data, start, end, init, alpha_comp_table)?;
        let (z_compare, z_update) = material_z_mode(data, start, end, init, z_mode_table)?;
        let blend = material_blend(data, start, end, init, blend_table)?;
        let tex_no_count = tex_nos.iter().filter(|unit| unit.is_some()).count();
        let (coord, tex_gen) = material_coord(
            data,
            start,
            end,
            init,
            tex_gen_num_table,
            tex_coord_table,
            tev_order_table,
            tev_stage_table,
            tex_no_count,
        )?;
        let model = material_shading_model(
            data,
            start,
            end,
            init,
            tev_stage_table,
            tev_stage_info_table,
            tev_order_table,
            tev_color_table,
            tev_kcolor_table,
        );
        materials.push(MaterialBinding {
            tex_nos,
            lit,
            name: names.get(material).cloned(),
            coord,
            tex_gen,
            cull,
            alpha_test,
            z_compare,
            z_update,
            blend,
            model,
        });
    }
    Ok(materials)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wrap {
    Clamp,
    Repeat,
    Mirror,
}

struct NativeTexture {
    width: usize,
    height: usize,
    wrap_s: Wrap,
    wrap_t: Wrap,
    rgba: Vec<u8>,
}

fn read_wrap(value: u8) -> Result<Wrap, BdlError> {
    match value {
        WRAP_CLAMP => Ok(Wrap::Clamp),
        WRAP_REPEAT => Ok(Wrap::Repeat),
        WRAP_MIRROR => Ok(Wrap::Mirror),
        _ => Err(BdlError::Texture),
    }
}

fn texture_size(format: u8, width: usize, height: usize) -> Result<usize, BdlError> {
    if width == 0 || height == 0 {
        return Err(BdlError::Texture);
    }
    crate::assets::gc_texture_bytes(format, width, height).ok_or(BdlError::Texture)
}

fn texture_palette(data: &[u8], entry: usize) -> Result<Vec<[u8; 4]>, BdlError> {
    let tlut_format = *data
        .get(entry + TLUT_FORMAT_OFFSET)
        .ok_or(BdlError::Truncated)?;
    let count = usize::from(read_u16(data, at(entry, TLUT_COUNT_OFFSET)?)?);
    let offset = read_u32(data, at(entry, TLUT_PALETTE_OFFSET)?)? as usize;
    if count == 0 || offset == 0 {
        return Ok(Vec::new());
    }
    let base = at(entry, offset)?;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let at_index = at(base, index * 2)?;
        if at_index + 2 > data.len() {
            return Err(BdlError::Truncated);
        }
        let texel = u16::from_be_bytes([data[at_index], data[at_index + 1]]);
        out.push(match tlut_format {
            TLUT_IA8 => {
                let intensity = (texel >> 8) as u8;
                [intensity, intensity, intensity, texel as u8]
            }
            TLUT_RGB565 => crate::assets::rgb565_to_rgba(texel),
            _ => crate::assets::rgb5a3_to_rgba(texel),
        });
    }
    Ok(out)
}

fn read_textures(
    data: &[u8],
    blocks: &Blocks,
) -> Result<(Vec<NativeTexture>, Vec<String>), BdlError> {
    let Some((start, end)) = blocks.get(b"TEX1") else {
        return Ok((Vec::new(), Vec::new()));
    };
    let count = usize::from(read_u16(data, at(start, 8)?)?);
    let entries = at(start, read_u32(data, at(start, 0x0C)?)? as usize)?;
    let name_table = read_u32(data, at(start, 0x10)?)?;
    let names = if name_table == 0 {
        Vec::new()
    } else {
        read_material_names(data, start, end, name_table as usize, count)?
    };
    let mut textures = Vec::with_capacity(count);
    for index in 0..count {
        let entry = at(entries, index * TEXTURE_STRIDE)?;
        if at(entry, TEXTURE_STRIDE)? > end {
            return Err(BdlError::Block);
        }
        let format = *data.get(entry).ok_or(BdlError::Truncated)?;
        let width = usize::from(read_u16(data, at(entry, 2)?)?);
        let height = usize::from(read_u16(data, at(entry, 4)?)?);
        let wrap_s = read_wrap(*data.get(at(entry, 6)?).ok_or(BdlError::Truncated)?)?;
        let wrap_t = read_wrap(*data.get(at(entry, 7)?).ok_or(BdlError::Truncated)?)?;
        let image = read_u32(data, at(entry, TEXTURE_IMAGE_OFFSET)?)?;
        let size = texture_size(format, width, height)?;
        let image_at = at(
            entry,
            if image == 0 {
                TEXTURE_STRIDE
            } else {
                image as usize
            },
        )?;
        let image_end = at(image_at, size)?;
        if image_end > data.len() {
            return Err(BdlError::Truncated);
        }
        if image_end > end {
            return Err(BdlError::Block);
        }
        let palette = texture_palette(data, entry)?;
        textures.push(NativeTexture {
            width,
            height,
            wrap_s,
            wrap_t,
            rgba: decode_texture(format, width, height, &data[image_at..image_end], &palette)?,
        });
    }
    Ok((textures, names))
}

fn decode_texture(
    format: u8,
    width: usize,
    height: usize,
    source: &[u8],
    palette: &[[u8; 4]],
) -> Result<Vec<u8>, BdlError> {
    crate::assets::gc_texture_to_rgba(format, width, height, source, palette)
        .ok_or(BdlError::Texture)
}

fn wrap_index(index: i64, dim: i64, wrap: Wrap) -> i64 {
    match wrap {
        Wrap::Repeat => index.rem_euclid(dim),
        Wrap::Clamp => index.clamp(0, dim - 1),
        Wrap::Mirror => {
            let period = dim * 2;
            let wrapped = index.rem_euclid(period);
            if wrapped >= dim {
                period - 1 - wrapped
            } else {
                wrapped
            }
        }
    }
}

fn axis_samples(lo: f32, hi: f32, footprint: f32, dim: usize, wrap: Wrap) -> Vec<i64> {
    let dim_i = dim as i64;
    if footprint <= 1.0 {
        let center = (lo + hi) * 0.5;
        return vec![wrap_index(
            (center * dim as f32).floor() as i64,
            dim_i,
            wrap,
        )];
    }
    let start = (lo * dim as f32).floor() as i64;
    let stop = (hi * dim as f32).ceil() as i64;
    let count = (stop - start).max(1);
    let stride = ((count + BOX_SAMPLES as i64 - 1) / BOX_SAMPLES as i64).max(1);
    let mut samples = Vec::new();
    for step in 0..BOX_SAMPLES as i64 {
        let index = start + step * stride;
        if index >= stop {
            break;
        }
        samples.push(wrap_index(index, dim_i, wrap));
    }
    if samples.is_empty() {
        samples.push(wrap_index(start, dim_i, wrap));
    }
    samples
}

fn span_scale(span: f32) -> f32 {
    if span > 0.0 {
        1.0 / span
    } else {
        f32::INFINITY
    }
}

fn bake_textures(mesh: &mut RoomMesh, native: &[NativeTexture]) {
    let mut ranges = vec![[f32::MAX, f32::MIN, f32::MAX, f32::MIN]; native.len()];
    for group in &mesh.groups {
        let Some(page) = group.texture_page else {
            continue;
        };
        let range = &mut ranges[page as usize];
        for uv in &group.uvs {
            range[0] = range[0].min(uv[0]);
            range[1] = range[1].max(uv[0]);
            range[2] = range[2].min(uv[1]);
            range[3] = range[3].max(uv[1]);
        }
    }
    let layer = LAYER_SIZE as f32;
    let mut textures = Vec::with_capacity(native.len());
    let mut placements = Vec::with_capacity(native.len());
    for (index, texture) in native.iter().enumerate() {
        let range = ranges[index];
        let (u0, u1, v0, v1) = if range[0] <= range[1] && range[2] <= range[3] {
            (range[0], range[1], range[2], range[3])
        } else {
            (0.0, 1.0, 0.0, 1.0)
        };
        let scale_u = ((texture.width as f32) / layer).min(span_scale(u1 - u0));
        let scale_v = ((texture.height as f32) / layer).min(span_scale(v1 - v0));
        let tile_u = scale_u * layer;
        let tile_v = scale_v * layer;
        let width = (((u1 - u0) * tile_u).ceil() as u32 + 1)
            .min(LAYER_SIZE)
            .max(1);
        let height = (((v1 - v0) * tile_v).ceil() as u32 + 1)
            .min(LAYER_SIZE)
            .max(1);
        textures.push(RoomTexture {
            width,
            height,
            rgba: bake_pixels(texture, u0, v0, tile_u, tile_v, width, height),
        });
        placements.push([scale_u, scale_v, u0, v0]);
    }
    for group in &mut mesh.groups {
        let Some(page) = group.texture_page else {
            continue;
        };
        let placement = placements[page as usize];
        for uv in &mut group.uvs {
            uv[0] = (uv[0] - placement[2]) * placement[0];
            uv[1] = (uv[1] - placement[3]) * placement[1];
        }
    }
    mesh.textures = textures;
    mesh.uv_placements = placements;
}

fn bake_pixels(
    texture: &NativeTexture,
    u0: f32,
    v0: f32,
    tile_u: f32,
    tile_v: f32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let mut rgba = vec![0_u8; width as usize * height as usize * 4];
    let footprint_u = texture.width as f32 / tile_u;
    let footprint_v = texture.height as f32 / tile_v;
    for y in 0..height {
        let lo = v0 + y as f32 / tile_v;
        let hi = v0 + (y + 1) as f32 / tile_v;
        let rows = axis_samples(lo, hi, footprint_v, texture.height, texture.wrap_t);
        for x in 0..width {
            let lo = u0 + x as f32 / tile_u;
            let hi = u0 + (x + 1) as f32 / tile_u;
            let columns = axis_samples(lo, hi, footprint_u, texture.width, texture.wrap_s);
            let mut sum = [0_u32; 4];
            for &row in &rows {
                for &column in &columns {
                    let at = (row as usize * texture.width + column as usize) * 4;
                    for channel in 0..4 {
                        sum[channel] += u32::from(texture.rgba[at + channel]);
                    }
                }
            }
            let samples = (rows.len() * columns.len()) as u32;
            let at = (y as usize * width as usize + x as usize) * 4;
            for channel in 0..4 {
                rgba[at + channel] = ((sum[channel] + samples / 2) / samples) as u8;
            }
        }
    }
    rgba
}

struct ShapeContext<'a> {
    data: &'a [u8],
    vertices: &'a VertexArrays,
    origin: [f32; 2],
    sin: f32,
    cos: f32,
    animation: Option<&'a crate::j3d::btk::TextureAnimation>,
}

struct PrimitiveLayout {
    attributes: Vec<u32>,
    widths: Vec<usize>,
    stride: usize,
    position_field: usize,
    normal_field: Option<usize>,
    color_field: Option<usize>,
    texcoord_field: Option<usize>,
    matrix_field: Option<usize>,
}

fn descriptor_width(kind: u32) -> Result<usize, BdlError> {
    usize::try_from(kind)
        .ok()
        .and_then(|kind| DESCRIPTOR_WIDTHS.get(kind).copied())
        .ok_or(BdlError::Descriptor)
}

impl PrimitiveLayout {
    fn parse(data: &[u8], table: usize, offset: usize) -> Result<Self, BdlError> {
        let mut attributes = Vec::new();
        let mut widths = Vec::new();
        let mut cursor = at(table, offset)?;
        loop {
            let attribute = read_u32(data, cursor)?;
            let kind = read_u32(data, at(cursor, 4)?)?;
            cursor += DESCRIPTOR_STRIDE;
            if attribute == ATTRIBUTE_TERM {
                break;
            }
            widths.push(descriptor_width(kind)?);
            attributes.push(attribute);
        }
        let stride = widths.iter().sum();
        let find = |wanted: u32| attributes.iter().position(|&a| a == wanted);
        let position_field = find(ATTRIBUTE_POSITION).ok_or(BdlError::Descriptor)?;
        let normal_field = find(ATTRIBUTE_NORMAL);
        let color_field = find(ATTRIBUTE_COLOR0);
        let texcoord_field = find(ATTRIBUTE_TEX0);
        let matrix_field = find(ATTRIBUTE_MATRIX);
        Ok(Self {
            attributes,
            widths,
            stride,
            position_field,
            normal_field,
            color_field,
            texcoord_field,
            matrix_field,
        })
    }

    fn field_at(&self, field: usize, record: &[u8]) -> Result<usize, BdlError> {
        let start = self.widths[..field].iter().sum::<usize>();
        match self.widths[field] {
            0 => Ok(0),
            1 => Ok(usize::from(*record.get(start).ok_or(BdlError::Truncated)?)),
            _ => Ok(usize::from(read_u16(record, start)?)),
        }
    }
}

fn read_shapes(
    context: &ShapeContext<'_>,
    blocks: &Blocks,
    joint_matrices: &[Mat4],
    inverse_bind: &[Mat4],
    draw_joints: &[DrawBinding],
    envelopes: &[SkinBinding],
    material_nodes: &[(u16, Option<u16>)],
    materials: &[MaterialBinding],
    texture_count: usize,
    mesh: &mut RoomMesh,
) -> Result<(), BdlError> {
    let (shape_start, _) = blocks.find(b"SHP1")?;
    let data = context.data;
    let shape_count = usize::from(read_u16(data, shape_start + 8)?);
    let init_table = at(
        shape_start,
        read_u32(data, at(shape_start, 0x0C)?)? as usize,
    )?;
    let index_table = at(
        shape_start,
        read_u32(data, at(shape_start, 0x10)?)? as usize,
    )?;
    let descriptor_table = at(
        shape_start,
        read_u32(data, at(shape_start, 0x18)?)? as usize,
    )?;
    let mtx_table = at(
        shape_start,
        read_u32(data, at(shape_start, SHAPE_INDEX_TABLE)?)? as usize,
    )?;
    let display_table = at(
        shape_start,
        read_u32(data, at(shape_start, 0x20)?)? as usize,
    )?;
    let matrix_table = at(
        shape_start,
        read_u32(data, at(shape_start, 0x24)?)? as usize,
    )?;
    let draw_table = at(
        shape_start,
        read_u32(data, at(shape_start, 0x28)?)? as usize,
    )?;
    let mut shape_materials = vec![None; shape_count];
    for &(shape, material) in material_nodes {
        let slot = usize::from(shape);
        if slot >= shape_count || shape_materials[slot].is_some() {
            return Err(BdlError::Hierarchy);
        }
        shape_materials[slot] = material;
    }
    let mut slots: Vec<Option<SkinBinding>> = Vec::new();

    for shape in 0..shape_count {
        let slot = usize::from(read_u16(data, at(index_table, shape * 2)?)?);
        let init = at(init_table, slot * SHAPE_INIT_STRIDE)?;
        let matrix_type = *data.get(init).ok_or(BdlError::Truncated)?;
        if matrix_type != SHAPE_MATRIX_DIRECT && matrix_type != SHAPE_MATRIX_MULTI {
            return Err(BdlError::Shape);
        }
        let group_count = usize::from(read_u16(data, at(init, 2)?)?);
        let descriptor_offset = usize::from(read_u16(data, at(init, 4)?)?);
        let matrix_slot = usize::from(read_u16(data, at(init, 6)?)?);
        let draw_slot = usize::from(read_u16(data, at(init, 8)?)?);

        let layout = PrimitiveLayout::parse(data, descriptor_table, descriptor_offset)?;
        let texcoord_field = layout.texcoord_field;
        let (lit, cull, alpha_test, z_compare, z_update, blend) = match shape_materials[shape] {
            Some(index) if !materials.is_empty() => {
                let material = materials.get(usize::from(index)).ok_or(BdlError::Range)?;
                (
                    material.lit,
                    Some(material.cull),
                    material.alpha_test,
                    material.z_compare,
                    material.z_update,
                    material.blend,
                )
            }
            _ => (false, None, None, true, true, GX_BM_NONE),
        };
        let mut texture_page = if materials.is_empty() || texture_count == 0 {
            None
        } else {
            match shape_materials[shape] {
                Some(index) => {
                    let binding = materials.get(usize::from(index)).ok_or(BdlError::Range)?;
                    match binding.page() {
                        Some(texture) => {
                            if usize::from(texture) >= texture_count {
                                return Err(BdlError::Range);
                            }
                            Some(u32::from(texture))
                        }
                        None => None,
                    }
                }
                None => None,
            }
        };
        if texture_page.is_some()
            && (texcoord_field.is_none() || context.vertices.texcoord_count == 0)
        {
            texture_page = None;
        }
        let textured = texture_page.is_some();
        let anim = match (texture_page, context.animation, shape_materials[shape]) {
            (Some(_), Some(animation), Some(index)) if !materials.is_empty() => {
                let binding = materials.get(usize::from(index)).ok_or(BdlError::Range)?;
                material_anim(animation, binding)
            }
            _ => None,
        };
        let mut group = RoomGroup {
            texture_page,
            lit,
            cull,
            alpha_test,
            z_compare,
            z_update,
            blend,
            anim,
            material: shape_materials[shape],
            ..RoomGroup::default()
        };

        for subgroup in 0..group_count {
            let matrix = at(matrix_table, (matrix_slot + subgroup) * SHAPE_GROUP_STRIDE)?;
            let draw_matrix = usize::from(read_u16(data, matrix)?);
            let (bind, bindings) = match layout.matrix_field {
                Some(_) => {
                    let count = usize::from(read_u16(data, at(matrix, SHAPE_INIT_MATRIX_SLOTS)?)?);
                    // `mFirstUseMtxIndex` indexes the `mpMtxTable` **u16** array
                    // (`J3DShapeFactory.cpp:105`, `&mpMtxTable[mtxInitData.mFirstUseMtxIndex]`),
                    // so its byte offset is twice the stored value.
                    let first =
                        usize::try_from(read_u32(data, at(matrix, SHAPE_INIT_MATRIX_FIRST)?)?)
                            .ok()
                            .and_then(|first| first.checked_mul(2))
                            .ok_or(BdlError::Range)?;
                    if slots.len() < count {
                        slots.resize(count, None);
                    }
                    let mut resolved = Vec::with_capacity(count);
                    for slot in 0..count {
                        let entry = read_u16(data, at(mtx_table, first + slot * 2)?)?;
                        let binding = if entry == MATRIX_UNSET {
                            slots[slot].ok_or(BdlError::Shape)?
                        } else {
                            let binding = skin_binding(
                                entry,
                                draw_joints,
                                envelopes,
                                joint_matrices,
                                inverse_bind,
                            )?;
                            slots[slot] = Some(binding);
                            binding
                        };
                        resolved.push(binding);
                    }
                    // A skinned shape's vertices are in model space, except for the ones a
                    // whole-joint draw matrix places, which the vertex's own bind world moves.
                    (Mat4::IDENTITY, resolved)
                }
                None => {
                    let entry = *draw_joints.get(draw_matrix).ok_or(BdlError::Range)?;
                    if entry.blended {
                        return Err(BdlError::Envelope);
                    }
                    let joint = usize::from(entry.target);
                    if joint >= joint_matrices.len() {
                        return Err(BdlError::Range);
                    }
                    group.direct_joint = Some(u16::try_from(joint).map_err(|_| BdlError::Range)?);
                    // `J3DShapeMtx` (`J3DShapeFactory.cpp:115-121`) gives the shape one draw
                    // matrix, and the draw matrix of a whole-joint entry is the joint's own
                    // world matrix (`J3DModel::setAnmMtx`, `J3DModel.cpp:84`), so the shape's
                    // vertices are in that joint's space and its bind world places them.
                    (joint_matrices[joint], Vec::new())
                }
            };
            let draw = at(draw_table, (draw_slot + subgroup) * SHAPE_GROUP_STRIDE)?;
            let display_size = read_u32(data, draw)? as usize;
            let display_start = at(display_table, read_u32(data, at(draw, 4)?)? as usize)?;
            let display_end = display_start
                .checked_add(display_size)
                .ok_or(BdlError::Truncated)?;
            let display = data
                .get(display_start..display_end)
                .ok_or(BdlError::Truncated)?;
            decode_display_list(
                context, display, &layout, &bindings, textured, bind, &mut group,
            )?;
        }
        mesh.groups.push(group);
    }
    Ok(())
}

fn emit(group: &mut RoomGroup, base: u32, a: usize, b: usize, c: usize) {
    group
        .indices
        .extend([base + a as u32, base + c as u32, base + b as u32]);
}

fn normalize(vector: [f32; 3]) -> [f32; 3] {
    let length_squared = vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2];
    if length_squared <= 0.0 {
        return vector;
    }
    let inverse = length_squared.sqrt().recip();
    [
        vector[0] * inverse,
        vector[1] * inverse,
        vector[2] * inverse,
    ]
}

fn decode_display_list(
    context: &ShapeContext<'_>,
    display: &[u8],
    layout: &PrimitiveLayout,
    bindings: &[SkinBinding],
    textured: bool,
    bind: Mat4,
    group: &mut RoomGroup,
) -> Result<(), BdlError> {
    let data = context.data;
    let stride = layout.stride;
    let mut cursor = 0_usize;
    while cursor < display.len() {
        let command = display[cursor];
        if command == COMMAND_NOP {
            cursor += 1;
            continue;
        }
        let count = match command {
            COMMAND_QUADS | COMMAND_TRIANGLES | COMMAND_STRIP | COMMAND_FAN | COMMAND_LINES
            | COMMAND_LINE_STRIP | COMMAND_POINTS => {
                let bytes = display
                    .get(cursor + 1..cursor + 3)
                    .ok_or(BdlError::Truncated)?;
                cursor += 3;
                usize::from(u16::from_be_bytes([bytes[0], bytes[1]]))
            }
            _ => return Err(BdlError::Command),
        };
        if command == COMMAND_QUADS && count % 4 != 0 {
            return Err(BdlError::Command);
        }
        if command == COMMAND_TRIANGLES && count % 3 != 0 {
            return Err(BdlError::Command);
        }
        let indexed = !matches!(command, COMMAND_LINES | COMMAND_LINE_STRIP | COMMAND_POINTS);
        let base = group.positions.len() as u32;
        for _ in 0..count {
            let bytes = display
                .get(cursor..cursor + stride)
                .ok_or(BdlError::Truncated)?;
            cursor += stride;
            let mut position_index = None;
            let mut normal_index = None;
            let mut color_index = None;
            let mut texcoord_index = None;
            let mut binding = SkinBinding::default();
            for field in 0..layout.attributes.len() {
                let index = layout.field_at(field, bytes)?;
                if field == layout.position_field {
                    position_index = Some(index);
                }
                if layout.normal_field == Some(field) {
                    normal_index = Some(index);
                }
                if layout.color_field == Some(field) {
                    color_index = Some(index);
                }
                if layout.texcoord_field == Some(field) {
                    texcoord_index = Some(index);
                }
                if layout.matrix_field == Some(field) {
                    binding = *bindings
                        .get(index / MATRIX_INDEX_DIVISOR as usize)
                        .ok_or(BdlError::Range)?;
                }
            }
            let position_index = position_index.ok_or(BdlError::Descriptor)?;
            if position_index >= context.vertices.position_count {
                return Err(BdlError::Range);
            }
            let color_index = match layout.color_field {
                Some(_) => {
                    let index = color_index.ok_or(BdlError::Descriptor)?;
                    if index >= context.vertices.color_count {
                        return Err(BdlError::Range);
                    }
                    Some(index)
                }
                None => None,
            };
            let uv = if textured {
                let index = texcoord_index.ok_or(BdlError::Descriptor)?;
                if index >= context.vertices.texcoord_count {
                    return Err(BdlError::Range);
                }
                let texcoord_at = context.vertices.texcoord_at + index * TEXCOORD_STRIDE;
                let scale = 1.0 / ((1_u32 << context.vertices.texcoord_frac) as f32);
                Some([
                    f32::from(read_i16(data, texcoord_at)?) * scale,
                    f32::from(read_i16(data, at(texcoord_at, TEXCOORD_STRIDE - 2)?)?) * scale,
                ])
            } else {
                None
            };
            if !indexed {
                continue;
            }
            let position_at = context.vertices.position_at + position_index * POSITION_STRIDE;
            let local = [
                read_f32(data, position_at)?,
                read_f32(data, position_at + 4)?,
                read_f32(data, position_at + 8)?,
            ];
            // The draw matrix of a whole-joint entry is the joint's own world matrix
            // (`J3DShapeMtxConcatView::load`, `J3DShapeMtx.cpp:141-148`), so the vertex leaves
            // the joint's space through that matrix: the shape's own bind for a shape that hangs
            // off one joint, the joint's bind world for a whole-joint draw matrix inside a
            // skinned shape.
            let mut placed = glam::Vec3::from(local);
            let mut normal_matrix = bind;
            if let Some(joint_bind) = binding.bind {
                placed = joint_bind.transform_point3(placed);
                normal_matrix = bind * joint_bind;
            }
            let placed = bind.transform_point3(placed);
            let lx = placed.x;
            let ly = placed.y;
            let lz = placed.z;
            group.positions.push([
                lx * context.cos + lz * context.sin + context.origin[0],
                ly,
                -lx * context.sin + lz * context.cos + context.origin[1],
            ]);
            group.colors.push(match color_index {
                Some(index) => {
                    let color_at = context.vertices.color_at + index * COLOR_STRIDE;
                    let bytes = data
                        .get(color_at..color_at + 3)
                        .ok_or(BdlError::Truncated)?;
                    [
                        srgb_linear(f32::from(bytes[0]) / 255.0),
                        srgb_linear(f32::from(bytes[1]) / 255.0),
                        srgb_linear(f32::from(bytes[2]) / 255.0),
                    ]
                }
                None => WHITE,
            });
            group.alphas.push(match color_index {
                Some(index) => {
                    let color_at = context.vertices.color_at + index * COLOR_STRIDE;
                    let alpha = data.get(color_at + 3).ok_or(BdlError::Truncated)?;
                    f32::from(*alpha) / 255.0
                }
                None => 1.0,
            });
            if layout.matrix_field.is_some() {
                group.joint_indices.push(binding.indices);
                group.joint_weights.push(binding.weights);
            }
            if layout.normal_field.is_some() {
                let index = normal_index.ok_or(BdlError::Descriptor)?;
                if index >= context.vertices.normal_count {
                    return Err(BdlError::Range);
                }
                let normal_at = context.vertices.normal_at + index * context.vertices.normal_stride;
                let normal = if context.vertices.normal_stride == NORMAL_STRIDE_F32 {
                    [
                        read_f32(data, normal_at)?,
                        read_f32(data, normal_at + 4)?,
                        read_f32(data, normal_at + 8)?,
                    ]
                } else {
                    let scale = 1.0 / ((1_u32 << context.vertices.normal_frac) as f32);
                    [
                        f32::from(read_i16(data, normal_at)?) * scale,
                        f32::from(read_i16(data, normal_at + 2)?) * scale,
                        f32::from(read_i16(data, normal_at + 4)?) * scale,
                    ]
                };
                // The normal matrix is the draw matrix's own 3x3 when the joint scales, and
                // its inverse transpose otherwise (`J3DShapeMtx::loadNrmMtx`,
                // `J3DShapeMtx.cpp:151-174`); the two agree on a rotation-only bind.
                let normal = normal_matrix.transform_vector3(glam::Vec3::from(normal));
                group.normals.push(normalize([
                    normal.x * context.cos + normal.z * context.sin,
                    normal.y,
                    -normal.x * context.sin + normal.z * context.cos,
                ]));
            }
            if let Some(uv) = uv {
                group.uvs.push(uv);
            }
        }
        if !indexed {
            continue;
        }
        match command {
            COMMAND_QUADS => {
                for vertex in (0..count).step_by(4) {
                    emit(group, base, vertex, vertex + 1, vertex + 2);
                    emit(group, base, vertex, vertex + 2, vertex + 3);
                }
            }
            COMMAND_TRIANGLES => {
                for vertex in (0..count).step_by(3) {
                    emit(group, base, vertex, vertex + 1, vertex + 2);
                }
            }
            COMMAND_STRIP => {
                for vertex in 0..count.saturating_sub(2) {
                    if vertex % 2 == 0 {
                        emit(group, base, vertex, vertex + 1, vertex + 2);
                    } else {
                        emit(group, base, vertex + 1, vertex, vertex + 2);
                    }
                }
            }
            COMMAND_FAN => {
                for vertex in 1..count.saturating_sub(1) {
                    emit(group, base, 0, vertex, vertex + 1);
                }
            }
            _ => return Err(BdlError::Command),
        }
    }
    Ok(())
}
