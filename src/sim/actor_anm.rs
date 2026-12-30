use bevy_ecs::prelude::*;

use super::anim_clock::Mode;
use super::ba1::Ba1;

/// One actor's animation as the view needs it: which object archive and resource id its own
/// table named, plus where its frame cursor got to. `dNpc_setAnmIDRes` in both trees looks the
/// BCK up in the actor's object archive (`tww/src/d/d_npc.cpp:546-563`,
/// `wwhd/wwhd_src/d/d_npc.cpp:58-69`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActorAnm {
    pub entity: Entity,
    pub archive: &'static str,
    pub bck: i32,
    pub frame: f32,
    pub looping: bool,
}

impl ActorAnm {
    pub fn view(&self) -> crate::view::ActorAnm {
        crate::view::ActorAnm {
            archive: self.archive,
            bck: self.bck,
            frame: self.frame,
            looping: self.looping,
        }
    }
}

#[derive(Resource, Debug, Default)]
pub struct ActorAnms(pub Vec<ActorAnm>);

/// One actor's texture-pattern animation as the view needs it: the pattern's
/// key in [`crate::assets::ActorModel::btps`] and its frame cursor, the
/// counterpart of [`ActorAnm`] for `mBtpAnm.entry(model, frame)`
/// (`tww/src/d/actor/d_a_npc_ls1.cpp:2328`).
#[derive(Resource, Debug, Default)]
pub struct ActorBtps(pub Vec<(Entity, i32, f32)>);

pub const BA_ARCHIVE: &str = "Ba";
pub const CC_ARCHIVE: &str = crate::assets::CC_ARCHIVE;
pub const AM_ARCHIVE: &str = crate::assets::AM_ARCHIVE;
pub const FM_ARCHIVE: &str = crate::assets::FM_ARCHIVE;
pub const AM2_ARCHIVE: &str = crate::assets::AM2_ARCHIVE;
pub const BDK_ARCHIVE: &str = crate::assets::BDK_ARCHIVE;
pub const FGANON_ARCHIVE: &str = crate::assets::FGANON_ARCHIVE;

/// The queue is rebuilt from the actors each tick, the way a frame's presentation list is.
pub fn clear(mut anms: ResMut<ActorAnms>, mut btps: ResMut<ActorBtps>) {
    anms.0.clear();
    btps.0.clear();
}

/// Grandma's cursor is the one non-Link animation already ported from its object archive:
/// `morf_frame` is `mpMorf->getFrame()` and `morf` is the `FrameCtrl` `setAnm` initialised
/// (`tww/src/d/actor/d_a_npc_ba1.cpp:280`, `m_Do_ext.cpp:1414-1437`;
/// `wwhd/wwhd_src/d/actor/d_a_npc_ba1.cpp:402-419`).
pub fn ba1(
    grandmas: Query<(Entity, &super::actor::Actor, &Ba1)>,
    demo: Option<Res<super::demo::DemoManager>>,
    mut anms: ResMut<ActorAnms>,
    mut btps: ResMut<ActorBtps>,
) {
    for (entity, actor, grandma) in &grandmas {
        // `daNpc_Ba1_c::demo` reads the demo slot's BCK and frame while a cut
        // drives her (`d_a_npc_ba1.cpp:1783-1816`); `dDemo_setDemoData` resolves
        // it in the room's demo archive when bit 16 is set (`d_demo.cpp:214-222`),
        // and the demo-archive BCKs are loaded onto the Ba body by `load_ba_model`.
        if let Some(demo) = demo.as_deref()
            && actor.demo_actor_id != 0
            && let Some(slot) = demo.actor(actor.demo_actor_id)
            && slot.check(super::demo::ACTOR_ENABLE_ANM) != 0
        {
            let frame = if slot.check(super::demo::ACTOR_ENABLE_ANM_FRAME) != 0 {
                slot.anm_frame()
            } else {
                0.0
            };
            anms.0.push(ActorAnm {
                entity,
                archive: BA_ARCHIVE,
                bck: (slot.anm_id() & 0xFFFF) as i32,
                frame,
                looping: true,
            });
            btps.0.push((entity, (slot.anm_id() & 0xFFFF) as i32, 0.0));
            if std::env::var_os("CS_CAMDBG").is_some() {
                use std::sync::atomic::{AtomicU32, Ordering};
                static LAST: AtomicU32 = AtomicU32::new(0xFFFF_FFFF);
                let id = slot.anm_id();
                if LAST.swap(id, Ordering::Relaxed) != id {
                    eprintln!("[ba1anm] demo publish anm={id:#x} frame={frame}");
                }
            }
            continue;
        }
        if std::env::var_os("CS_CAMDBG").is_some() && actor.demo_actor_id != 0 {
            use std::sync::atomic::{AtomicU64, Ordering};
            static COUNT: AtomicU64 = AtomicU64::new(0);
            if COUNT.fetch_add(1, Ordering::Relaxed) % 600 == 0 {
                eprintln!(
                    "[ba1anm] demo branch skipped demo_id={} kind={} morf_live={} drawn={}",
                    actor.demo_actor_id,
                    grandma.kind,
                    grandma.morf_live,
                    grandma.drawn()
                );
            }
        }
        if !grandma.morf_live || !grandma.drawn() {
            continue;
        }
        let Some(bck) = usize::try_from(grandma.anm_num)
            .ok()
            .and_then(|index| super::ba1::BCK.get(index))
            .copied()
        else {
            continue;
        };
        anms.0.push(ActorAnm {
            entity,
            archive: BA_ARCHIVE,
            bck,
            frame: grandma.morf_frame,
            looping: grandma.morf.attribute() == Mode::Loop,
        });
    }
}

macro_rules! publish_actor {
    ($name:ident, $comp:ty, $archive:expr, $bck:expr, $frame:expr, $looping:expr, $min:expr, $max:expr) => {
        pub fn $name(entities: Query<(Entity, &$comp)>, mut anms: ResMut<ActorAnms>) {
            for (entity, actor) in &entities {
                let bck = ($bck)(actor) as i32;
                if bck < $min || bck > $max {
                    continue;
                }
                anms.0.push(ActorAnm {
                    entity,
                    archive: $archive,
                    bck,
                    frame: ($frame)(actor),
                    looping: ($looping)(actor),
                });
            }
        }
    };
}

use super::anim_clock::ACTOR_EMODE_LOOP;
publish_actor!(
    gohdan,
    super::gohdan::Gohdan,
    "Bst",
    |c: &super::gohdan::Gohdan| c.anm,
    |c: &super::gohdan::Gohdan| c.morph.frame,
    |c: &super::gohdan::Gohdan| c.morph.attribute == ACTOR_EMODE_LOOP,
    0x6,
    0x29
);
publish_actor!(
    gohma,
    super::gohma::Gohma,
    "Btd",
    |c: &super::gohma::Gohma| c.morph_bck,
    |c: &super::gohma::Gohma| c.morph.frame,
    |c: &super::gohma::Gohma| c.morph.attribute == ACTOR_EMODE_LOOP,
    0x8,
    0x39
);
publish_actor!(
    kalle_demos,
    super::kalle_demos::KalleDemos,
    "Bmd",
    |c: &super::kalle_demos::KalleDemos| c.anm,
    |c: &super::kalle_demos::KalleDemos| c.body_morph.frame,
    |c: &super::kalle_demos::KalleDemos| c.body_morph.attribute == ACTOR_EMODE_LOOP,
    0x8,
    0x25
);
publish_actor!(
    kamome2,
    super::kamome2::Kamome2,
    "Kamome",
    |c: &super::kamome2::Kamome2| c.morph.bck as i32,
    |c: &super::kamome2::Kamome2| c.morph.frame,
    |c: &super::kamome2::Kamome2| c.morph.attribute == ACTOR_EMODE_LOOP,
    0xC,
    0x14
);
publish_actor!(
    kamome,
    super::kamome::Kamome,
    "Kamome",
    |c: &super::kamome::Kamome| c.anm_idx,
    |c: &super::kamome::Kamome| c.morph.frame,
    |c: &super::kamome::Kamome| c.morph.attribute == ACTOR_EMODE_LOOP,
    0xC,
    0x14
);
// `setAnm`'s sim index → `dRes_ID_P1_BCK_*` (index 8 aliases C_TALK01)
// (tww/src/d/actor/d_a_npc_p1.cpp:246-318; HD d_a_npc_p1.cpp:189-252).
publish_actor!(
    npc_p1,
    super::npc_p1::NpcP1,
    "P1",
    |c: &super::npc_p1::NpcP1| {
        const IDS: [i32; 17] = [
            0x5E, 0x59, 0x5A, 0x5B, 0x53, 0x51, 0x52, 0x50, 0x51, 0x5F, 0x58, 0x5D, 0x4D, 0x5C,
            0x54, 0x55, 0x57,
        ];
        usize::try_from(c.anm_num)
            .ok()
            .and_then(|i| IDS.get(i))
            .copied()
            .unwrap_or(-1)
    },
    |c: &super::npc_p1::NpcP1| c.morph.frame,
    |c: &super::npc_p1::NpcP1| c.morph.attribute == ACTOR_EMODE_LOOP,
    0x4D,
    0x5F
);
publish_actor!(
    npc_tc,
    super::npc_tc::NpcTc,
    "Tc",
    |c: &super::npc_tc::NpcTc| c.bck_idx as i32,
    |c: &super::npc_tc::NpcTc| c.frame.frame,
    |c: &super::npc_tc::NpcTc| c.frame.attribute == ACTOR_EMODE_LOOP,
    0x6,
    0x16
);
publish_actor!(
    bmdhand,
    super::bmdhand::Bmdhand,
    "Bmdhand",
    |c: &super::bmdhand::Bmdhand| c.anm + 5,
    |c: &super::bmdhand::Bmdhand| c.morph.frame,
    |_c: &super::bmdhand::Bmdhand| false,
    0x5,
    0x6
);
publish_actor!(
    medli,
    super::medli::Medli,
    "Md",
    |c: &super::medli::Medli| c.anm,
    |c: &super::medli::Medli| c.anm_frame,
    |_c: &super::medli::Medli| false,
    0x7,
    0x59
);
/// `l_bck_ix_tbl[mNpcNo][mAnm]`: the captain (slot 0) and crew (slots 1..3) use different
/// `dRes_ID_SV_BCK_*` rows (tww/src/d/actor/d_a_npc_sv.cpp:22-38; HD d_a_npc_sv.cpp:19).
pub fn servant(entities: Query<(Entity, &super::servant::Servant)>, mut anms: ResMut<ActorAnms>) {
    const CAPTAIN: [i32; 6] = [0xC, 0x8, 0x9, 0xA, 0xE, 0x6];
    const CREW: [i32; 6] = [0xD, 0x5, 0xB, 0x4, 0x3, 0x7];
    for (entity, actor) in &entities {
        let row = if actor.slot() == 0 { &CAPTAIN } else { &CREW };
        let Some(&bck) = usize::try_from(actor.anm).ok().and_then(|i| row.get(i)) else {
            continue;
        };
        anms.0.push(ActorAnm {
            entity,
            archive: "Sv",
            bck,
            frame: actor.morph_frame,
            looping: false,
        });
    }
}
publish_actor!(
    npc_p2,
    super::npc_p2::NpcP2,
    "P2",
    |c: &super::npc_p2::NpcP2| c.anm_no,
    |c: &super::npc_p2::NpcP2| c.morph.frame,
    |_c: &super::npc_p2::NpcP2| false,
    0x7,
    0x23
);
publish_actor!(
    zunari,
    super::zunari::Zunari,
    "Rsh",
    |c: &super::zunari::Zunari| c.anm as i32,
    |c: &super::zunari::Zunari| c.anm_frame,
    |_c: &super::zunari::Zunari| false,
    0x14,
    0x1D
);
publish_actor!(
    makar,
    super::makar::Makar,
    "Mk",
    |c: &super::makar::Makar| c.anm as i32,
    |c: &super::makar::Makar| c.anm_frame,
    |_c: &super::makar::Makar| false,
    0x5,
    0x10
);
publish_actor!(
    toripost,
    super::toripost::Toripost,
    "Toripost",
    |c: &super::toripost::Toripost| c.bck_idx as i32,
    |c: &super::toripost::Toripost| c.morf_frame,
    |_c: &super::toripost::Toripost| false,
    0x4,
    0x6
);
// `l_bck_ix_tbl`: sim index → `dRes_ID_BMSW_BCK_BM_*` (the body model)
// (tww/src/d/actor/d_a_npc_bmsw.cpp:116-125; HD d_a_npc_bmsw.cpp:14-15).
publish_actor!(
    npc_bmsw,
    super::npc_bmsw::NpcBmsw,
    "Bmsw",
    |c: &super::npc_bmsw::NpcBmsw| {
        const IDS: [i32; 7] = [0x1B, 0x20, 0x16, 0x17, 0x1F, 0x14, 0x15];
        usize::try_from(c.anm_idx)
            .ok()
            .and_then(|i| IDS.get(i))
            .copied()
            .unwrap_or(-1)
    },
    |c: &super::npc_bmsw::NpcBmsw| c.anm_frame as f32,
    |_c: &super::npc_bmsw::NpcBmsw| false,
    0x14,
    0x20
);

publish_actor!(
    puppet_ganon,
    super::puppet_ganon::PuppetGanon,
    "Bgn",
    |c: &super::puppet_ganon::PuppetGanon| c.curr_bck,
    |c: &super::puppet_ganon::PuppetGanon| c.morph.frame,
    |c: &super::puppet_ganon::PuppetGanon| c.morph.attribute == ACTOR_EMODE_LOOP,
    0x6,
    0x10
);
publish_actor!(
    bwds,
    super::bwds::Bwds,
    "Bwds",
    |c: &super::bwds::Bwds| c.curr_bck,
    |c: &super::bwds::Bwds| c.morph.frame,
    |c: &super::bwds::Bwds| c.morph.attribute == ACTOR_EMODE_LOOP,
    0x4,
    0x5
);

// Actors whose BCK id is stored sim-side but which have no frame cursor in the port: pose the
// bind pose of the selected animation. Still far more faithful than a coloured box.
// `a_resID_tbl`: sim `bck` → `dRes_ID_LS_BCK_*`
// (tww/src/d/actor/d_a_npc_ls1.cpp:403-418).
pub fn aryll(
    entities: Query<(Entity, &super::actor::Actor, &super::aryll::Aryll)>,
    demo: Option<Res<super::demo::DemoManager>>,
    mut anms: ResMut<ActorAnms>,
    mut btps: ResMut<ActorBtps>,
) {
    const IDS: [i32; 14] = [
        0x5, 0x6, 0x7, 0x8, 0x9, 0xA, 0xB, 0x2, 0x4, 0x3, 0x1F, 0x1E, 0x1, 0x0,
    ];
    // `btpResID`'s table (`tww/src/d/actor/d_a_npc_ls1.cpp:423-438`): sim
    // `btp` number → `dRes_ID_LS_BTP_*`.
    const BTP_IDS: [i32; 11] = [
        0x11, 0x17, 0x12, 0x13, 0x16, 0x18, 0x19, 0x1A, 0x1B, 0x14, 0x15,
    ];
    for (entity, actor, aryll) in &entities {
        // `daNpc_Ls1_c::demo` reads the demo slot's own BCK and frame while the
        // awake cut drives her (tww d_a_npc_ls1.cpp:1783-1816, d_demo.cpp:186-256).
        if let Some(demo) = demo.as_deref()
            && actor.demo_actor_id != 0
            && let Some(slot) = demo.actor(actor.demo_actor_id)
            && slot.check(super::demo::ACTOR_ENABLE_ANM) != 0
        {
            let frame = if slot.check(super::demo::ACTOR_ENABLE_ANM_FRAME) != 0 {
                slot.anm_frame()
            } else {
                0.0
            };
            // `dDemo_setDemoData` resolves the demo slot's animation in the room's
            // demo archive when bit 16 is set, the actor's own archive otherwise
            // (`d_demo.cpp:214-222`); either way the resource is `anmID & 0xFFFF`,
            // and the demo-archive BCKs are loaded onto the Ls body by
            // `load_actor_models`.
            anms.0.push(ActorAnm {
                entity,
                archive: "Ls",
                bck: (slot.anm_id() & 0xFFFF) as i32,
                frame,
                looping: true,
            });
            // `eye_ctrl` re-enters the demo slot's BTP every execute and
            // rewinds its frame to 0 (`tww/src/d/actor/d_a_npc_ls1.cpp:2221-2240`).
            btps.0.push((entity, (slot.anm_id() & 0xFFFF) as i32, 0.0));
            continue;
        }
        let bck = usize::try_from(aryll.bck)
            .ok()
            .and_then(|i| IDS.get(i))
            .copied()
            .unwrap_or(-1);
        if bck < 0 || bck > 0x1F {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: "Ls",
            bck,
            frame: 0.0,
            looping: false,
        });
        if let Some(btp) = usize::try_from(aryll.btp)
            .ok()
            .and_then(|index| BTP_IDS.get(index))
        {
            btps.0.push((entity, *btp, f32::from(aryll.btp_frame)));
        }
    }
}
publish_actor!(
    sage,
    super::sage::Sage,
    "Hr",
    |c: &super::sage::Sage| c.anm_idx as i32,
    |_c: &super::sage::Sage| 0.0,
    |_c: &super::sage::Sage| false,
    0x6,
    0xF
);
// `a_resID_tbl`: sim `anm_no` → `dRes_ID_HI_BCK_*` (WAIT01 first)
// (tww/src/d/actor/d_a_npc_hi1.cpp:201-205; HD d_a_npc_hi1.cpp:32-33).
publish_actor!(
    npc_hi1,
    super::npc_hi1::NpcHi1,
    "Hi",
    |c: &super::npc_hi1::NpcHi1| {
        const IDS: [i32; 2] = [0x1, 0x0];
        usize::try_from(c.anm_no)
            .ok()
            .and_then(|i| IDS.get(i))
            .copied()
            .unwrap_or(-1)
    },
    |_c: &super::npc_hi1::NpcHi1| 0.0,
    |_c: &super::npc_hi1::NpcHi1| false,
    0x0,
    0x1
);
publish_actor!(
    npc_nz,
    super::npc_nz::NpcNz,
    "Nz",
    |c: &super::npc_nz::NpcNz| c.anm_idx as i32,
    |_c: &super::npc_nz::NpcNz| 0.0,
    |_c: &super::npc_nz::NpcNz| false,
    0x15,
    0x23
);
// `a_anm_idx_tbl`: sim `anm` → `dRes_ID_KM_BCK_KM_WAIT01_e`
// (tww/src/d/actor/d_a_npc_km1.cpp:136; HD d_a_npc_km1.cpp:149).
publish_actor!(
    npc_km1,
    super::npc_km1::NpcKm1,
    "Km",
    |c: &super::npc_km1::NpcKm1| {
        const IDS: [i32; 1] = [0x1];
        usize::try_from(c.anm)
            .ok()
            .and_then(|i| IDS.get(i))
            .copied()
            .unwrap_or(-1)
    },
    |_c: &super::npc_km1::NpcKm1| 0.0,
    |_c: &super::npc_km1::NpcKm1| false,
    0x1,
    0x1
);
// `a_bck_resID_tbl`: sim `anm` → `dRes_ID_JB_BCK_*` (WAIT01 then APPEAR)
// (tww/src/d/actor/d_a_npc_jb1.cpp:143-147; HD d_a_npc_jb1.cpp:94).
publish_actor!(
    npc_jb1,
    super::npc_jb1::NpcJb1,
    "Jb",
    |c: &super::npc_jb1::NpcJb1| {
        const IDS: [i32; 2] = [0x1, 0x0];
        usize::try_from(c.anm)
            .ok()
            .and_then(|i| IDS.get(i))
            .copied()
            .unwrap_or(-1)
    },
    |_c: &super::npc_jb1::NpcJb1| 0.0,
    |_c: &super::npc_jb1::NpcJb1| false,
    0x0,
    0x1
);
publish_actor!(
    npc_ho,
    super::npc_ho::NpcHo,
    "Ho",
    |c: &super::npc_ho::NpcHo| c.anm_idx as i32,
    |_c: &super::npc_ho::NpcHo| 0.0,
    |_c: &super::npc_ho::NpcHo| false,
    0x6,
    0x9
);
// `l_bck_ix_tbl`: sim index → `dRes_ID_PO_BCK_*`
// (tww/src/d/actor/d_a_npc_photo.cpp:506-512; HD d_a_npc_photo.cpp:23-28).
publish_actor!(
    lenzo,
    super::lenzo::Lenzo,
    "Po",
    |c: &super::lenzo::Lenzo| {
        const IDS: [i32; 5] = [0x0, 0x5, 0x6, 0x7, 0x4];
        IDS.get(c.bck_index as usize).copied().unwrap_or(-1)
    },
    |_c: &super::lenzo::Lenzo| 0.0,
    |_c: &super::lenzo::Lenzo| false,
    0x0,
    0x7
);
// `l_bck_ix_tbl`: sim index → `dRes_ID_MN_BCK_*`
// (tww/src/d/actor/d_a_npc_mn.cpp:33-41; HD d_a_npc_mn.cpp:30-32).
publish_actor!(
    marlon,
    super::marlon::Marlon,
    "Mn",
    |c: &super::marlon::Marlon| {
        const IDS: [i32; 8] = [0x6, 0xA, 0x4, 0x5, 0xB, 0x7, 0x8, 0x9];
        IDS.get(c.bck_idx as usize).copied().unwrap_or(-1)
    },
    |_c: &super::marlon::Marlon| 0.0,
    |_c: &super::marlon::Marlon| false,
    0x4,
    0xB
);
// `l_bck_ix_tbl`: sim index → `dRes_ID_AH_BCK_AH_WAIT*`
// (tww/src/d/actor/d_a_npc_ah.cpp:19-22; HD d_a_npc_ah.cpp:18).
publish_actor!(
    npc_ah,
    super::npc_ah::NpcAh,
    "Ah",
    |c: &super::npc_ah::NpcAh| {
        const IDS: [i32; 2] = [0x0, 0x1];
        IDS.get(c.bck_idx as usize).copied().unwrap_or(-1)
    },
    |_c: &super::npc_ah::NpcAh| 0.0,
    |_c: &super::npc_ah::NpcAh| false,
    0x0,
    0x1
);
publish_actor!(
    npc_tt,
    super::npc_tt::NpcTt,
    "Tt",
    |c: &super::npc_tt::NpcTt| c.anm_idx as i32,
    |_c: &super::npc_tt::NpcTt| 0.0,
    |_c: &super::npc_tt::NpcTt| false,
    0x11,
    0x19
);
// `l_bck_ix_tbl`: sim index → `dRes_ID_NITEN_BCK_*`
// (tww/src/d/actor/d_a_npc_mt.cpp:30-37; HD d_a_npc_mt.cpp:43).
publish_actor!(
    npc_mt,
    super::npc_mt::NpcMt,
    "Niten",
    |c: &super::npc_mt::NpcMt| {
        const IDS: [i32; 6] = [0x7, 0x3, 0x4, 0x5, 0x6, 0x8];
        IDS.get(c.bck_index as usize).copied().unwrap_or(-1)
    },
    |_c: &super::npc_mt::NpcMt| 0.0,
    |_c: &super::npc_mt::NpcMt| false,
    0x3,
    0x8
);
publish_actor!(
    npc_btsw2,
    super::npc_btsw2::NpcBtsw2,
    "Btsw",
    |c: &super::npc_btsw2::NpcBtsw2| c.anm as i32,
    |_c: &super::npc_btsw2::NpcBtsw2| 0.0,
    |_c: &super::npc_btsw2::NpcBtsw2| false,
    0x8,
    0x11
);

publish_actor!(
    redead,
    super::redead::ReDead,
    "Rd",
    |_c: &super::redead::ReDead| 0x6_i32,
    |c: &super::redead::ReDead| c.timer1 as f32,
    |_c: &super::redead::ReDead| false,
    0x6,
    0x14
);
publish_actor!(
    stalfos,
    super::stalfos::Stalfos,
    "St",
    |c: &super::stalfos::Stalfos| c.curr_bck,
    |c: &super::stalfos::Stalfos| c.frame,
    |c: &super::stalfos::Stalfos| c.looping,
    0x4,
    0x35
);
publish_actor!(
    npc_btsw,
    super::npc_btsw::NpcBtsw,
    "Btsw",
    |c: &super::npc_btsw::NpcBtsw| c.field_9c5 as i32,
    |c: &super::npc_btsw::NpcBtsw| c.morf.frame,
    |c: &super::npc_btsw::NpcBtsw| c.morf.attribute == ACTOR_EMODE_LOOP,
    0x8,
    0x11
);

/// Helmaroc's `mDoExt_McaMorf` cursor (`tww/src/d/actor/d_a_bdk.cpp:214`; HD
/// `wwhd/wwhd_src/d/actor/d_a_bdk.cpp:212-219`).
pub fn helmaroc(birds: Query<(Entity, &super::helmaroc::Helmaroc)>, mut anms: ResMut<ActorAnms>) {
    for (entity, bird) in &birds {
        let bck = bird.curr_bck;
        if !(0x1C..=0x42).contains(&bck) {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: BDK_ARCHIVE,
            bck,
            frame: bird.morph.frame,
            looping: bird.morph.attribute == super::anim_clock::ACTOR_EMODE_LOOP,
        });
    }
}

/// Phantom Ganon's `mDoExt_McaMorf` cursor (`tww/src/d/actor/d_a_fganon.cpp:56-63`).
pub fn phantom_ganon(
    ganons: Query<(Entity, &super::phantom_ganon::PhantomGanon)>,
    mut anms: ResMut<ActorAnms>,
) {
    for (entity, ganon) in &ganons {
        let bck = ganon.curr_bck;
        if !(0x6..=0x16).contains(&bck) {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: FGANON_ARCHIVE,
            bck,
            frame: ganon.morph.frame,
            looping: ganon.morph.attribute == super::anim_clock::ACTOR_EMODE_LOOP,
        });
    }
}

/// Amos Knight's `mDoExt_McaMorf` cursor (`tww/src/d/actor/d_a_am2.cpp:132-147`).
pub fn amos_knight(
    knights: Query<(Entity, &super::amos_knight::AmosKnight)>,
    mut anms: ResMut<ActorAnms>,
) {
    for (entity, knight) in &knights {
        let bck = knight.curr_bck;
        if !(0x6..=0xF).contains(&bck) {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: AM2_ARCHIVE,
            bck,
            frame: knight.morph.frame,
            looping: knight.morph.attribute == super::anim_clock::ACTOR_EMODE_LOOP,
        });
    }
}

/// Floormaster's `mDoExt_McaMorf` cursor (`tww/src/d/actor/d_a_fm.cpp:2586`).
pub fn floormaster(
    masters: Query<(Entity, &super::floormaster::Floormaster)>,
    mut anms: ResMut<ActorAnms>,
) {
    for (entity, master) in &masters {
        let bck = master.anm_bck;
        if !(0x6..=0x12).contains(&bck) {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: FM_ARCHIVE,
            bck,
            frame: master.morph.frame,
            looping: master.morph.attribute == super::anim_clock::ACTOR_EMODE_LOOP,
        });
    }
}

/// Armos' `mDoExt_McaMorph` cursor (`tww/src/d/actor/d_a_am.cpp:132-147`).
pub fn armos(armoses: Query<(Entity, &super::armos::Armos)>, mut anms: ResMut<ActorAnms>) {
    for (entity, armos) in &armoses {
        let bck = armos.bck;
        if !(0x14..=0x1F).contains(&bck) {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: AM_ARCHIVE,
            bck,
            frame: armos.morph.frame,
            looping: armos.morph.attribute == super::anim_clock::ACTOR_EMODE_LOOP,
        });
    }
}

/// Chuchu's `mDoExt_McaMorf` cursor, one of the actor-local `ActorFrame`s named in
/// `anim_clock.rs` (`tww/src/d/actor/d_a_cc.cpp:2375-2388`, HD `d_a_cc.cpp` equivalent).
pub fn chuchu(chuchus: Query<(Entity, &super::chuchu::Chuchu)>, mut anms: ResMut<ActorAnms>) {
    for (entity, chuchu) in &chuchus {
        let bck = chuchu.anim_res;
        if bck < 0 || !(0x14..=0x22).contains(&bck) {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: CC_ARCHIVE,
            bck,
            frame: chuchu.morph.frame,
            looping: chuchu.morph.attribute == super::anim_clock::ACTOR_EMODE_LOOP,
        });
    }
}

/// Molgera's `mDoExt_McaMorf` clip and cursor (`tww/src/d/actor/d_a_bwd.cpp:139-147`;
/// `wwhd/wwhd_src/d/actor/d_a_bwd.cpp:101-113`); the ids are
/// `tww/assets/GZLE01/res/Object/Bwd.h:62-78`.
pub fn molgera(bosses: Query<(Entity, &super::molgera::Molgera)>, mut anms: ResMut<ActorAnms>) {
    use super::molgera::Clip;
    for (entity, boss) in &bosses {
        let bck = match boss.clip {
            Clip::Attack => 0x7,
            Clip::AttackEat => 0x8,
            Clip::AttackShippai => 0x9,
            Clip::Dead1 => 0xC,
            Clip::Dead2 => 0xD,
            Clip::Dead3 => 0xE,
            Clip::Fly => 0xF,
            Clip::Jattack1 => 0x10,
            Clip::Jattack2 => 0x11,
            Clip::Jattack3 => 0x12,
            Clip::Wait => 0x17,
        };
        anms.0.push(ActorAnm {
            entity,
            archive: "Bwd",
            bck,
            frame: boss.frame,
            looping: boss.looping,
        });
    }
}

/// Tetra's arc name is chosen per type (sleeping `"Zl2"`, awake `"Zl"`;
/// `tww/src/d/actor/d_a_npc_zl1.cpp:1330-1337`). `_draw` returns early for the demo flags
/// (`:2654`), so those instances have no body to pose.
pub fn tetra(girls: Query<(Entity, &super::zelda::Zelda)>, mut anms: ResMut<ActorAnms>) {
    for (entity, zelda) in &girls {
        if zelda.hidden_demo || zelda.draw_off {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: zelda.arc,
            bck: 0x0,
            frame: 0.0,
            looping: false,
        });
    }
}

// The remaining actors publish the bind pose of their wait BCK: the sim stores no frame
// cursor for them, but a posed body is still closer than the box fallback. The ids come from
// `tww/assets/GZLE01/res/Object/Sss.h:21-24`, `tww/assets/GZLE01/res/Object/Bs.h:48`,
// `tww/assets/GZLE01/res/Object/Ac.h:48`, `tww/assets/GZLE01/res/Object/Co.h:71`,
// `tww/assets/GZLE01/res/Object/Uk.h:53`, `tww/assets/GZLE01/res/Object/Gp.h:34`,
// `tww/assets/GZLE01/res/Object/Pf.h:36` and `tww/assets/GZLE01/res/Object/Always.h:137,155`
// (`tww/src/d/actor/d_a_npc_fa1.cpp:951-955`).
publish_actor!(
    dexivine,
    super::sss::Sss,
    "Sss",
    |c: &super::sss::Sss| if c.anm == 0 { 0x5 } else { 0x6 },
    |_c: &super::sss::Sss| 0.0,
    |_c: &super::sss::Sss| false,
    0x5,
    0x6
);
publish_actor!(
    beedle,
    super::shop::Shop,
    "Bs",
    |_c: &super::shop::Shop| 0x0,
    |_c: &super::shop::Shop| 0.0,
    |_c: &super::shop::Shop| false,
    0x0,
    0x10
);
publish_actor!(
    komali,
    super::npc_ac1::NpcAc1,
    "Ac",
    |_c: &super::npc_ac1::NpcAc1| 0x0,
    |_c: &super::npc_ac1::NpcAc1| 0.0,
    |_c: &super::npc_ac1::NpcAc1| false,
    0x0,
    0xE
);
publish_actor!(
    komali_young,
    super::npc_co1::NpcCo1,
    "Co",
    |_c: &super::npc_co1::NpcCo1| 0x0,
    |_c: &super::npc_co1::NpcCo1| 0.0,
    |_c: &super::npc_co1::NpcCo1| false,
    0x0,
    0x1D
);
publish_actor!(
    roberto,
    super::npc_uk::NpcUk,
    "Uk",
    |_c: &super::npc_uk::NpcUk| 0x7,
    |_c: &super::npc_uk::NpcUk| 0.0,
    |_c: &super::npc_uk::NpcUk| false,
    0x7,
    0x11
);
publish_actor!(
    gp1,
    super::npc_gp1::NpcGp1,
    "Gp",
    |_c: &super::npc_gp1::NpcGp1| 0x0,
    |_c: &super::npc_gp1::NpcGp1| 0.0,
    |_c: &super::npc_gp1::NpcGp1| false,
    0x0,
    0x8
);
publish_actor!(
    pf1,
    super::npc_pf1::NpcPf1,
    "Pf",
    |_c: &super::npc_pf1::NpcPf1| 0x0,
    |_c: &super::npc_pf1::NpcPf1| 0.0,
    |_c: &super::npc_pf1::NpcPf1| false,
    0x0,
    0x7
);
publish_actor!(
    great_fairy,
    super::npc_fa1::NpcFa1,
    "Always",
    |_c: &super::npc_fa1::NpcFa1| 0xC,
    |_c: &super::npc_fa1::NpcFa1| 0.0,
    |_c: &super::npc_fa1::NpcFa1| false,
    0xC,
    0xC
);

/// Bokoblin and spear Moblin both spawn `enemy::Enemy`; the stage actor name picks the archive
/// and the sim's coarse state picks a wait, walk or attack BCK. The decomp does the same split in
/// `tww/src/d/actor/d_a_bk.cpp:81-98` and `tww/src/d/actor/d_a_mo2.cpp:137-153`.
pub fn boko_moblin(
    entities: Query<(Entity, &super::actor::Actor, &super::enemy::Enemy)>,
    mut anms: ResMut<ActorAnms>,
) {
    use super::enemy::EnemyState;
    for (entity, actor, enemy) in &entities {
        let (archive, bck) = match actor.name.as_str() {
            "Bk" => (
                "Bk",
                match enemy.state {
                    EnemyState::Attack => 0x2A,
                    EnemyState::Chase => 0x52,
                    _ => 0x51,
                },
            ),
            "mo2" => (
                "Mo2",
                match enemy.state {
                    EnemyState::Chase | EnemyState::Attack => 0x75,
                    _ => 0x73,
                },
            ),
            _ => continue,
        };
        anms.0.push(ActorAnm {
            entity,
            archive,
            bck,
            frame: 0.0,
            looping: false,
        });
    }
}

publish_actor!(
    gull_bodies,
    super::gull::Gull,
    "Kamome",
    |c: &super::gull::Gull| if c.move_state == 0 { 0x12 } else { 0xF },
    |_c: &super::gull::Gull| 0.0,
    |_c: &super::gull::Gull| false,
    0xC,
    0x14
);
publish_actor!(
    balloon_bodies,
    super::balloon::Balloon,
    "Bb",
    |_c: &super::balloon::Balloon| 0x21,
    |_c: &super::balloon::Balloon| 0.0,
    |_c: &super::balloon::Balloon| false,
    0x15,
    0x22
);
publish_actor!(
    ks_bodies,
    super::ks::Ks,
    "Ks",
    |_c: &super::ks::Ks| -1,
    |_c: &super::ks::Ks| 0.0,
    |_c: &super::ks::Ks| false,
    -1,
    0xC
);
publish_actor!(
    dr2_bodies,
    super::dr2::Dr2,
    "Dr2",
    |_c: &super::dr2::Dr2| 0x9,
    |_c: &super::dr2::Dr2| 0.0,
    |_c: &super::dr2::Dr2| false,
    0x9,
    0xB
);
publish_actor!(
    bemos_bodies,
    super::bemos::Bemos,
    "Hmos",
    |_c: &super::bemos::Bemos| -1,
    |_c: &super::bemos::Bemos| 0.0,
    |_c: &super::bemos::Bemos| false,
    -1,
    0
);
publish_actor!(
    kn_bodies,
    super::kn::Kn,
    "Kn",
    |_c: &super::kn::Kn| 0x5,
    |_c: &super::kn::Kn| 0.0,
    |_c: &super::kn::Kn| false,
    0x4,
    0x7
);
publish_actor!(
    daiocta_bodies,
    super::daiocta::Daiocta,
    "Daiocta",
    |_c: &super::daiocta::Daiocta| 0xD,
    |_c: &super::daiocta::Daiocta| 0.0,
    |_c: &super::daiocta::Daiocta| false,
    0x6,
    0xD
);
publish_actor!(
    dragon_bodies,
    super::dragon::Dragon,
    "Dr",
    |_c: &super::dragon::Dragon| 0x10,
    |_c: &super::dragon::Dragon| 0.0,
    |_c: &super::dragon::Dragon| false,
    0xB,
    0x10
);
publish_actor!(
    boko_bodies,
    super::boko::Boko,
    "Boko",
    |_c: &super::boko::Boko| -1,
    |_c: &super::boko::Boko| 0.0,
    |_c: &super::boko::Boko| false,
    -1,
    0
);
publish_actor!(
    bird_bodies,
    super::bird::Bird,
    "Bm",
    |_c: &super::bird::Bird| 0x20,
    |_c: &super::bird::Bird| 0.0,
    |_c: &super::bird::Bird| false,
    0x0,
    0x50
);
publish_actor!(
    dk_bodies,
    super::dk::Dk,
    "Dk",
    |_c: &super::dk::Dk| 0x11,
    |_c: &super::dk::Dk| 0.0,
    |_c: &super::dk::Dk| false,
    0x10,
    0x11
);
publish_actor!(
    form3_bodies,
    super::ganon_form3::GanonForm3,
    "Bgn3",
    |_c: &super::ganon_form3::GanonForm3| 0x6,
    |_c: &super::ganon_form3::GanonForm3| 0.0,
    |_c: &super::ganon_form3::GanonForm3| false,
    0x6,
    0x10
);
publish_actor!(
    shmrgrd_bodies,
    super::shmrgrd::Shmrgrd,
    "Shmrgrd",
    |_c: &super::shmrgrd::Shmrgrd| -1,
    |_c: &super::shmrgrd::Shmrgrd| 0.0,
    |_c: &super::shmrgrd::Shmrgrd| false,
    -1,
    0
);
publish_actor!(
    apzl_bodies,
    super::apzl::Apzl,
    "Apzl",
    |_c: &super::apzl::Apzl| -1,
    |_c: &super::apzl::Apzl| 0.0,
    |_c: &super::apzl::Apzl| false,
    -1,
    0
);
publish_actor!(
    figure_bodies,
    super::figure::Figure,
    "Figure",
    |_c: &super::figure::Figure| -1,
    |_c: &super::figure::Figure| 0.0,
    |_c: &super::figure::Figure| false,
    -1,
    0
);

/// Keese share one component for both the normal and fire variants, so the stage name selects
/// the archive. `BDL_KI=0x18`, `BDL_FK=0x17`, both with BCKs `0xF..=0x14`
/// (`tww/src/d/actor/d_a_ki.cpp:1211-1233`).
pub fn keese_bodies(
    entities: Query<(Entity, &super::actor::Actor, &super::ki::Ki)>,
    mut anms: ResMut<ActorAnms>,
) {
    for (entity, actor, _ki) in &entities {
        let archive = if actor.name == "Fkeeth" { "FK" } else { "Ki" };
        anms.0.push(ActorAnm {
            entity,
            archive,
            bck: 0x14,
            frame: 0.0,
            looping: false,
        });
    }
}

/// Ivan's `anm_idx` indexes `l_bck_ix_tbl` (`tww/src/d/actor/d_a_npc_mk.cpp:18-34`).
pub fn ivan_bodies(entities: Query<(Entity, &super::ivan::Ivan)>, mut anms: ResMut<ActorAnms>) {
    const BCK: [i32; 12] = [0xF, 0xC, 0xD, 0xE, 0x10, 0xB, 0x9, 0x6, 0x7, 0x5, 0x8, 0xA];
    for (entity, ivan) in &entities {
        let index = ivan.anm_idx;
        let Some(&bck) = usize::try_from(index).ok().and_then(|i| BCK.get(i)) else {
            continue;
        };
        anms.0.push(ActorAnm {
            entity,
            archive: "Mk",
            bck,
            frame: 0.0,
            looping: false,
        });
    }
}

/// The talking trees and goddess statues share one body with four head variants
/// (`tww/src/d/actor/d_a_obj_doguu.cpp:98-182`).
pub fn doguu_bodies(
    entities: Query<(Entity, &super::obj_doguu::ObjDoguu)>,
    mut anms: ResMut<ActorAnms>,
) {
    for (entity, obj) in &entities {
        let bck = match obj.megami {
            1 => 0x7,
            2 => 0x8,
            3 => 0x9,
            _ => 0x6,
        };
        anms.0.push(ActorAnm {
            entity,
            archive: "Doguu",
            bck,
            frame: obj.bck_frame,
            looping: false,
        });
    }
}

/// `Homen.arc` has two bodies with no BCK (`tww/src/d/actor/d_a_obj_homen.cpp:212-220`).
pub fn homen_bodies(entities: Query<(Entity, &super::homen::Homen)>, mut anms: ResMut<ActorAnms>) {
    for (entity, obj) in &entities {
        anms.0.push(ActorAnm {
            entity,
            archive: if obj.kind == 0 { "Homen" } else { "Homen2" },
            bck: -1,
            frame: 0.0,
            looping: false,
        });
    }
}

/// Stage actor names for shared scenery bodies, mapped to the archive key in `ACTOR_ARCHIVES`
/// and a BCK id (`-1` = bind pose). The name arrays are the `*_ACTORS` constants in `src/sim/*`;
/// the ids and cited headers are on the matching rows in `src/assets.rs`. One publisher covers
/// all of them so the system schedule does not grow with every scenery type.
fn scenery_model(name: &str) -> Option<(&'static str, i32)> {
    let found = match name {
        // Ships and ferries.
        "Ship" => ("Ship", 0xB),
        "Oship" => ("Oship", -1),
        "Ayush" => ("Ayush", -1),
        "Pirates" => ("Kaizokusen", -1),
        "Gaship1" => ("GaShip", -1),
        "Gaship2" => ("YakeRom", -1),
        "Skanran" => ("Ferris", -1),
        // Doors and barriers.
        "door10" | "door11" | "door20" | "door21" | "Zenshut" | "keyshut" | "K_Zshut"
        | "doorKD" | "ZenshKD" | "K_ZshKD" | "doorSH" | "doorSZ" => ("DoorBs", -1),
        "door12" | "door12M" | "door12B" | "door13" | "door13M" | "door13B" | "keyS12"
        | "ZenS12" => ("Door12", -1),
        "Turu2" | "Turu3" => ("Ssk", -1),
        "Mori1" => ("Mdoor", -1),
        "SWTdoor" => ("Swtdoor", -1),
        "MjDoor" => ("MjDoor", -1),
        "SMBdor" | "KGBdor" => ("Mbdoor", -1),
        "ATdoor" => ("Atdoor", -1),
        "Ashut" => ("Ashut", -1),
        "VgnFD" => ("VgnFD", -1),
        "Wall" => ("Hbw1", -1),
        "Ycage00" => ("Ycage", -1),
        "ky_tag3" => ("M_door", -1),
        // Containers and pickups.
        "Ktarux" => ("Barrel", -1),
        "Ktarur" => ("BarrelSea", -1),
        "Kanban" => ("Kanban", -1),
        "STBox" => ("SalvageBox", -1),
        "SalvFM" | "Salvag2" | "SalvagE" | "SalvagN" | "Salvage" | "SwSlvg" => ("SalvageItem", -1),
        "Ospbox" => ("Ospbox", -1),
        "Table" => ("Table", -1),
        "Otana" | "OtanaG" => ("Table", -1),
        // Lights, rocks and trees.
        "Ep" | "bonbori" => ("Ep", -1),
        "Kantera" => ("Kantera", -1),
        "Lamp" => ("LampBody", -1),
        "Stoudai" => ("Skanran", -1),
        "Ebrock" | "Ebrock2" => ("Ebrock", -1),
        "Ekao" => ("Ekao", -1),
        "VigaH" => ("VigaH", 0x4), // dRes_ID_VIGAH_BCK_VIGAH_e (tww/.../res/Object/VigaH.h)
        "lwood" => ("Lwood", -1),
        "Oyashi" => ("Oyashi", -1),
        "Ojtree" => ("Ojtree", -1),
        "Plant" => ("Plant", -1),
        "Vochi" => ("Vochi", -1),
        "Kita" => ("Kita", -1),
        // Platforms, bridges and lifts.
        "Hbrf1" => ("Hbrf1", -1),
        "Hlift" | "Hliftb" => ("Hlift", -1),
        "Olift" => ("Olift", -1),
        "Blift" => ("Hten1", -1),
        "Hmlif" | "Hyuf1" | "Hyuf2" => ("Hmlif", -1),
        "Gkai00" => ("Gkai00", 0x8), // dRes_ID_GKAI00_BCK_GKAI00_e (tww/.../res/Object/Gkai00.h)
        "Gbrg00" => ("Gbrg00", -1),
        "bridge" => ("Bridge", -1),
        "GiceL" => ("Ylsic", -1),
        "Msdan" | "MsdanSb" | "MsdanS2" => ("Msdan", -1),
        // Switches with a body.
        "Hfbot1A" | "Hfbot1B" | "Hfbot1C" => ("Hfbot", -1),
        "MhmrSW0" => ("MhmrSW", -1),
        "Hhbot1" | "Hhbot1N" => ("Hhbot", -1),
        "Kbota_A" | "Kbota_B" | "KbotaC" => ("Kbota", -1),
        "MsuSW" | "MsuSWB" => ("Mmirror", 0x6), // dRes_ID_MMIRROR_BCK_MSUSW_e (tww/.../res/Object/Mmirror.h)
        "Hpbot1" | "Vpbot" => ("Hpbot1", -1),
        "SWtact" | "SWtactB" => ("Itact", -1),
        "SW_HIT0" => ("SwHit", -1),
        // Windmills, fans and pedestals.
        "Hsen1" | "Hsen2" | "Hsen3" => ("Hsen1", -1),
        "Hpu1" | "Hpu2" => ("Hpu1", -1),
        "Kokiie" => ("Kokiie", -1),
        "Hdai1" | "Hdai2" | "Hdai3" => ("Hdai1", -1),
        "Vtil1" | "Vtil2" | "Vtil3" | "Vtil4" | "Vtil5" => ("Vtil", -1),
        "WindTag" | "Ybgaf00" => ("Yaflw00", 0x5), // dRes_ID_YAFLW00_BCK_YAFLW00_e (tww/.../res/Object/Yaflw00.h)
        "LTag0" | "LTag1" | "LTagR0" => ("Mspot", -1),
        // `d_a_waterfall.cpp:53`: `dRes_INDEX_WFALL_BDL_YSWTR00_e` (0xB, `Wfall.h`), the
        // actor's own water gush; the gate and minamo bodies have separate matrices and are
        // documented as dropped in `waterfall.rs`.
        "Yswtr00" => ("Wfall", -1),
        _ => return None,
    };
    Some(found)
}

/// The knob door's slab body by shape (`daKnob00_c::createHeap`'s `mpModel2` picker,
/// `d_a_knob00.cpp:69-97`): shape s loads `dRes_INDEX_KNOB_BDL_DOOR_A_e + s` from
/// `Knob.arc`, registered in `ACTOR_ARCHIVES` as `Knob0`..`Knob7`. The frame model
/// (`dRes_INDEX_KNOB_BDL_DOOR_e`) has no second mesh slot in `ActorModel`, so only
/// the slab draws. Retail hangs the slab off the frame model's `DoorDummy` joint
/// (`d_a_knob00.cpp:799`, joint at `-70` on X with the open BCK's rotation keys),
/// and the open BCK loaded against the slab's single joint carries that same
/// translation, so publishing the BCK id and frame places the slab on its hinge;
/// the BCK resource ids are `dRes_INDEX_KNOB_BCK_DOOROPENADOOR_e` (5) and
/// `..._BDOOR_e` (6) in `Knob.h`, and `Knob00::bck` indexes the A/B pair.
pub fn knob_bodies(entities: Query<(Entity, &super::knob00::Knob00)>, mut anms: ResMut<ActorAnms>) {
    const ARCHIVES: [&str; 8] = [
        "Knob0", "Knob1", "Knob2", "Knob3", "Knob4", "Knob5", "Knob6", "Knob7",
    ];
    for (entity, knob) in &entities {
        let shape = usize::from(knob.shape_type()).min(7);
        anms.0.push(ActorAnm {
            entity,
            archive: ARCHIVES[shape],
            bck: 5 + knob.bck() as i32,
            frame: knob.anim_frame(),
            looping: false,
        });
    }
}

/// The raft's hull by type (`daObj_Ikada_c::createHeap`'s `bdl[mType]` picker,
/// `d_a_obj_ikada.cpp:1482-1485`), registered as `IkadaH0`..`IkadaH4`.
pub fn ikada_bodies(entities: Query<(Entity, &super::raft::Raft)>, mut anms: ResMut<ActorAnms>) {
    const ARCHIVES: [&str; 5] = ["IkadaH0", "IkadaH1", "IkadaH2", "IkadaH3", "IkadaH4"];
    for (entity, raft) in &entities {
        anms.0.push(ActorAnm {
            entity,
            archive: ARCHIVES[usize::from(raft.kind).min(4)],
            bck: -1,
            frame: 0.0,
            looping: false,
        });
    }
}

/// One publisher for all shared scenery bodies; the model lookup keeps a body only when its
/// archive and (for animated entries) BCK actually loaded.
pub fn scenery_bodies(
    entities: Query<(Entity, &super::actor::Actor)>,
    mut anms: ResMut<ActorAnms>,
) {
    for (entity, actor) in &entities {
        let Some((archive, bck)) = scenery_model(&actor.name) else {
            continue;
        };
        anms.0.push(ActorAnm {
            entity,
            archive,
            bck,
            frame: 0.0,
            looping: false,
        });
    }
}

/// The Ganon warp portal body, shared by `Warpmj` and `Warpgn`: both load
/// `dRes_INDEX_GMJWP_BDL_GMJWP00_e` (0x9) and `dRes_INDEX_GMJWP_BCK_GMJWP01_e` (0x6)
/// from `Gmjwp.arc` (`d_a_warpmj.cpp:34,38`, `d_a_warpgn.cpp:64,96`;
/// `tww/assets/GZLE01/res/Object/Gmjwp.h`). `setEndAnm` (`d_a_warpmj.cpp:219-222`)
/// parks the BCK on `getEndFrame()`, which `Warpmj::end_frame` carries from the
/// archive's `ANK1` `mFrameMax`; `Warpgn` has no end-frame field yet and so uses
/// the bind pose, a documented boundary rather than a guessed frame.
pub fn gmjwp_bodies(
    entities: Query<(Entity, &super::actor::Actor, Option<&super::warpmj::Warpmj>)>,
    mut anms: ResMut<ActorAnms>,
) {
    for (entity, actor, portal) in &entities {
        if actor.name != super::warpmj::WARPMJ_ACTOR && actor.name != super::warpgn::WARPGN_ACTOR {
            continue;
        }
        anms.0.push(ActorAnm {
            entity,
            archive: super::warpmj::ARCHIVE,
            bck: super::warpmj::BCK as i32,
            frame: portal.map_or(0.0, |portal| portal.end_frame),
            looping: false,
        });
    }
}

/// Treasure chests pick their body from the chest shape and their animation from the open
/// action (`tww/src/d/actor/d_a_tbox.cpp:35-90`).
pub fn chest_bodies(entities: Query<(Entity, &super::tbox::Tbox)>, mut anms: ResMut<ActorAnms>) {
    use super::tbox::Action;
    for (entity, chest) in &entities {
        let archive = match chest.shape {
            0 => "Tbox0",
            1 => "Tbox1",
            2 => "Tbox2",
            _ => "Tbox3",
        };
        let bck = if matches!(chest.action, Action::OpenWait) {
            0x8
        } else {
            -1
        };
        anms.0.push(ActorAnm {
            entity,
            archive,
            bck,
            frame: 0.0,
            looping: false,
        });
    }
}

publish_actor!(
    bomb_bodies,
    super::item::Bomb,
    "BombBody",
    |_c: &super::item::Bomb| 0xB,
    |_c: &super::item::Bomb| 0.0,
    |_c: &super::item::Bomb| false,
    0xB,
    0xB
);
publish_actor!(
    arrow_bodies,
    super::arrow::Arrow,
    "ArrowBody",
    |_c: &super::arrow::Arrow| -1,
    |_c: &super::arrow::Arrow| 0.0,
    |_c: &super::arrow::Arrow| false,
    -1,
    0
);
publish_actor!(
    boomerang_bodies,
    super::boomerang::Boomerang,
    "BoomerangBody",
    |_c: &super::boomerang::Boomerang| -1,
    |_c: &super::boomerang::Boomerang| 0.0,
    |_c: &super::boomerang::Boomerang| false,
    -1,
    0
);
publish_actor!(
    spear_bodies,
    super::enemy::Spear,
    "SpearBody",
    |_c: &super::enemy::Spear| -1,
    |_c: &super::enemy::Spear| 0.0,
    |_c: &super::enemy::Spear| false,
    -1,
    0
);
publish_actor!(
    cannon_bodies,
    super::warship::Cannon,
    "BombBody",
    |_c: &super::warship::Cannon| 0xB,
    |_c: &super::warship::Cannon| 0.0,
    |_c: &super::warship::Cannon| false,
    0xB,
    0xB
);
publish_actor!(
    fgmahou_bodies,
    super::fgmahou::FgMahou,
    "FgMahou",
    |_c: &super::fgmahou::FgMahou| -1,
    |_c: &super::fgmahou::FgMahou| 0.0,
    |_c: &super::fgmahou::FgMahou| false,
    -1,
    0
);
publish_actor!(
    ff_bodies,
    super::ff::Ff,
    "FfBody",
    |_c: &super::ff::Ff| -1,
    |_c: &super::ff::Ff| 0.0,
    |_c: &super::ff::Ff| false,
    -1,
    0
);
publish_actor!(
    jbaba_bodies,
    super::jbaba::Baba,
    "JboBody",
    |_c: &super::jbaba::Baba| 0x4,
    |_c: &super::jbaba::Baba| 0.0,
    |_c: &super::jbaba::Baba| false,
    0x4,
    0x6
);
publish_actor!(
    bombflower_bodies,
    super::bombflower::Bombflower,
    "VbakH",
    |_c: &super::bombflower::Bombflower| 0x6,
    |_c: &super::bombflower::Bombflower| 0.0,
    |_c: &super::bombflower::Bombflower| false,
    0x5,
    0x8
);
publish_actor!(
    esa_bodies,
    super::esa::Esa,
    "EsaBody",
    |_c: &super::esa::Esa| -1,
    |_c: &super::esa::Esa| 0.0,
    |_c: &super::esa::Esa| false,
    -1,
    0
);
publish_actor!(
    tornado_bodies,
    super::tornado::Tornado,
    "Trnd",
    |_c: &super::tornado::Tornado| 0x6,
    |_c: &super::tornado::Tornado| 0.0,
    |_c: &super::tornado::Tornado| false,
    0x6,
    0x7
);
publish_actor!(
    nh_bodies,
    super::nh::Nh,
    "NhBody",
    |_c: &super::nh::Nh| -1,
    |_c: &super::nh::Nh| 0.0,
    |_c: &super::nh::Nh| false,
    -1,
    0
);
publish_actor!(
    syan_bodies,
    super::syan::Syan,
    "SyanBody",
    |_c: &super::syan::Syan| 0x4,
    |_c: &super::syan::Syan| 0.0,
    |_c: &super::syan::Syan| false,
    0x4,
    0x5
);

/// Field items: item id to the `<archive>_<dRes_ID>` key in `ACTOR_ARCHIVES`, generated from
/// `d_item_data.cpp:589-` (`item_resource[]`) and the object headers via `dRes_ID_*`, which is
/// what `read_id` matches (`src/archive.rs:432-437`).
pub const PICKUP_MODELS: &[(u8, &str)] = &[
    (0x00, "Always_2A"),
    (0x01, "Vlupy_5"),
    (0x02, "Vlupy_5"),
    (0x03, "Vlupy_5"),
    (0x04, "Vlupy_5"),
    (0x05, "Vlupy_5"),
    (0x06, "Vlupy_5"),
    (0x07, "Vhkak_4"),
    (0x08, "Vhutu_4"),
    (0x09, "Always_32"),
    (0x0A, "Always_33"),
    (0x0B, "Bomb_00_3"),
    (0x0C, "Bomb_00_3"),
    (0x0D, "Bomb_00_3"),
    (0x0E, "Bomb_00_3"),
    (0x0F, "Vlupy_5"),
    (0x10, "Always_1E"),
    (0x11, "Always_1E"),
    (0x12, "Always_1E"),
    (0x15, "VkeyN_3"),
    (0x1A, "Vlupy_5"),
    (0x1E, "Always_2A"),
    (0x1F, "Vhapp_3"),
    (0x20, "tele_00_4"),
    (0x21, "Vchin_3"),
    (0x22, "Vtact_3"),
    (0x23, "VboxN_4"),
    (0x24, "VbagE_3"),
    (0x25, "Vrope_4"),
    (0x26, "VboxA_4"),
    (0x27, "Vbow_4"),
    (0x28, "Vpowr_4"),
    (0x29, "Vboot_4"),
    (0x2A, "VmagS_5"),
    (0x2C, "VbagF_3"),
    (0x2D, "Boom_3"),
    (0x2E, "Vfuku_3"),
    (0x2F, "Vhook_4"),
    (0x30, "VbagH_3"),
    (0x31, "Bomb_00_3"),
    (0x32, "Vfuku_3"),
    (0x33, "Vhamm_3"),
    (0x34, "Vleaf_3"),
    (0x35, "Varfi_4"),
    (0x36, "Varrl_4"),
    (0x38, "VswoN_3"),
    (0x3B, "VshiN_3"),
    (0x3C, "VshiM_4"),
    (0x3D, "VswoN_3"),
    (0x3F, "Vhkak_4"),
    (0x42, "Vamuk_4"),
    (0x45, "Vdoku_4"),
    (0x46, "Vboko_3"),
    (0x47, "Vhane_5"),
    (0x48, "Vbelt_4"),
    (0x49, "Vchuj_4"),
    (0x4A, "Vchuj_4"),
    (0x4B, "Vchuj_4"),
    (0x4C, "VdunM_3"),
    (0x4D, "VdunC_4"),
    (0x4E, "key_01_4"),
    (0x50, "Bin_4"),
    (0x51, "Med_r_4"),
    (0x52, "Med_g_4"),
    (0x53, "Med_b_4"),
    (0x54, "VbinS_4"),
    (0x55, "VbinS_4"),
    (0x56, "VbinW_4"),
    (0x57, "VBinY_4"),
    (0x58, "VbinH_5"),
    (0x59, "FwBin_4"),
    (0x61, "Vtri1_4"),
    (0x62, "Vtri2_4"),
    (0x63, "Vtri3_4"),
    (0x64, "Vtri4_4"),
    (0x65, "Vtri5_4"),
    (0x66, "Vtri6_4"),
    (0x67, "Vtri7_4"),
    (0x68, "Vtri8_4"),
    (0x69, "Shinju_n_4"),
    (0x6A, "Shinju_d_4"),
    (0x6B, "Shinju_f_4"),
    (0x6C, "Vamuk_4"),
    (0x6D, "Vamuk_4"),
    (0x6E, "Vamuk_4"),
    (0x6F, "Vamuk_4"),
    (0x70, "Vamuk_4"),
    (0x71, "Vamuk_4"),
    (0x72, "Vamuk_4"),
    (0x78, "Vho_3"),
    (0x79, "VmapT_3"),
    (0x7A, "VmapT_3"),
    (0x7B, "VmapT_3"),
    (0x7C, "VmapT_3"),
    (0x7D, "VmapT_3"),
    (0x7E, "VmapT_3"),
    (0x7F, "VmapT_3"),
    (0x80, "VmapT_3"),
    (0x82, "Vesa_3"),
    (0x83, "Vhyoi_3"),
    (0x8C, "Vobj00_3"),
    (0x8D, "Vobj01_3"),
    (0x8E, "Vobj02_3"),
    (0x8F, "Vobj03_3"),
    (0x90, "Vobj04_3"),
    (0x91, "Vobj05_3"),
    (0x92, "Vobj06_3"),
    (0x93, "Vobj07_3"),
    (0x94, "Vobj08_3"),
    (0x95, "Vobj09_3"),
    (0x96, "Vobj10_3"),
    (0x97, "Vobj11_3"),
    (0x98, "VleTT_3"),
    (0x99, "VleOF_3"),
    (0x9A, "VleMG_3"),
    (0x9B, "VleMO_3"),
    (0x9C, "Vbeso_3"),
    (0x9D, "Vohom_3"),
    (0x9E, "Vmant_3"),
    (0x9F, "VboxA_4"),
    (0xA0, "Vamuk_4"),
    (0xA1, "Vamuk_4"),
    (0xA2, "Vamuk_4"),
    (0xA3, "Vtin1_3"),
    (0xA4, "Vtin2_3"),
    (0xA5, "Vtin3_3"),
    (0xA6, "Vtin4_3"),
    (0xA7, "Vtin5_3"),
    (0xAA, "VswoN_3"),
    (0xAB, "VsaiM_4"),
    (0xAC, "VsaiL_4"),
    (0xAD, "VbomM_4"),
    (0xAE, "VbomL_4"),
    (0xAF, "VyatM_4"),
    (0xB0, "VyatL_4"),
    (0xB3, "Vlupy_5"),
    (0xB4, "Vlupy_5"),
    (0xB5, "Vlupy_5"),
    (0xB6, "Vlupy_5"),
    (0xB7, "Vlupy_5"),
    (0xB8, "Vlupy_5"),
    (0xB9, "Vlupy_5"),
    (0xBA, "Vlupy_5"),
    (0xBB, "Vlupy_5"),
    (0xBC, "Vlupy_5"),
    (0xBD, "Vlupy_5"),
    (0xBE, "Vlupy_5"),
    (0xBF, "Vlupy_5"),
    (0xC0, "Vlupy_5"),
    (0xC1, "Vlupy_5"),
    (0xC2, "VmapQ_3"),
    (0xC3, "VmapQ_3"),
    (0xC4, "VmapQ_3"),
    (0xC5, "VmapQ_3"),
    (0xC6, "VmapQ_3"),
    (0xC7, "VmapQ_3"),
    (0xC8, "VmapQ_3"),
    (0xC9, "VmapQ_3"),
    (0xCA, "VmapQ_3"),
    (0xCB, "VmapC_3"),
    (0xCC, "VmapR_3"),
    (0xCD, "VmapR_3"),
    (0xCE, "VmapR_3"),
    (0xCF, "VmapR_3"),
    (0xD0, "VmapR_3"),
    (0xD1, "VmapR_3"),
    (0xD2, "VmapR_3"),
    (0xD3, "VmapR_3"),
    (0xD4, "VmapR_3"),
    (0xD5, "VmapR_3"),
    (0xD6, "VmapR_3"),
    (0xD7, "VmapR_3"),
    (0xD8, "VmapR_3"),
    (0xD9, "VmapR_3"),
    (0xDA, "VmapR_3"),
    (0xDB, "VmapG_3"),
    (0xDC, "VmapC_3"),
    (0xDD, "VmapR_3"),
    (0xDE, "VmapR_3"),
    (0xDF, "VmapR_3"),
    (0xE0, "VmapR_3"),
    (0xE1, "VmapR_3"),
    (0xE2, "VmapR_3"),
    (0xE3, "VmapR_3"),
    (0xE4, "VmapR_3"),
    (0xE5, "VmapR_3"),
    (0xE6, "VmapR_3"),
    (0xE7, "VmapR_3"),
    (0xE8, "VmapR_3"),
    (0xE9, "VmapR_3"),
    (0xEA, "VmapR_3"),
    (0xEB, "VmapR_3"),
    (0xEC, "VmapR_3"),
    (0xED, "VmapH_3"),
    (0xEE, "VmapH_3"),
    (0xEF, "VmapH_3"),
    (0xF0, "VmapH_3"),
    (0xF1, "VmapH_3"),
    (0xF2, "VmapH_3"),
    (0xF3, "VmapH_3"),
    (0xF4, "VmapH_3"),
    (0xF5, "VmapH_3"),
    (0xF6, "VmapH_3"),
    (0xF7, "VmapT_3"),
    (0xF8, "VmapT_3"),
    (0xF9, "VmapT_3"),
    (0xFA, "VmapT_3"),
    (0xFB, "VmapT_3"),
    (0xFC, "VmapT_3"),
    (0xFD, "VmapT_3"),
    (0xFE, "VmapT_3"),
];

pub fn pickup_bodies(
    entities: Query<(Entity, &super::pickup::Pickup)>,
    mut anms: ResMut<ActorAnms>,
) {
    for (entity, pickup) in &entities {
        let Some((_, archive)) = PICKUP_MODELS.iter().find(|(item, _)| *item == pickup.item) else {
            continue;
        };
        anms.0.push(ActorAnm {
            entity,
            archive,
            bck: -1,
            frame: 0.0,
            looping: false,
        });
    }
}

// Darknut (`d_a_tn.cpp`, not Tingle — the sim module name is a misnomer). The action maps to
// the A-series BCKs in `tww/assets/GZLE01/res/Object/Tn.h:178-179,178-179`.
publish_actor!(
    darknut,
    super::tingle::Tingle,
    "Tn",
    |c: &super::tingle::Tingle| match c.action {
        super::tingle::ACTION_STAND => 0x3D,
        super::tingle::ACTION_FIGHT_RUN => 0x3E,
        super::tingle::ACTION_FIGHT => 0x35,
        super::tingle::ACTION_DEFENCE => 0x30,
        super::tingle::ACTION_HUKKI => 0x32,
        super::tingle::ACTION_FAIL => 0x4A,
        _ => 0x3D,
    },
    |_c: &super::tingle::Tingle| 0.0,
    |_c: &super::tingle::Tingle| false,
    0x28,
    0x67
);

/// The merchants' `anm_idx` indexes `l_bck_ix_tbl[][10]`
/// (`tww/src/d/actor/d_a_npc_roten.cpp:1420-1431`); the ten entries are the `dRes_ID_RO_BCK_*`
/// values in `tww/assets/GZLE01/res/Object/Ro.h:39-51`. The port stores the same table index.
pub fn merchants(
    entities: Query<(Entity, &super::merchant::Merchant)>,
    mut anms: ResMut<ActorAnms>,
) {
    const BCK: [i32; 10] = [0x0, 0x4, 0x7, 0x5, 0x6, 0xA, 0xB, 0x8, 0x9, 0x13];
    for (entity, merchant) in &entities {
        let Some(&bck) = BCK.get(usize::from(merchant.anm_idx)) else {
            continue;
        };
        anms.0.push(ActorAnm {
            entity,
            archive: "Ro",
            bck,
            frame: 0.0,
            looping: false,
        });
    }
}
