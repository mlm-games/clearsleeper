pub mod acorn_leaf;
pub mod actor;
pub mod actor_anm;
pub mod actor_damage;
pub mod adnno;
pub mod agb;
pub mod agbsw0;
pub mod ajav;
pub mod ajavw;
pub mod amiprop;
pub mod amos_knight;
pub mod anim_clock;
pub mod apzl;
pub mod area;
pub mod armos;
pub mod arrow;
pub mod arrowice;
pub mod arrowlight;
pub mod aryll;
pub mod ashut;
pub mod atdoor;
pub mod att;
pub mod atttag;
pub mod auzu;
pub mod aygr;
pub mod ba1;
pub mod balancelift;
pub mod balloon;
pub mod barrel;
pub mod barricade;
pub mod barrier;
pub mod beam;
pub mod bemos;
pub mod bg;
pub mod bgn;
pub mod bgn3;
pub mod bird;
pub mod bita;
pub mod bitem;
pub mod bl;
pub mod bmdhand;
pub mod bodies;
pub mod boko;
pub mod bomb;
pub mod bombflower;
pub mod boomerang;
pub mod branch;
pub mod bscurtain;
pub mod buoybarrel;
pub mod buoyrace;
pub mod bwd;
pub mod bwdg;
pub mod bwds;
pub mod cafelmp;
pub mod cam_bump;
pub mod cam_engine;
pub mod cam_event;
pub mod cam_follow;
pub mod cam_lockon;
pub mod cam_room;
pub mod cam_style;
pub mod cam_tp_engines;
pub mod cam_type;
pub mod camera;
pub mod canon;
pub mod canon2;
pub mod carry;
pub mod chardata;
pub mod chest;
pub mod chuchu;
pub mod cleared;
pub mod clock;
pub mod collision;
pub mod combat;
pub mod coming;
pub mod coming2;
pub mod coming3;
pub mod contact;
pub mod contact_hit;
pub mod contact_run;
pub mod dai;
pub mod daiocta;
pub mod daioeye;
pub mod damage;
pub mod damage_fx;
pub mod damage_resolve;
pub mod daynight;
pub mod death;
pub mod deku_leaf;
pub mod demo;
pub mod demo00;
pub mod demodk;
pub mod demokmm;
pub mod dmgroom;
pub mod doguud;
pub mod door;
pub mod dr2;
pub mod dragon;
pub mod drift;
pub mod dummy;
pub mod eayogn;
pub mod ebomzo;
pub mod enemy;
pub mod env_light;
pub mod ep;
pub mod esa;
pub mod esekh;
pub mod eskban;
pub mod event;
pub mod event_manager;
pub mod events;
pub mod evsw;
pub mod fade;
pub mod fallrock;
pub mod fan;
pub mod ff;
pub mod fgmahou;
pub mod figure;
pub mod fire;
pub mod firewall;
pub mod flags;
pub mod flame;
pub mod floormaster;
pub mod frame;
pub mod ftree;
pub mod ganon_form3;
pub mod gaship;
pub mod gaship2;
pub mod gbed;
pub mod ghostship;
pub mod gnbtaki;
pub mod gntakie;
pub mod gntakis;
pub mod goal_flag;
pub mod gohdan;
pub mod gohma;
pub mod grid;
pub mod ground;
pub mod ground_code;
pub mod gryw;
pub mod gtaki;
pub mod guard;
pub mod gull;
pub mod gy_ctrl;
pub mod hami2;
pub mod hami3;
pub mod hami4;
pub mod hammer;
pub mod hammerhit;
pub mod hbrf1;
pub mod hcbh;
pub mod health;
pub mod helmaroc;
pub mod hfuck1;
pub mod hhyu;
pub mod himo3;
pub mod hitobj;
pub mod hlift;
pub mod hmlif;
pub mod hole;
pub mod homen;
pub mod hookshot;
pub mod hop;
pub mod hotfloor;
pub mod hsh;
pub mod htobi3;
pub mod hys;
pub mod iball;
pub mod ice;
pub mod iceisland;
pub mod ikari;
pub mod intent;
pub mod inventory;
pub mod isle_timer;
pub mod item;
pub mod item_use;
pub mod ivan;
pub mod jbaba;
pub mod jnt_hit;
pub mod kamome2;
pub mod lbridge;
pub mod majuu_flag;
pub mod npc_nz;
pub mod nzg;
pub mod obj_doguu;
pub mod obj_eff;
pub mod obj_hha;
pub mod obj_mmrr;
pub mod pirate_flag;
pub mod shand;
pub mod tag_hint;
pub mod tag_md_cb;
pub mod toge;
pub mod toripost;
pub mod touseki;
pub mod zouk;
pub const FLOORMASTER_ARCHIVE: &str = "fm";
/// `fm.arc`'s body entry. Its other `bdl` is `ypit00`, the pit it drops into, which has three
/// joints against the body's sixteen, so the entry name is what tells them apart.
pub const FLOORMASTER_MODEL_ENTRY: &str = "fm.bdl";
pub mod andsw0;
pub mod andsw2;
pub mod event_cut;
pub mod hjump;
pub mod icelift;
pub mod jpa;
pub mod jpa_bank;
pub mod jstudio;
pub mod jump;
pub mod kaji;
pub mod kalle_demos;
pub mod kamome;
pub mod kanat;
pub mod kanban;
pub mod kantera;
pub mod ki;
pub mod kita;
pub mod klft;
pub mod kmon;
pub mod kn;
pub mod koisi;
pub mod kokiie;
pub mod komore;
pub mod ktaruo;
pub mod kytag00;
pub mod kytag01;
pub mod kytag02;
pub mod kytag03;
pub mod kytag04;
pub mod kytag05;
pub mod kytag06;
pub mod kytag07;
pub mod ladder;
pub mod lamp;
pub mod layer;
pub mod leaflift;
pub mod leaves;
pub mod lenzo;
pub mod light;
pub mod link_demo;
pub mod link_move;
pub mod link_proc;
pub mod lock;
pub mod lpalm;
pub mod lstair;
pub mod lwood;
pub mod machine;
pub mod magic_armor;
pub mod magma;
pub mod magrock;
pub mod makar;
pub mod marlon;
pub mod mbdoor;
pub mod mdoor;
pub mod medli;
pub mod merchant;
pub mod mflft;
pub mod mgboard;
pub mod mjdoor;
pub mod mkanoke;
pub mod mkiek;
pub mod mmusic;
pub mod molgera;
pub mod morth;
pub mod movebox;
pub mod mozo;
pub mod msdan;
pub mod msdan2;
pub mod msdansb;
pub mod msdansub2;
pub mod msg;
pub mod mswing;
pub mod mtest;
pub mod nh;
pub mod npc_ac1;
pub mod npc_ah;
pub mod npc_aj1;
pub mod npc_bj1;
pub mod npc_bmcon1;
pub mod npc_bms1;
pub mod npc_bmsw;
pub mod npc_btsw;
pub mod npc_btsw2;
pub mod npc_co1;
pub mod npc_de1;
pub mod npc_ds1;
pub mod npc_fa1;
pub mod npc_gk1;
pub mod npc_gp1;
pub mod npc_hi1;
pub mod npc_ho;
pub mod npc_jb1;
pub mod npc_kf1;
pub mod npc_kg1;
pub mod npc_kg2;
pub mod npc_kk1;
pub mod npc_km1;
pub mod npc_ko1;
pub mod npc_kp1;
pub mod npc_mt;
pub mod npc_ob1;
pub mod npc_p1;
pub mod npc_p2;
pub mod npc_pf1;
pub mod npc_pm1;
pub mod npc_sarace;
pub mod npc_tc;
pub mod npc_tt;
pub mod npc_uk;
pub mod npc_ym1;
pub mod npc_yw1;
pub mod npc_zk1;
pub mod nz;
pub mod obj_akabe;
pub mod obj_correct;
pub mod obj_ekskz;
pub mod obj_htetu1;
pub mod obj_itnak;
pub mod obj_mkie;
pub mod obj_nest;
pub mod obj_paper;
pub mod obj_rcloud;
pub mod obj_swheavy;
pub mod objtime;
pub mod ohatch;
pub mod ojtree;
pub mod omensmk;
pub mod oq;
pub mod otble;
pub mod part_btk;
pub mod particle;
pub mod path;
pub mod pause;
pub mod pbco;
pub mod pbka;
pub mod pedestal;
pub mod ph;
pub mod phantom_ganon;
pub mod pickup;
pub mod pirateship;
pub mod plant;
pub mod player;
pub mod player_pose;
pub mod player_status;
pub mod pscnchg;
pub mod pt;
pub mod puppet_ganon;
pub mod pushable;
pub mod pw;
pub mod qdghd;
pub mod qtkhd;
pub mod quake;
pub mod raft;
pub mod rectangle;
pub mod redead;
pub mod registry;
pub mod retag;
pub mod rflw;
pub mod rforce;
pub mod ritem;
pub mod rockfall;
pub mod rohat;
pub mod roll;
pub mod roten;
pub mod sage;
pub mod salvage;
pub mod salvage_tbox;
pub mod sbox;
pub mod scenechange;
pub mod scenery;
pub mod schedule;
pub mod scope;
pub mod sea;
pub mod seafight;
pub mod search;
pub mod seatag;
pub mod select;
pub mod servant;
pub mod shadow;
pub mod shape;
pub mod shelf;
pub mod ship;
pub mod shmrgrd;
pub mod shop;
pub mod shutter2;
pub mod sie_flag;
pub mod sitem;
pub mod sk2;
pub mod smtoge;
pub mod snap;
pub mod spcitem;
pub mod spin;
pub mod spotbox;
pub mod ss;
pub mod sss;
pub mod ssturu;
pub mod stage_data;
pub mod stair;
pub mod stalfos;
pub mod statue;
pub mod steamtag;
pub mod stone;
pub mod stream;
pub mod swatk;
pub mod swc00;
pub mod swflat;
pub mod swhammer;
pub mod swhit0;
pub mod swim;
pub mod switem;
pub mod swlight;
pub mod swpropeller;
pub mod swpush;
pub mod swtact;
pub mod swtdoor;
pub mod syan;
pub mod table;
pub mod tact;
pub mod tag;
pub mod tag_kf1;
pub mod tag_msg;
pub mod tag_volcano;
pub mod tagba1;
pub mod tagetc;
pub mod tagkb;
pub mod tagkk1;
pub mod taglight;
pub mod tagmk;
pub mod talk;
pub mod tama;
pub mod tapestry;
pub mod tbox;
pub mod tenmado;
pub mod tide;
pub mod tingle;
pub mod tntrap;
pub mod torch;
pub mod tori_flag;
pub mod tornado;
pub mod tpota;
pub mod transition;
pub mod trap;
pub mod trapdoor;
pub mod tribox;
pub mod tsubo;
pub mod turu;
pub mod usovmc;
pub mod vdora;
pub mod vds;
pub mod vfan;
pub mod vgnfd;
pub mod vibration;
pub mod vmc;
pub mod vmsdz;
pub mod vmsms;
pub mod volcano;
pub mod vrbox;
pub mod vrbox2;
pub mod vteng;
pub mod vtil;
pub mod vyasi;
pub mod walk;
pub mod wall;
pub mod warpf;
pub mod warpfo;
pub mod warpgn;
pub mod warphr;
pub mod warpmj;
pub mod warpt;
pub mod warship;
pub mod water;
pub mod waterfall;
pub mod wbird;
pub mod weather;
pub mod weight;
pub mod wind;
pub mod windmill;
pub mod wlvtag;
pub mod woodbox;
pub mod xfuta;
pub mod xtower;
pub mod yboil;
pub mod ygawa;
pub mod ygcwp;
pub mod ygush;
pub mod ykgr;
pub mod ylzou;
pub mod zelda;
pub mod zunari;

use bevy_ecs::prelude::*;
use glam::Vec3;
use repame_sim::Sim;

/// Per-tick pipeline order: input read, process execute, frame counters.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WwSimSet {
    Input,
    Execute,
    After,
}

/// The per-record create conditions every spawn source shares: `fopAcM_create`
/// runs the same `_create` path for stage and room records (`f_op_actor_mng.cpp:154-168`).
pub(crate) fn create_ok(world: &World, source: &crate::dzs::StageActor) -> bool {
    let stage = world
        .get_resource::<area::StageName>()
        .map(|stage| stage.0.clone())
        .unwrap_or_default();
    let collect = *world.resource::<flags::Collect>();
    let stories = *world.resource::<flags::StoryBits>();
    let day = world.resource::<daynight::DayNight>().is_day();
    if bird::is_bird(&source.name) && !bird::spawn_ok(source.parameters, &collect, &stories, day) {
        return false;
    }
    if medli::is_medli(&source.name)
        && !medli::create_ok(&stories, &stage, collect.test(0, medli::COLLECT_MEDLI_ITEM))
    {
        return false;
    }
    if makar::is_makar(&source.name)
        && !makar::Makar::stage_ok(
            source.parameters,
            world.resource::<inventory::Equipped>(),
            world.resource::<flags::Collect>(),
            world.resource::<flags::StoryBits>(),
            &stage,
        )
    {
        return false;
    }
    // `daWarpmj_c::_create` (`d_a_warpmj.cpp:77`): `if
    // (!dComIfGs_isEventBit(dSv_event_flag_c::UNK_3D02)) return cPhs_ERROR_e;`
    // RULE 11c passes 0x3D02 (`d_save_event_flag.inc:471`) straight to `StoryBits::test`.
    if warpmj::is_warpmj(&source.name) && !stories.test(warpmj::EVENT_BIT_APPEARED) {
        return false;
    }
    true
}

pub(crate) fn spawn_actors(world: &mut World, tables: &crate::dzs::StageTables) {
    let stage = tables.name().to_owned();
    let mut spawned: Vec<Entity> = Vec::new();
    let zones = *world.resource::<flags::ZoneActors>();
    let collect = *world.resource::<flags::Collect>();
    let stories = *world.resource::<flags::StoryBits>();
    let day = world.resource::<daynight::DayNight>().is_day();
    for source in tables.actors() {
        // `dStage_actorInit` skips an actor whose `(setID, room)` bit is already on
        // (`d_stage.cpp:1695`, `dComIfGs_isActor` -> `d_save.cpp:1685-1700`), so an actor that
        // already ran its course - a defeated Chuchu, a burnt barrel - does not come back.
        if zones.is_done(source.room, source.set_id) {
            continue;
        }
        if !create_ok(world, source) {
            continue;
        }
        spawned.push(spawn_actor(world, source));
    }
    bodies::attach(world, &spawned);
}

pub(crate) fn spawn_actor(world: &mut World, source: &crate::dzs::StageActor) -> Entity {
    let actor = actor::Actor {
        name: source.name.clone(),
        parameters: source.parameters,
        pos: Vec3::from_array(source.pos),
        angle: source.angle,
        // `fopAcM_create` seeds both home angles and `shape_angle` from the
        // placement record (`tww/src/f_op/f_op_actor.cpp:274`, wwhd
        // `wwhd_src/f_op/f_op_actor.cpp:192`), so a placed actor's model
        // faces its authored yaw before any system turns it.
        shape_angle: source.angle,
        attn_index: if npc_ah::is_npc_ah(&source.name) {
            // `d_a_npc_ah.cpp:282`: the sister's talk distance row.
            0xA7
        } else {
            // Each row is the actor's own `attention_info.distances[fopAc_Attn_TYPE_TALK_e]`
            // from its create function.
            match source.name.as_str() {
                "Ls1" => 0xA9,
                "Ba1" => 0x1B,
                // `d_a_npc_p1.cpp:1046,1067,1079`: P1B and P1C share 0xAA,
                // the remaining type uses 0xAB.
                "P1b" | "P1c" => 0xAA,
                "P1a" => 0xAB,
                "Ac1" => 0xA9,
                "Apzl" => 0x28,
                "Bmsw" => 0xAA,
                "Btsw" => 0x6F,
                "Btsw2" => 0xAB,
                "Co1" => 0x46,
                "Figure" => 0xA8,
                "Gp1" => 0xAB,
                "Hi1" => 0xA9,
                "Ho" => 0x6F,
                "HyoiKam" => 0x26,
                "Km1" => 0xAB,
                "Kmon" => 0x6E,
                "Md1" => 0x21,
                "Mk" | "Mk2" => 0xA9,
                "Mn" => 0xAA,
                "Mt" => 0x6E,
                "NpcNz" => 0xB1,
                "NpcSo" => 0x22,
                "Pf1" => 0xA9,
                "Po" => 0xAD,
                "RotenA" | "RotenB" | "RotenC" => 0xAA,
                "TagPo" => 0x23,
                "Tt" => 0xAB,
                "UkB" | "UkB2" | "UkC" | "UkC2" | "UkD" | "UkD2" => 0xA9,
                "VmcBS" => 0xA7,
                // `d_a_npc_auction.cpp:442-446`: `mNpcNo` 0 (the only argument any
                // creator passes here) takes 0xAD, others 0xA9.
                "Auction" => 0xAD,
                _ => 5,
            }
        },
        scale: Vec3::from_array(source.scale),
        set_id: source.set_id,
        room: source.room,
        ..Default::default()
    };
    if source.name == ship::SHIP_ACTOR {
        world
            .spawn((actor, ship::Ship::default(), ship::Crane::default()))
            .id()
    } else if salvage_tbox::is_salvage_tbox(&source.name) {
        salvage_tbox::spawn(world, source)
    } else if andsw0::is_andsw0(&source.name) {
        andsw0::spawn(world, source)
    } else if andsw2::is_andsw2(&source.name) {
        andsw2::spawn(world, source)
    } else if obj_nest::is_obj_nest(&source.name) {
        obj_nest::spawn(world, source)
    } else if obj_paper::is_obj_paper(&source.name) {
        obj_paper::spawn(world, source)
    } else if obj_rcloud::is_obj_rcloud(&source.name) {
        obj_rcloud::spawn(world, source)
    } else if sie_flag::is_sie_flag(&source.name) {
        sie_flag::spawn(world, source)
    } else if tori_flag::is_tori_flag(&source.name) {
        tori_flag::spawn(world, source)
    } else if source.name == enemy::ENEMY_ACTOR {
        let (state, hit_points) = enemy::spawn(source.parameters, source.angle[1]);
        world
            .spawn((
                actor,
                state,
                hit_points,
                enemy::Hurt::default(),
                combat::HitGate::default(),
            ))
            .id()
    } else if source.name == enemy::LANCE_ACTOR {
        if let Some((state, hit_points)) = enemy::spawn_lance(source.parameters, source.angle[1]) {
            world
                .spawn((
                    actor,
                    state,
                    hit_points,
                    enemy::Hurt::default(),
                    combat::HitGate::default(),
                ))
                .id()
        } else {
            world.spawn(actor).id()
        }
    } else if source.name == warship::SHIP_ACTOR
        && warship::is_switched(source.parameters, source.angle[0], world.resource())
    {
        world
            .spawn((actor, warship::spawn(source.angle[1], source.parameters)))
            .id()
    } else if source.name == fire::FIRE_ACTOR {
        world
            .spawn((actor, fire::spawn(source.parameters, world.resource())))
            .id()
    } else if ftree::is_ftree(&source.name) {
        let tree = ftree::FTree::spawn(source.parameters, &actor);
        world.spawn((actor, tree)).id()
    } else if beam::is_beam(&source.name) {
        let beam = beam::Beam::spawn(source.parameters, &actor);
        world.spawn((actor, beam)).id()
    } else if source.name == gull::GULL_ACTOR {
        let state = gull::Gull::spawn(source.parameters, &actor);
        world.spawn((actor, state)).id()
    } else if source.name == cleared::CLEARED_ACTOR {
        world
            .spawn((
                actor,
                cleared::spawn(source.parameters, world.resource(), source.room as i32),
            ))
            .id()
    } else if source.name == balloon::BALLOON_ACTOR {
        let (state, hit_points) = balloon::spawn(source.parameters);
        world
            .spawn((
                actor,
                state,
                hit_points,
                enemy::Hurt::default(),
                combat::HitGate::default(),
                carry::Carryable::Boss,
            ))
            .id()
    } else if nh::is_nh(&source.name) {
        let firefly = nh::Nh::spawn(source.parameters, actor.pos);
        world.spawn((actor, firefly)).id()
    } else if tbox::is_tbox(&source.name) {
        let box_ = tbox::Tbox::spawn(
            source.parameters,
            source.angle[0],
            world.resource::<chest::Chests>(),
            world.resource::<flags::Switches>(),
        );
        world.spawn((actor, box_)).id()
    } else if pickup::is_pickup(&source.name) {
        world
            .spawn((actor, pickup::Pickup::spawn(source.parameters)))
            .id()
    } else if source.name == talk::TALK_ACTOR {
        let speaker = talk::Talk::new(talk::message(source.angle[0]), source.room);
        world.spawn((actor, speaker)).id()
    } else if lenzo::is_lenzo(&source.name) {
        let shopkeeper = lenzo::Lenzo::spawn(source.parameters);
        world.spawn((actor, shopkeeper)).id()
    } else if armos::is_armos(&source.name) {
        let statue = armos::Armos::spawn(source.parameters);
        if statue.present(world.resource::<flags::Switches>()) {
            world.spawn((actor, statue)).id()
        } else {
            world.spawn(actor).id()
        }
    } else if zunari::is_zunari(&source.name) {
        let stall = zunari::Zunari::spawn(source.parameters);
        world.spawn((actor, stall)).id()
    } else if chuchu::is_chuchu(&source.name) {
        let slime = chuchu::Chuchu::spawn(source.parameters);
        world.spawn((actor, slime)).id()
    } else if merchant::is_merchant(&source.name) {
        let trader = merchant::Merchant::spawn(source.parameters);
        world.spawn((actor, trader)).id()
    } else if makar::is_makar(&source.name) {
        let sage3 = makar::Makar::spawn(source.parameters);
        world.spawn((actor, sage3)).id()
    } else if medli::is_medli(&source.name) {
        let sage2 = medli::Medli::spawn(source.parameters);
        world.spawn((actor, sage2)).id()
    } else if aryll::is_aryll(&source.name) {
        let seer = aryll::Aryll::spawn(source.parameters);
        world.spawn((actor, seer, lock::AttentionTarget)).id()
    } else if helmaroc::is_helmaroc(&source.name) {
        let bird = helmaroc::Helmaroc::spawn(source.parameters);
        world.spawn((actor, bird)).id()
    } else if ba1::is_ba1(&source.name) {
        let grandma = ba1::Ba1::spawn(source.parameters);
        world.spawn((actor, grandma, lock::AttentionTarget)).id()
    } else if floormaster::is_floormaster(&source.name) {
        let robot = floormaster::Floormaster::spawn(source.parameters);
        match crate::assets::load_actor_joints_entry(FLOORMASTER_ARCHIVE, FLOORMASTER_MODEL_ENTRY) {
            Some(bind_pose) => {
                let colliders = jnt_hit::JntHit::new(&jnt_hit::floormaster_colliders(), &bind_pose);
                world.spawn((actor, robot, colliders)).id()
            }
            None => world.spawn((actor, robot)).id(),
        }
    } else if gohdan::is_gohdan(&source.name) {
        let boss = gohdan::Gohdan::spawn(source.parameters);
        world.spawn((actor, boss)).id()
    } else if gohma::is_gohma(&source.name) {
        let boss = gohma::Gohma::spawn(source.parameters);
        world.spawn((actor, boss)).id()
    } else if phantom_ganon::is_phantom_ganon(&source.name) {
        let boss = phantom_ganon::PhantomGanon::spawn(source.parameters);
        world.spawn((actor, boss)).id()
    } else if puppet_ganon::is_puppet_ganon(&source.name) {
        let boss = puppet_ganon::PuppetGanon::spawn(source.parameters);
        world.spawn((actor, boss)).id()
    } else if ivan::is_ivan(&source.name) {
        let ivan = ivan::Ivan::spawn(source.parameters);
        world.spawn((actor, ivan)).id()
    } else if morth::is_morth(&source.name) {
        let morth = morth::Morth::spawn(source.parameters);
        world.spawn((actor, morth)).id()
    } else if ks::is_ks(&source.name) {
        let ghost = ks::Ks::spawn(source.parameters);
        world.spawn((actor, ghost)).id()
    } else if dr2::is_dr2(&source.name) {
        let a = dr2::Dr2::spawn(source.parameters);
        world.spawn((actor, a)).id()
    } else if bmdhand::is_bmdhand(&source.name) {
        let t = bmdhand::Bmdhand::spawn(source.parameters);
        world.spawn((actor, t)).id()
    } else if obj_doguu::is_obj_doguu(&source.name) {
        let v = obj_doguu::ObjDoguu::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if sss::is_sss(&source.name) {
        let v = sss::Sss::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if tag_hint::is_tag_hint(&source.name) {
        let v = tag_hint::TagHint::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if tag_md_cb::is_tag_md_cb(&source.name) {
        let v = tag_md_cb::TagMdCb::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if obj_hha::is_obj_hha(&source.name) {
        let a = obj_hha::ObjHha::spawn(source.parameters);
        world.spawn((actor, a)).id()
    } else if title::is_title(&source.name) {
        let v = title::Title::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if shand::is_shand(&source.name) {
        let a = shand::Shand::spawn(source.parameters);
        world.spawn((actor, a)).id()
    } else if pirate_flag::is_pirate_flag(&source.name) {
        let v = pirate_flag::PirateFlag::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if obj_eff::is_obj_eff(&source.name) {
        let a = obj_eff::ObjEff::spawn(source.parameters);
        world.spawn((actor, a)).id()
    } else if fgmahou::is_fgmahou(&source.name) {
        let orb = fgmahou::FgMahou::spawn(source.parameters);
        world.spawn((actor, orb)).id()
    } else if obj_mmrr::is_obj_mmrr(&source.name) {
        let m = obj_mmrr::ObjMmrr::spawn(source.parameters);
        world.spawn((actor, m)).id()
    } else if kamome2::is_kamome2(&source.name) {
        let v = kamome2::Kamome2::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if kalle_demos::is_kalle_demos(&source.name) {
        let kalleDemos = kalle_demos::KalleDemos::spawn(source.parameters);
        world.spawn((actor, kalleDemos)).id()
    } else if acorn_leaf::is_acorn_leaf(&source.name) {
        acorn_leaf::spawn(world, source)
    } else if tag_volcano::is_tag_volcano(&source.name) {
        tag_volcano::spawn(world, source)
    } else if obj_akabe::is_akabe(&source.name) {
        obj_akabe::spawn(world, source)
    } else if gy_ctrl::is_gy_ctrl(&source.name) {
        gy_ctrl::spawn(world, source)
    } else if salvage::is_salvage(&source.name) {
        world
            .spawn((
                actor,
                salvage::Salvage::default(),
                salvage::Scale(glam::Vec3::from_array(source.scale)),
            ))
            .id()
    } else if tag_msg::is_tag_msg(&source.name) {
        tag_msg::spawn(world, source)
    } else if kytag00::is_kytag00(&source.name) {
        kytag00::spawn(world, source)
    } else if agbsw0::is_agbsw0(&source.name) {
        let agbsw0 = agbsw0::Agbsw0::spawn(source.parameters);
        world.spawn((actor, agbsw0)).id()
    } else if npc_tc::is_npc_tc(&source.name) {
        let npcTc = npc_tc::NpcTc::spawn(source.parameters);
        world.spawn((actor, npcTc)).id()
    } else if movebox::is_movebox(&source.name) {
        let movebox = movebox::Movebox::spawn(source.parameters);
        world.spawn((actor, movebox)).id()
    } else if npc_bmsw::is_npc_bmsw(&source.name) {
        let npcBmsw = npc_bmsw::NpcBmsw::spawn(source.parameters);
        world.spawn((actor, npcBmsw)).id()
    } else if auction::is_auction(&source.name) {
        let auction = auction::Auction::spawn(source.parameters);
        world.spawn((actor, auction)).id()
    } else if kamome::is_kamome(&source.name) {
        let kamome = kamome::Kamome::spawn(source.parameters);
        world.spawn((actor, kamome)).id()
    } else if npc_mt::is_npc_mt(&source.name) {
        let npcMt = npc_mt::NpcMt::spawn(source.parameters);
        world.spawn((actor, npcMt)).id()
    } else if npc_p1::is_npc_p1(&source.name) {
        let npcP1 = npc_p1::NpcP1::spawn(source.parameters);
        world.spawn((actor, npcP1)).id()
    } else if npc_p2::is_npc_p2(&source.name) {
        let npcP2 = npc_p2::NpcP2::spawn(
            source.parameters,
            glam::Vec3::from_array(source.pos),
            source.angle[1],
        );
        world.spawn((actor, npcP2)).id()
    } else if amos_knight::is_amos_knight(&source.name) {
        let amosKnight = amos_knight::AmosKnight::spawn(source.parameters);
        world.spawn((actor, amosKnight)).id()
    } else if ganon_form3::is_ganon_form3(&source.name) {
        let ganonForm3 = ganon_form3::GanonForm3::spawn(source.parameters);
        world.spawn((actor, ganonForm3)).id()
    } else if npc_btsw::is_npc_btsw(&source.name) {
        let btsw = npc_btsw::NpcBtsw::spawn(source.parameters);
        world.spawn((actor, btsw)).id()
    } else if apzl::is_apzl(&source.name) {
        let v = apzl::Apzl::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if bwds::is_bwds(&source.name) {
        let v = bwds::Bwds::spawn(source.parameters);
        world.spawn((actor, v, carry::Carryable::Boss)).id()
    } else if npc_nz::is_npc_nz(&source.name) {
        let v = npc_nz::NpcNz::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if npc_ho::is_npc_ho(&source.name) {
        let v = npc_ho::NpcHo::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if npc_hi1::is_npc_hi1(&source.name) {
        let v = npc_hi1::NpcHi1::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if npc_fa1::is_npc_fa1(&source.name) {
        let v = npc_fa1::NpcFa1::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if bita::is_bita(&source.name) {
        world
            .spawn((actor, bita::Bita::spawn(source.parameters)))
            .id()
    } else if lwood::is_lwood(&source.name) {
        world
            .spawn((actor, lwood::Lwood::spawn(source.parameters)))
            .id()
    } else if lpalm::is_lpalm(&source.name) {
        world
            .spawn((actor, lpalm::Lpalm::spawn(source.parameters)))
            .id()
    } else if ojtree::is_ojtree(&source.name) {
        world
            .spawn((actor, ojtree::Ojtree::spawn(source.parameters)))
            .id()
    } else if canon2::is_canon2(&source.name) {
        world.spawn((actor, canon2::Canon2::spawn())).id()
    } else if ep::is_ep(&source.name) {
        let v = ep::Ep::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if esa::is_esa(&source.name) {
        world
            .spawn((actor, esa::Esa::spawn(source.parameters)))
            .id()
    } else if iceisland::is_iceisland(&source.name) {
        world
            .spawn((actor, iceisland::Iceisland::spawn(source.parameters)))
            .id()
    } else if hbrf1::is_hbrf1(&source.name) {
        let lift = hbrf1::Hbrf1::spawn(source.parameters, actor.pos);
        world.spawn((actor, lift)).id()
    } else if shutter2::is_shutter2(&source.name) {
        let v = shutter2::Shutter2::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if aygr::is_aygr(&source.name) {
        world
            .spawn((actor, aygr::Aygr::spawn(source.parameters)))
            .id()
    } else if auzu::is_auzu(&source.name) {
        let v = auzu::Auzu::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if lbridge::is_lbridge(&source.name) {
        let v = lbridge::Lbridge::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if tornado::is_tornado(&source.name) {
        let v = tornado::Tornado::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if toge::is_toge(&source.name) {
        let v = toge::Toge::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if hole::is_hole(&source.name) {
        let v = hole::Hole::spawn(source.parameters, actor.angle[2]);
        world.spawn((actor, v)).id()
    } else if msdansub2::is_msdansub2(&source.name) {
        let tread = msdansub2::MsdanSub2::spawn(source.parameters);
        world.spawn((actor, tread)).id()
    } else if vrbox2::is_vrbox2(&source.name) {
        world
            .spawn((actor, vrbox2::Vrbox2::spawn(source.parameters)))
            .id()
    } else if buoyrace::is_buoyrace(&source.name) {
        let float = buoyrace::BuoyRace::spawn(source.parameters);
        world.spawn((actor, float)).id()
    } else if swpropeller::is_swpropeller(&source.name) {
        let v = swpropeller::SwPropeller::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if ohatch::is_ohatch(&source.name) {
        let v = ohatch::Ohatch::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if ff::is_ff(&source.name) {
        world.spawn((actor, ff::Ff::spawn(source.parameters))).id()
    } else if leaflift::is_olift(&source.name) {
        world
            .spawn((actor, leaflift::Olift::spawn(source.parameters)))
            .id()
    } else if hlift::is_hlift(&source.name) {
        world
            .spawn((actor, hlift::Hlift::spawn(source.parameters)))
            .id()
    } else if swflat::is_swflat(&source.name) {
        world
            .spawn((actor, swflat::Swflat::spawn(source.parameters)))
            .id()
    } else if balancelift::is_balancelift(&source.name) {
        world
            .spawn((actor, balancelift::Balancelift::spawn(source.parameters)))
            .id()
    } else if light::is_light(&source.name) {
        world.spawn((actor, light::Light::spawn())).id()
    } else if lstair::is_lstair(&source.name) {
        world
            .spawn((actor, lstair::Lstair::spawn(source.parameters)))
            .id()
    } else if mtest::is_mtest(&source.name) {
        world
            .spawn((actor, mtest::Mtest::spawn(source.parameters)))
            .id()
    } else if dai::is_dai(&source.name) {
        world
            .spawn((actor, dai::Dai::spawn(source.parameters)))
            .id()
    } else if agb::is_agb(&source.name) {
        world
            .spawn((actor, agb::Agb::spawn(source.parameters)))
            .id()
    } else if grid::is_grid(&source.name) {
        world
            .spawn((actor, grid::Grid::spawn(source.parameters)))
            .id()
    } else if himo3::is_himo3(&source.name) {
        world
            .spawn((actor, himo3::Himo3::spawn(source.parameters)))
            .id()
    } else if warpf::is_warpf(&source.name) {
        world
            .spawn((actor, warpf::Warpf::spawn(source.parameters)))
            .id()
    } else if demo00::is_demo00(&source.name) {
        world
            .spawn((actor, demo00::Demo00::spawn(source.parameters)))
            .id()
    } else if obj_correct::is_obj_correct(&source.name) {
        let v = obj_correct::ObjCorrect::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if obj_ekskz::is_ekskz(&source.name) {
        obj_ekskz::spawn(world, source)
    } else if obj_htetu1::is_htetu1(&source.name) {
        obj_htetu1::spawn(world, source)
    } else if obj_itnak::is_itnak(&source.name) {
        obj_itnak::spawn(world, source)
    } else if obj_swheavy::is_obj_swheavy(&source.name) {
        let v = obj_swheavy::SwHeavy::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if obj_mkie::is_obj_mkie(&source.name) {
        let v = obj_mkie::ObjMkie::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if swhit0::is_swhit0(&source.name) {
        let v = swhit0::SwHit0::spawn(
            source.parameters,
            source.angle,
            world.resource::<flags::Switches>(),
        );
        world.spawn((actor, v)).id()
    } else if pedestal::is_pedestal(&source.name) {
        let v = pedestal::Pedestal::spawn(source.parameters, &source.name);
        world.spawn((actor, v)).id()
    } else if warphr::is_warphrule(&source.name) {
        let v = warphr::WarpRule::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if coming3::is_coming3(&source.name) {
        world.spawn((actor, coming3::Coming3::spawn())).id()
    } else if vmc::is_vmc(&source.name) {
        let v = vmc::Vmc::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if kui::is_kui(&source.name) {
        world
            .spawn((actor, kui::Kui::spawn(source.parameters)))
            .id()
    } else if warpdm20::is_warp_dm20(&source.name) {
        world.spawn((actor, warpdm20::WarpDm20::spawn())).id()
    } else if coming::is_coming(&source.name) {
        world
            .spawn((actor, coming::Coming::spawn(source.parameters)))
            .id()
    } else if ferris::is_ferris(&source.name) {
        world
            .spawn((actor, ferris::Ferris::spawn(source.parameters)))
            .id()
    } else if sail::is_sail(&source.name) {
        world.spawn((actor, sail::Sail::spawn())).id()
    } else if coming2::is_coming2(&source.name) {
        let (yaw, pos) = (actor.angle[1], actor.pos);
        world.spawn((actor, coming2::Coming2::spawn(yaw, pos))).id()
    } else if zouk::is_zouk(&source.name) {
        world.spawn((actor, zouk::Zouk::spawn())).id()
    } else if warpls::is_warpls(&source.name) {
        world
            .spawn((actor, warpls::Warpls::spawn(source.parameters)))
            .id()
    } else if mshokki::is_mshokki(&source.name) {
        world
            .spawn((actor, mshokki::Mshokki::spawn(source.parameters)))
            .id()
    } else if dk::is_dk(&source.name) {
        world.spawn((actor, dk::Dk::spawn(source.parameters))).id()
    } else if arrowlight::is_arrowlight(&source.name) {
        world.spawn((actor, arrowlight::ArrowLight::spawn())).id()
    } else if eskban::is_eskban(&source.name) {
        let v = eskban::Eskban::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if sbox::is_sbox(&source.name) {
        world.spawn((actor, sbox::Sbox::spawn())).id()
    } else if tagetc::is_tagetc(&source.name) {
        world
            .spawn((actor, tagetc::TagEtc::spawn(source.parameters)))
            .id()
    } else if waterfall::is_waterfall(&source.name) {
        world
            .spawn((
                actor,
                waterfall::Waterfall::spawn(source.parameters, &actor),
            ))
            .id()
    } else if warpmj::is_warpmj(&source.name) {
        world
            .spawn((actor, warpmj::Warpmj::spawn(source.parameters)))
            .id()
    } else if warpgn::is_warpgn(&source.name) {
        world
            .spawn((actor, warpgn::Warpgn::spawn(source.parameters)))
            .id()
    } else if dekuitem::is_dekuitem(&source.name) {
        let v = dekuitem::DekuItem::spawn(source.parameters, world.resource::<flags::EventFlags>());
        world.spawn((actor, v)).id()
    } else if ospbox::is_ospbox(&source.name) {
        world
            .spawn((actor, ospbox::Ospbox::spawn(source.parameters)))
            .id()
    } else if icelift::is_icelift(&source.name) {
        let background = icelift::Icelift::archive_name(source.parameters)
            .and_then(crate::assets::load_actor_collision);
        let tris = background
            .as_ref()
            .map(|background| background.triangles().collect())
            .unwrap_or_default();
        world
            .spawn((
                actor,
                icelift::Icelift::spawn(source.parameters, background.as_ref()),
                collision::MovingBg { tris },
            ))
            .id()
    } else if tribox::is_tribox(&source.name) {
        let block = tribox::Tribox::spawn(source.parameters, &actor);
        world.spawn((actor, block)).id()
    } else if tag_kf1::TAG_KF1_ACTORS.contains(&source.name.as_str()) {
        world.spawn((actor, tag_kf1::TagKf1::spawn())).id()
    } else if tntrap::is_tntrap(&source.name) {
        world
            .spawn((actor, tntrap::Trap::spawn(source.parameters)))
            .id()
    } else if trap::is_trap(&source.name) {
        world
            .spawn((actor, trap::Trap::spawn(source.parameters)))
            .id()
    } else if machine::is_machine(&source.name) {
        world
            .spawn((actor, machine::Machine::spawn(source.parameters)))
            .id()
    } else if drift::is_drift(&source.name) {
        world
            .spawn((actor, drift::Drift::spawn(source.parameters)))
            .id()
    } else if bg::is_bg(&source.name) {
        world.spawn((actor, bg::Bg::spawn())).id()
    } else if kokiie::is_kokiie(&source.name) {
        world
            .spawn((actor, kokiie::Kokiie::spawn(source.parameters)))
            .id()
    } else if mdoor::is_mdoor(&source.name) {
        let cage = mdoor::Mdoor::spawn(
            source.parameters,
            world.resource::<event::EventList>(),
            world.resource::<flags::EventFlags>(),
            world.resource::<flags::Switches>(),
        );
        // `case 1`'s else arm MUTATES the save at create time:
        // `dComIfGs_offEventBit(dSv_event_flag_c::UNK_1140)` (d_a_mdoor.cpp:141).
        if cage.kind == 1
            && !world
                .resource::<flags::EventFlags>()
                .test(mdoor::EVENT_UNK_1101)
        {
            world
                .resource_mut::<flags::EventFlags>()
                .clear(mdoor::EVENT_UNK_1140);
        }
        world.spawn((actor, cage)).id()
    } else if kantera::is_kantera(&source.name) {
        let brazier = kantera::Kantera::spawn(source.parameters);
        world.spawn((actor, brazier)).id()
    } else if tagmk::is_tagmk(&source.name) {
        let sign = tagmk::Tagmk::spawn(
            source.parameters,
            world.resource::<flags::EventFlags>(),
            world.resource::<flags::Switches>(),
        );
        world.spawn((actor, sign)).id()
    } else if hsh::is_hsh(&source.name) {
        let arg = i8::from(source.name != "Hsh");
        world
            .spawn((actor, hsh::Hsh::spawn(source.parameters, arg)))
            .id()
    } else if stair::is_stair(&source.name) {
        let v = stair::Stair::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if fan::is_fan(&source.name) {
        let v = fan::Fan::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if shelf::is_shelf(&source.name) {
        let v = shelf::Shelf::spawn(source.parameters, actor.pos, actor.angle);
        world.spawn((actor, v)).id()
    } else if arrowice::is_arrowice(&source.name) {
        let v = arrowice::ArrowIce::spawn();
        world.spawn((actor, v)).id()
    } else if knob00::is_knob00(&source.name) {
        let v = knob00::Knob00::spawn(source.parameters, actor.angle);
        world.spawn((actor, v)).id()
    } else if npc_bms1::BMS1_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_bms1::NpcBms1::spawn(&actor);
        world.spawn((actor, npc)).id()
    } else if npc_kk1::KK1_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_kk1::NpcKk1::spawn(source.parameters, &actor);
        world.spawn((actor, npc)).id()
    } else if npc_ob1::OB1_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_ob1::NpcOb1::spawn(source.parameters, &actor);
        world.spawn((actor, npc)).id()
    } else if npc_bmcon1::BMCON_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_bmcon1::Bmcon::spawn(&source.name, source.parameters, &actor);
        world.spawn((actor, npc)).id()
    } else if npc_bj1::BJ1_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_bj1::NpcBj1::spawn(&source.name, source.parameters, &actor);
        world.spawn((actor, npc)).id()
    } else if npc_ko1::KO1_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_ko1::NpcKo1::spawn(&source.name, source.parameters, &actor);
        world.spawn((actor, npc)).id()
    } else if npc_de1::DE1_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_de1::NpcDe1::spawn(&actor);
        world.spawn((actor, npc)).id()
    } else if npc_zk1::ZK1_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_zk1::NpcZk1::spawn(&actor);
        world.spawn((actor, npc)).id()
    } else if npc_pm1::PM1_ACTORS.contains(&source.name.as_str()) {
        let npc = npc_pm1::NpcPm1::spawn(&actor);
        world.spawn((actor, npc)).id()
    } else if npc_kf1::KF1_ACTORS.contains(&source.name.as_str()) {
        let v = npc_kf1::NpcKf1::spawn(source.parameters, &actor);
        world.spawn((actor, v)).id()
    } else if npc_ym1::YM1_ACTORS.contains(&source.name.as_str()) {
        let v = npc_ym1::NpcYm1::spawn(&source.name, source.parameters, &actor);
        world.spawn((actor, v)).id()
    } else if npc_sarace::SARACE_ACTORS.contains(&source.name.as_str()) {
        world.spawn((actor, npc_sarace::NpcSarace::spawn())).id()
    } else if npc_yw1::YW1_ACTORS.contains(&source.name.as_str()) {
        let v = npc_yw1::NpcYw1::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if npc_gk1::GK1_ACTORS.contains(&source.name.as_str()) {
        world.spawn((actor, npc_gk1::NpcGk1::spawn())).id()
    } else if npc_kp1::KP1_ACTORS.contains(&source.name.as_str()) {
        world.spawn((actor, npc_kp1::NpcKp1::spawn())).id()
    } else if npc_kg1::KG1_ACTORS.contains(&source.name.as_str()) {
        world.spawn((actor, npc_kg1::NpcKg1::spawn())).id()
    } else if npc_kg2::KG2_ACTORS.contains(&source.name.as_str()) {
        world.spawn((actor, npc_kg2::NpcKg2::spawn())).id()
    } else if bl::is_bl(&source.name) {
        let v = bl::Bl::spawn(source.parameters, source.angle[2]);
        world
            .spawn((actor, v, combat::HitPoints(2), enemy::Hurt::default()))
            .id()
    } else if mkanoke::is_kanoke(&source.name) {
        let v = mkanoke::Kanoke::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if hjump::is_hjump(&source.name) {
        let background = crate::assets::load_actor_collision("Hjump");
        let kind = (source.parameters & 0xF).min(1) as u8;
        let v = hjump::Hjump::spawn(kind, background.as_ref());
        world.spawn((actor, v)).id()
    } else if mswing::is_msw(&source.name) {
        let v = mswing::Mswing::spawn(&actor);
        world.spawn((actor, v)).id()
    } else if klft::is_klft(&source.name) {
        let v = klft::Klft::spawn(source.parameters, source.angle[2]);
        world.spawn((actor, v)).id()
    } else if pw::is_pw(&source.name) {
        let v = pw::Pw::spawn(source.parameters);
        world
            .spawn((actor, v, combat::HitPoints(4), enemy::Hurt::default()))
            .id()
    } else if ph::is_ph(&source.name) {
        let v = ph::Ph::spawn(source.parameters, glam::Vec3::from_array(source.scale));
        world
            .spawn((actor, v, combat::HitPoints(1), enemy::Hurt::default()))
            .id()
    } else if nz::is_nz(&source.name) {
        let v = nz::Nz::spawn(source.parameters);
        world
            .spawn((actor, v, combat::HitPoints(1), enemy::Hurt::default()))
            .id()
    } else if oq::is_oq(&source.name) {
        let v = oq::Oq::spawn(source.parameters);
        world
            .spawn((actor, v, combat::HitPoints(1), enemy::Hurt::default()))
            .id()
    } else if ss::is_ss(&source.name) {
        let v = ss::Ss::spawn(source.parameters);
        world
            .spawn((actor, v, combat::HitPoints(2), enemy::Hurt::default()))
            .id()
    } else if pt::is_pt(&source.name) {
        let v = pt::Pt::spawn(source.parameters, source.angle[0]);
        world
            .spawn((actor, v, combat::HitPoints(2), enemy::Hurt::default()))
            .id()
    } else if ki::is_ki(&source.name) {
        let v = ki::Ki::spawn(source.parameters, actor.pos);
        world
            .spawn((actor, v, combat::HitPoints(1), enemy::Hurt::default()))
            .id()
    } else if toripost::is_toripost(&source.name) {
        let v = toripost::Toripost::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if majuu_flag::is_majuu_flag(&source.name) {
        let v = majuu_flag::MajuuFlag::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if goal_flag::is_goal_flag(&source.name) {
        let v = goal_flag::GoalFlag::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if bridge::is_bridge(&source.name) {
        let v = bridge::Bridge::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if figure::is_figure(&source.name) {
        world
            .spawn((actor, figure::Figure::spawn(source.parameters)))
            .id()
    } else if scenery::is_scenery(&source.name) {
        world
            .spawn((actor, scenery::Scenery::spawn(source.parameters)))
            .id()
    } else if tsubo::is_tsubo(&source.name) {
        let pot = tsubo::Tsubo::spawn(source.parameters);
        world.spawn((actor, pot, carry::Carryable::Tsubo)).id()
    } else if tag::is_tag(&source.name) {
        let marker = tag::Tag::spawn(source.parameters, actor.pos, source.angle[1]);
        world.spawn((actor, marker)).id()
    } else if source.name == carry::PIG_ACTOR {
        world.spawn((actor, carry::Carryable::Pig)).id()
    } else if source.name == bird::BIRD_ACTOR {
        world
            .spawn((actor, bird::Bird::spawn(source.parameters)))
            .id()
    } else if source.name == marlon::MARLON_ACTOR {
        let friend = marlon::Marlon::spawn(source.parameters);
        world.spawn((actor, friend)).id()
    } else if source.name == shop::SHOP_ACTOR {
        let store = shop::Shop::spawn(source.parameters);
        world.spawn((actor, store)).id()
    } else if source.name == zelda::ZELDA_ACTOR {
        let princess = zelda::Zelda::spawn(source.parameters);
        world.spawn((actor, princess)).id()
    } else if source.name == tingle::TINGLE_ACTOR {
        let home = actor.pos;
        world.spawn((actor, tingle::Tingle::spawn(home))).id()
    } else if stone::is_stone(&source.name) {
        let rock = stone::Stone::spawn(source.parameters);
        world.spawn((actor, rock, carry::Carryable::Stone)).id()
    } else if source.name == wall::WALL_ACTOR {
        let barrier = wall::Wall::spawn(source.parameters);
        world.spawn((actor, barrier)).id()
    } else if bomb::is_bomb(&source.name) {
        let shell = bomb::Bomb::spawn(source.parameters);
        world.spawn((actor, shell)).id()
    } else if spotbox::is_spotbox(&source.name) {
        let spot = spotbox::SpotBox::spawn(source.parameters);
        world.spawn((actor, spot)).id()
    } else if kytag06::is_kytag06(&source.name) {
        let tag = kytag06::Kytag06::spawn(world.resource::<flags::Collect>());
        world.spawn((actor, tag)).id()
    } else if kytag04::is_kytag04(&source.name) {
        let tag = kytag04::Kytag04::spawn(source.parameters, source.angle);
        world.spawn((actor, tag)).id()
    } else if ladder::is_ladder(&source.name) {
        let climb = ladder::Ladder::spawn(source.parameters);
        world.spawn((actor, climb)).id()
    } else if arrow::is_arrow(&source.name) {
        let mut shaft = arrow::Arrow::nocked(arrow::TYPE_NORMAL, 0);
        shaft.pos = actor.pos;
        shaft.parameter = source.parameters;
        world.spawn((actor, shaft)).id()
    } else if koisi::is_koisi(&source.name) {
        let boulder = koisi::Koisi::spawn(source.parameters);
        world.spawn((actor, boulder, carry::Carryable::Stone)).id()
    } else if vtil::is_vtil(&source.name) {
        let statue = vtil::Vtil::spawn(actor.pos);
        world.spawn((actor, statue, carry::Carryable::Vtil)).id()
    } else if door::Door::is_shutter(&source.name) {
        let hatch = door::Door::spawn(source.parameters, source.angle, door::Kind::Shutter);
        world.spawn((actor, hatch)).id()
    } else if door::Door::is_sliding(&source.name) {
        let gate = door::Door::spawn(source.parameters, source.angle, door::Kind::Slide);
        world.spawn((actor, gate)).id()
    } else if door::Door::is_key_door(&source.name) {
        let gate = door::Door::spawn(source.parameters, source.angle, door::Kind::Key);
        world.spawn((actor, gate)).id()
    } else if source.name == ghostship::GHOSTSHIP_ACTOR {
        let wreck = ghostship::Ghostship::spawn(source.parameters);
        world.spawn((actor, wreck)).id()
    } else if bombflower::is_flower(&source.name) {
        let bloom = bombflower::Bombflower::spawn(
            source.parameters,
            world
                .resource::<flags::Switches>()
                .test(((source.parameters >> 8) & 0xFF) as u8),
        );
        world.spawn((actor, bloom)).id()
    } else if source.name == bombflower::BOMB_ACTOR {
        let crawling = bombflower::Crawler::spawn(source.parameters);
        world.spawn((actor, crawling)).id()
    } else if barrel::is_barrel(&source.name) {
        let cask = barrel::Barrel::spawn(source.parameters);
        world.spawn((actor, cask, carry::Carryable::Barrel)).id()
    } else if rockfall::is_rockfall(&source.name) {
        let shower = rockfall::Rockfall::spawn(source.parameters);
        world.spawn((actor, shower)).id()
    } else if fallrock::is_fallrock(&source.name) {
        let stone = fallrock::FallRock::spawn(1.0);
        world.spawn((actor, stone)).id()
    } else if wind::is_wind_tag(&source.name) {
        let gale = wind::WindTag::spawn(source.parameters, source.angle[2]);
        world.spawn((actor, gale)).id()
    } else if windmill::is_windmill(&source.name) {
        let tower = windmill::Windmill::spawn(source.parameters);
        world.spawn((actor, tower)).id()
    } else if buoybarrel::is_buoy_barrel(&source.name) {
        let float = buoybarrel::BuoyBarrel::spawn(source.parameters, actor.pos);
        world.spawn((actor, float)).id()
    } else if iball::is_iball(&source.name) {
        world.spawn((actor, iball::Iball::spawn())).id()
    } else if ice::is_ice(&source.name) {
        let block = ice::Ice::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, block)).id()
    } else if ajav::is_ajav(&source.name) {
        match ajav::Ajav::spawn(
            source.parameters,
            world.resource::<flags::StoryBits>(),
            world.resource::<flags::Switches>(),
        ) {
            Some(wall) => world.spawn((actor, wall)).id(),
            None => world.spawn(actor).id(),
        }
    } else if homen::is_homen(&source.name) {
        let face = homen::Homen::spawn(source.parameters);
        world.spawn((actor, face)).id()
    } else if leaves::is_leaves(&source.name) {
        let pile = leaves::Leaves::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, pile)).id()
    } else if hcbh::is_hcbh(&source.name) {
        let pillar = hcbh::Hcbh::spawn(
            source.parameters,
            world.resource::<flags::Switches>(),
            actor.pos,
        );
        world.spawn((actor, pillar)).id()
    } else if volcano::is_volcano(&source.name) {
        let crater = volcano::Volcano::spawn(
            source.parameters,
            actor.pos,
            world.resource::<flags::Switches>(),
        );
        world.spawn((actor, crater)).id()
    } else if swhammer::is_swhammer(&source.name) {
        let set = world
            .resource::<flags::Switches>()
            .test(((source.parameters >> 8) & 0xFF) as u8);
        let plunger = swhammer::Swhammer::spawn(source.parameters, set);
        world.spawn((actor, plunger)).id()
    } else if shmrgrd::is_guard(&source.name) {
        let set = world
            .resource::<flags::Switches>()
            .test(shmrgrd::switch_no(source.parameters));
        let guard = shmrgrd::Shmrgrd::spawn(source.parameters, set);
        world.spawn((actor, guard)).id()
    } else if statue::is_statue(&source.name) {
        let idol = statue::Statue::spawn(source.parameters);
        world.spawn((actor, idol)).id()
    } else if swpush::is_swpush(&source.name) {
        let button = swpush::Swpush::spawn(
            source.parameters,
            source.angle[2],
            world.resource::<flags::Switches>(),
        );
        world.spawn((actor, button)).id()
    } else if mflft::is_mflft(&source.name) {
        let hoist = mflft::Mflft::spawn(
            source.parameters,
            actor.pos,
            world.resource::<flags::Switches>(),
            world.get_resource::<collision::Collision>(),
        );
        world.spawn((actor, hoist)).id()
    } else if bemos::is_bemos(&source.name) {
        let (eye, hit_points) = bemos::Bemos::spawn(
            actor.pos,
            source.parameters,
            source.angle,
            world.resource::<flags::Switches>(),
        );
        world
            .spawn((actor, eye, hit_points, enemy::Hurt::default()))
            .id()
    } else if molgera::is_molgera(&source.name) {
        world.spawn((actor, molgera::Molgera::spawn())).id()
    } else if pirateship::is_pirateship(&source.name) {
        let vessel = pirateship::Pirate::spawn(source.parameters);
        world.spawn((actor, vessel)).id()
    } else if kn::is_kn(&source.name) {
        let crab = kn::Kn::spawn(source.parameters, actor.pos);
        world.spawn((actor, crab)).id()
    } else if mbdoor::is_mbdoor(&source.name) {
        let gate = mbdoor::Mbdoor::spawn(
            source.parameters,
            source.angle,
            world.resource::<flags::Switches>(),
        );
        world.spawn((actor, gate)).id()
    } else if swlight::is_swlight(&source.name) {
        let moon = swlight::Swlight::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, moon)).id()
    } else if gryw::is_gryw(&source.name) {
        let pool = gryw::Gryw::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, pool)).id()
    } else if daiocta::is_daiocta(&source.name) {
        match daiocta::Daiocta::spawn(source.parameters, world.resource::<flags::Switches>()) {
            Some(octo) => world.spawn((actor, octo)).id(),
            None => world.spawn(actor).id(),
        }
    } else if hmlif::is_hmlif(&source.name) {
        let platform = hmlif::Hmlif::spawn(source.parameters, source.angle[2]);
        world.spawn((actor, platform)).id()
    } else if kita::is_kita(&source.name) {
        let flower = kita::Kita::spawn(source.parameters, actor.pos, actor.angle);
        world.spawn((actor, flower)).id()
    } else if canon::is_canon(&source.name) {
        match canon::Canon::spawn(source.parameters, world.resource::<flags::Switches>()) {
            Some(gun) => world.spawn((actor, gun)).id(),
            None => world.spawn(actor).id(),
        }
    } else if ylzou::is_ylzou(&source.name) {
        world
            .spawn((actor, ylzou::Ylzou::spawn(source.parameters)))
            .id()
    } else if taglight::is_tag_light(&source.name) {
        let spot = taglight::TagLight::spawn(source.parameters);
        world.spawn((actor, spot)).id()
    } else if torch::is_torch(&source.name) {
        let brand = torch::Torch::spawn(source.parameters, 1.0);
        world.spawn((actor, brand)).id()
    } else if trapdoor::is_trapdoor(&source.name) {
        let hatch = trapdoor::Trapdoor::spawn();
        world.spawn((actor, hatch)).id()
    } else if barricade::is_barricade(&source.name) {
        let fence =
            barricade::Barricade::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, fence)).id()
    } else if raft::is_raft(&source.name) {
        let vessel = raft::Raft::spawn(source.parameters, source.angle);
        world.spawn((actor, vessel)).id()
    } else if barrier::is_barrier(&source.name) {
        let field = barrier::Barrier::spawn(Vec3::ONE);
        world.spawn((actor, field)).id()
    } else if hookshot::is_hookshot(&source.name) {
        let chain = hookshot::Hookshot::nocked(actor.pos);
        world.spawn((actor, chain)).id()
    } else if redead::is_redead(&source.name) {
        match redead::ReDead::spawn(source.parameters, actor.pos, actor.angle[1]) {
            Some((state, hit_points)) => world
                .spawn((actor, state, hit_points, enemy::Hurt::default()))
                .id(),
            None => world.spawn(actor).id(),
        }
    } else if stalfos::is_stalfos(&source.name) {
        let foe = stalfos::Stalfos::spawn(source.parameters);
        let points = combat::HitPoints(stalfos::Stalfos::hit_points(&foe));
        world
            .spawn((
                actor,
                foe,
                points,
                enemy::Hurt::default(),
                combat::HitGate::default(),
            ))
            .id()
    } else if boko::is_boko(&source.name) {
        match boko::Boko::spawn(source.parameters) {
            Some(stick) => world.spawn((actor, stick)).id(),
            None => world.spawn(actor).id(),
        }
    } else if sage::is_sage(&source.name) {
        world
            .spawn((actor, sage::Sage::spawn(source.parameters)))
            .id()
    } else if servant::is_servant(&source.name) {
        let statue = servant::Servant::spawn(source.parameters);
        world.spawn((actor, statue)).id()
    } else if vgnfd::is_vgnfd(&source.name) {
        match vgnfd::Vgnfd::spawn(world.resource::<flags::StoryBits>()) {
            Some(door) => world.spawn((actor, door)).id(),
            None => world.spawn(actor).id(),
        }
    } else if rectangle::is_rectangle(&source.name) {
        world.spawn((actor, rectangle::Rectangle::spawn())).id()
    } else if seatag::is_seatag(&source.name) {
        world.spawn((actor, seatag::Seatag::spawn())).id()
    } else if search::is_search(&source.name) {
        let joints = crate::assets::load_actor_model("Search");
        let light = search::Search::spawn(source.parameters, &actor, joints.as_ref());
        world.spawn((actor, light)).id()
    } else if mozo::is_mozo(&source.name) {
        let joints = crate::assets::load_actor_model("Mozo");
        world
            .spawn((actor, mozo::Mozo::spawn(source.parameters, joints.as_ref())))
            .id()
    } else if magma::is_magma(&source.name) {
        world.spawn((actor, magma::MagmaTag::spawn())).id()
    } else if tapestry::is_tapestry(&source.name) {
        let cloth = tapestry::Tapestry::spawn(&actor);
        world.spawn((actor, cloth)).id()
    } else if vds::is_vds(&source.name) {
        world
            .spawn((actor, vds::Vds::spawn(source.parameters)))
            .id()
    } else if vyasi::is_vyasi(&source.name) {
        world
            .spawn((actor, vyasi::Vyasi::spawn(source.parameters)))
            .id()
    } else if firewall::is_firewall(&source.name) {
        let brk = crate::assets::load_actor_anm_frames("Yswdr00", crate::assets::AnmKind::Brk);
        world
            .spawn((actor, firewall::Firewall::spawn(source.parameters, brk)))
            .id()
    } else if flame::is_flame(&source.name) {
        world
            .spawn((actor, flame::Flame::spawn(source.parameters)))
            .id()
    } else if magrock::is_magrock(&source.name) {
        let background = crate::assets::load_actor_collision("Kyjim");
        let v = magrock::Magrock::spawn(source.parameters, background.as_ref());
        world.spawn((actor, v)).id()
    } else if woodbox::is_wood_box(&source.name) {
        world.spawn((actor, woodbox::WoodBox::spawn())).id()
    } else if tama::is_tama(&source.name) {
        world.spawn((actor, tama::Tama::spawn())).id()
    } else if swatk::is_swatk(&source.name) {
        world
            .spawn((actor, swatk::Swatk::spawn(source.parameters)))
            .id()
    } else if switem::is_switem(&source.name) {
        world
            .spawn((actor, switem::Switem::spawn(source.parameters)))
            .id()
    } else if tagkb::is_tagkb(&source.name) {
        let tag = tagkb::TagKb::spawn(source.parameters);
        world.spawn((actor, tag)).id()
    } else if kytag07::is_kytag07(&source.name) {
        world.spawn((actor, kytag07::Kytag07::spawn())).id()
    } else if atttag::is_atttag(&source.name) {
        world.spawn((actor, atttag::Atttag::spawn())).id()
    } else if kytag01::is_kytag01(&source.name) {
        let tag = kytag01::Kytag01::spawn(&actor);
        world.spawn((actor, tag)).id()
    } else if swtdoor::is_swtdoor(&source.name) {
        let door = swtdoor::Swtdoor::spawn(source.parameters);
        world.spawn((actor, door)).id()
    } else if swc00::is_swc00(&source.name) {
        let trig = swc00::Swc00::spawn(
            source.parameters,
            &mut world.resource_mut::<flags::Switches>(),
        );
        match trig {
            Some(trig) => world.spawn((actor, trig)).id(),
            None => world.spawn(actor).id(),
        }
    } else if dummy::is_dummy(&source.name) {
        world.spawn((actor, dummy::Dummy::spawn())).id()
    } else if msdan2::is_msdan2(&source.name) {
        let ring = msdan2::Msdan2::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, ring)).id()
    } else if pbka::is_pbka(&source.name) {
        world.spawn((actor, pbka::Pbka::spawn())).id()
    } else if gntakie::is_gntakie(&source.name) {
        world.spawn((actor, gntakie::Gntakie::spawn())).id()
    } else if vmsdz::is_vmsdz(&source.name) {
        world.spawn((actor, vmsdz::Vmsdz::spawn())).id()
    } else if cafelmp::is_cafelmp(&source.name) {
        world.spawn((actor, cafelmp::Cafelmp::spawn())).id()
    } else if usovmc::is_usovmc(&source.name) {
        world.spawn((actor, usovmc::Usovmc::spawn())).id()
    } else if vmsms::is_vmsms(&source.name) {
        let stones = vmsms::Vmsms::spawn(world.resource::<flags::EventFlags>());
        world.spawn((actor, stones)).id()
    } else if objtime::is_objtime(&source.name) {
        let timer = objtime::Objtime::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, timer)).id()
    } else if kytag02::is_kytag02(&source.name) {
        world
            .spawn((actor, kytag02::Kytag02::spawn(source.parameters)))
            .id()
    } else if demokmm::is_demokmm(&source.name) {
        world.spawn((actor, demokmm::DemoKmm::spawn())).id()
    } else if komore::is_komore(&source.name) {
        world.spawn((actor, komore::Komore::spawn())).id()
    } else if bscurtain::is_bscurtain(&source.name) {
        world.spawn((actor, bscurtain::BsCurtain::spawn())).id()
    } else if gntakis::is_gntakis(&source.name) {
        world.spawn((actor, gntakis::Gntakis::spawn())).id()
    } else if pbco::is_pbco(&source.name) {
        world.spawn((actor, pbco::Pbco::spawn())).id()
    } else if retag::is_retag(&source.name) {
        world.spawn((actor, retag::ReTag::spawn())).id()
    } else if mjdoor::is_mjdoor(&source.name) {
        let door = mjdoor::MjDoor::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, door)).id()
    } else if turu::is_turu(&source.name) {
        world
            .spawn((
                actor,
                turu::Turu::spawn(source.parameters, world.resource::<flags::Switches>()),
            ))
            .id()
    } else if spcitem::is_spcitem(&source.name) {
        let item =
            spcitem::SpcItem::spawn(source.parameters, world.resource::<flags::EventFlags>());
        world.spawn((actor, item)).id()
    } else if hotfloor::is_hotfloor(&source.name) {
        world.spawn((actor, hotfloor::HotFloor::spawn())).id()
    } else if ajavw::is_ajavw(&source.name) {
        world.spawn((actor, ajavw::Ajavw::spawn())).id()
    } else if gnbtaki::is_gnbtaki(&source.name) {
        world.spawn((actor, gnbtaki::Gnbtaki::spawn())).id()
    } else if dmgroom::is_dmgroom(&source.name) {
        world.spawn((actor, dmgroom::Dmgroom::spawn())).id()
    } else if tagkk1::is_tagkk1(&source.name) {
        world.spawn((actor, tagkk1::TagKk1::spawn())).id()
    } else if xfuta::is_xfuta(&source.name) {
        let home = actor.pos;
        world.spawn((actor, xfuta::Xfuta::spawn(home))).id()
    } else if doguud::is_doguud(&source.name) {
        world.spawn((actor, doguud::DoguuD::spawn())).id()
    } else if gaship2::is_gaship2(&source.name) {
        world.spawn((actor, gaship2::Gaship2::spawn())).id()
    } else if tagba1::is_tagba1(&source.name) {
        let tag = tagba1::TagBa1::spawn(world.resource::<flags::EventFlags>());
        world.spawn((actor, tag)).id()
    } else if wlvtag::is_wlv_tag(&source.name) {
        let tag = wlvtag::WlvTag::spawn(source.parameters, world.resource::<schedule::Schedule>());
        world.spawn((actor, tag)).id()
    } else if eayogn::is_eayogn(&source.name) {
        world
            .spawn((
                actor,
                eayogn::Eayogn::spawn(world.resource::<flags::Collect>()),
            ))
            .id()
    } else if rforce::is_rforce(&source.name) {
        world.spawn((actor, rforce::Rforce::spawn())).id()
    } else if bitem::is_bitem(&source.name) {
        let boss_item = bitem::Bitem::spawn(world.resource::<flags::MemBits>());
        world.spawn((actor, boss_item)).id()
    } else if gaship::is_gaship(&source.name) {
        world.spawn((actor, gaship::Gaship::spawn())).id()
    } else if hhyu::is_hhyu(&source.name) {
        let floor = hhyu::Hhyu::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, floor)).id()
    } else if xtower::is_xtower(&source.name) {
        let tower = xtower::Xtower::spawn(world.resource::<flags::EventFlags>());
        world.spawn((actor, tower)).id()
    } else if kytag05::is_kytag05(&source.name) {
        let tag = kytag05::Kytag05::spawn(world.resource::<flags::Collect>());
        world.spawn((actor, tag)).id()
    } else if kytag03::is_kytag03(&source.name) {
        world
            .spawn((actor, kytag03::Kytag03::spawn(source.parameters)))
            .id()
    } else if tpota::is_tpota(&source.name) {
        world.spawn((actor, tpota::Tpota::spawn())).id()
    } else if ktaruo::is_ktaruo(&source.name) {
        world.spawn((actor, ktaruo::Ktaruo::spawn())).id()
    } else if kanat::is_kanat(&source.name) {
        let v = kanat::Kanat::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if demodk::is_demodk(&source.name) {
        let v = demodk::DemoDk::spawn(actor.pos);
        world.spawn((actor, v)).id()
    } else if esekh::is_esekh(&source.name) {
        let v = esekh::Esekh::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if kmon::is_kmon(&source.name) {
        world.spawn((actor, kmon::Kmon::spawn())).id()
    } else if table::is_table(&source.name) {
        world.spawn((actor, table::Table::spawn())).id()
    } else if vteng::is_vteng(&source.name) {
        world.spawn((actor, vteng::Vteng::spawn())).id()
    } else if adnno::is_adnno(&source.name) {
        world.spawn((actor, adnno::Adnno::spawn())).id()
    } else if roten::is_roten(&source.name) {
        let reserve = world
            .query_filtered::<&zunari::Zunari, bevy_ecs::query::With<zunari::Zunari>>()
            .iter(world)
            .next()
            .map_or(0, |stall| stall.roten_reserve);
        let v = roten::Roten::spawn(source.parameters, reserve);
        world.spawn((actor, v)).id()
    } else if kanban::is_kanban(&source.name) {
        let v = kanban::Kanban::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if npc_ds1::is_npc_ds1(&source.name) {
        world.spawn((actor, npc_ds1::NpcDs1::spawn())).id()
    } else if npc_ac1::is_npc_ac1(&source.name) {
        world.spawn((actor, npc_ac1::NpcAc1::spawn())).id()
    } else if npc_uk::is_npc_uk(&source.name) {
        world.spawn((actor, npc_uk::NpcUk::spawn())).id()
    } else if npc_gp1::is_npc_gp1(&source.name) {
        world.spawn((actor, npc_gp1::NpcGp1::spawn())).id()
    } else if npc_pf1::is_npc_pf1(&source.name) {
        world.spawn((actor, npc_pf1::NpcPf1::spawn())).id()
    } else if npc_co1::is_npc_co1(&source.name) {
        world.spawn((actor, npc_co1::NpcCo1::spawn())).id()
    } else if ikari::is_ikari(&source.name) {
        world
            .spawn((actor, ikari::Ikari::spawn(source.parameters)))
            .id()
    } else if gbed::is_gbed(&source.name) {
        world.spawn((actor, gbed::Gbed::spawn())).id()
    } else if hami2::is_hami2(&source.name) {
        let v = hami2::Hami2::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if hami4::is_hami4(&source.name) {
        let v = hami4::Hami4::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if vrbox::is_vrbox(&source.name) {
        world.spawn((actor, vrbox::Vrbox::spawn())).id()
    } else if tide::is_tide(&source.name) {
        let level = *world.resource::<wlvtag::WaterLevel>();
        let mut flags = world.resource_mut::<flags::EventFlags>();
        let home = actor.pos;
        let v = tide::Tide::spawn(source.parameters, home, &level, &mut flags);
        world.spawn((actor, v)).id()
    } else if pscnchg::is_pscnchg(&source.name) {
        world.spawn((actor, pscnchg::PScnChg::spawn())).id()
    } else if vdora::is_vdora(&source.name) {
        world.spawn((actor, vdora::Vdora::spawn())).id()
    } else if otble::is_otble(&source.name) {
        world
            .spawn((actor, otble::Otble::spawn(source.parameters)))
            .id()
    } else if tenmado::is_tenmado(&source.name) {
        let mut sw = world.resource_mut::<flags::Switches>();
        let v = tenmado::Tenmado::spawn(source.parameters, &mut sw);
        world.spawn((actor, v)).id()
    } else if omensmk::is_omensmk(&source.name) {
        world.spawn((actor, omensmk::Omensmk::spawn())).id()
    } else if mmusic::is_mmusic(&source.name) {
        let v = mmusic::Mmusic::spawn(
            world.resource::<inventory::Equipped>(),
            world.resource::<flags::Collect>(),
            world.resource::<flags::EventFlags>(),
        );
        world.spawn((actor, v)).id()
    } else if ygush::is_ygush(&source.name) {
        world
            .spawn((actor, ygush::Ygush::spawn(source.parameters)))
            .id()
    } else if evsw::is_evsw(&source.name) {
        let bits = *world.resource::<flags::EventFlags>();
        let mut sw = world.resource_mut::<flags::Switches>();
        let v = evsw::Evsw::spawn(source.parameters, &bits, &mut sw);
        world.spawn((actor, v)).id()
    } else if kaji::is_kaji(&source.name) {
        world.spawn((actor, kaji::Kaji::spawn())).id()
    } else if touseki::is_touseki(&source.name) {
        world.spawn((actor, touseki::Touseki::spawn())).id()
    } else if qtkhd::is_qtkhd(&source.name) {
        world
            .spawn((actor, qtkhd::Qtkhd::spawn(source.parameters)))
            .id()
    } else if ritem::is_ritem(&source.name) {
        world
            .spawn((actor, ritem::Ritem::spawn(source.parameters)))
            .id()
    } else if steamtag::is_steamtag(&source.name) {
        world.spawn((actor, steamtag::Steamtag::spawn())).id()
    } else if wbird::is_wbird(&source.name) {
        world.spawn((actor, wbird::Wbird::spawn())).id()
    } else if plant::is_plant(&source.name) {
        world.spawn((actor, plant::Plant::spawn())).id()
    } else if quake::is_quake(&source.name) {
        let v = quake::Quake::spawn(source.parameters, world.resource::<flags::Collect>());
        world.spawn((actor, v)).id()
    } else if amiprop::is_amiprop(&source.name) {
        let v = amiprop::Amiprop::spawn(source.parameters, actor.angle);
        world.spawn((actor, v)).id()
    } else if msdan::is_msdan(&source.name) {
        world
            .spawn((actor, msdan::Msdan::spawn(source.parameters)))
            .id()
    } else if msdansb::is_msdansb(&source.name) {
        let v = msdansb::Msdansb::spawn(
            source.parameters,
            actor.pos[1],
            world.resource::<flags::Switches>(),
        );
        world.spawn((actor, v)).id()
    } else if daioeye::is_daioeye(&source.name) {
        world.spawn((actor, daioeye::DaioEye::spawn())).id()
    } else if ssturu::is_ss_turu(&source.name) {
        let v = ssturu::SsTuru::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if warpt::is_warpt(&source.name) {
        let mut sw = *world.resource::<flags::Switches>();
        let mut regs = *world.resource::<flags::StoryBits>();
        let v = warpt::Warpt::spawn(source.parameters, source.angle, &mut sw, &mut regs);
        *world.resource_mut::<flags::Switches>() = sw;
        *world.resource_mut::<flags::StoryBits>() = regs;
        world.spawn((actor, v)).id()
    } else if qdghd::is_qdghd(&source.name) {
        let v = qdghd::Qdghd::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if syan::is_syan(&source.name) {
        world.spawn((actor, syan::Syan::spawn())).id()
    } else if yboil::is_yboil(&source.name) {
        let v = yboil::Yboil::spawn(source.parameters, world.resource::<flags::EventFlags>());
        world.spawn((actor, v)).id()
    } else if lamp::is_lamp(&source.name) {
        world.spawn((actor, lamp::Lamp::spawn())).id()
    } else if rflw::is_rflw(&source.name) {
        world.spawn((actor, rflw::Rflw::spawn())).id()
    } else if gtaki::is_gtaki(&source.name) {
        world.spawn((actor, gtaki::Gtaki::spawn())).id()
    } else if swtact::is_swtact(&source.name) {
        let v = swtact::Swtact::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if warpfo::is_warpfo(&source.name) {
        world.spawn((actor, warpfo::Warpfo::spawn())).id()
    } else if ashut::is_ashut(&source.name) {
        let v = ashut::Ashut::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if atdoor::is_atdoor(&source.name) {
        let v = atdoor::Atdoor::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if npc_km1::is_npc_km1(&source.name) {
        let v = npc_km1::NpcKm1::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if nzg::is_nzg(&source.name) {
        let v = nzg::Nzg::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if hys::is_hys(&source.name) {
        let v = hys::Hys::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if smtoge::is_smtoge(&source.name) {
        let v = smtoge::Smtoge::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if ygcwp::is_ygcwp(&source.name) {
        let mut f = world.resource_mut::<flags::EventFlags>();
        let v = ygcwp::Ygcwp::spawn(&mut f);
        world.spawn((actor, v)).id()
    } else if ygawa::is_ygawa(&source.name) {
        world.spawn((actor, ygawa::Ygawa::spawn())).id()
    } else if ebomzo::is_ebomzo(&source.name) {
        let v = ebomzo::Ebomzo::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if sk2::is_sk2(&source.name) {
        let v = sk2::Sk2::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if rohat::is_rohat(&source.name) {
        world.spawn((actor, rohat::RoHat::spawn())).id()
    } else if vfan::is_vfan(&source.name) {
        let v = vfan::Vfan::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if htobi3::is_htobi3(&source.name) {
        let v = htobi3::Htobi3::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if branch::is_branch(&source.name) {
        world.spawn((actor, branch::Branch::spawn())).id()
    } else if hami3::is_hami3(&source.name) {
        let v = hami3::Hami3::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if npc_aj1::AJ1_ACTORS.contains(&source.name.as_str()) {
        world
            .spawn((actor, npc_aj1::NpcAj1::spawn(source.parameters)))
            .id()
    } else if npc_ah::is_npc_ah(&source.name) {
        let v = npc_ah::NpcAh::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if npc_btsw2::is_npc_btsw2(&source.name) {
        let v = npc_btsw2::NpcBtsw2::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if npc_jb1::is_npc_jb1(&source.name) {
        let v = npc_jb1::NpcJb1::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if npc_tt::is_npc_tt(&source.name) {
        let v = npc_tt::NpcTt::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if hfuck1::is_hfuck1(&source.name) {
        world.spawn((actor, hfuck1::Hfuck1::spawn())).id()
    } else if jbaba::is_jbaba(&source.name) {
        let v = jbaba::Baba::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if dragon::is_dragon(&source.name) {
        world.spawn((actor, dragon::Dragon::spawn())).id()
    } else if sitem::is_sitem(&source.name) {
        let v = sitem::SItem::spawn(source.parameters);
        world.spawn((actor, v)).id()
    } else if ykgr::is_ykgr(&source.name) {
        let v = ykgr::Ykgr::spawn(
            source.parameters,
            world.resource::<area::StageName>(),
            world.resource::<flags::Collect>(),
        );
        world.spawn((actor, v)).id()
    } else if mkiek::is_mkiek(&source.name) {
        let v = mkiek::Mkiek::spawn(source.parameters, world.resource::<flags::Switches>());
        world.spawn((actor, v)).id()
    } else if scenechange::is_scene_change(&source.name) {
        let change = scenechange::SceneChange::spawn(actor.angle);
        world.spawn((actor, change)).id()
    } else {
        world.spawn(actor).id()
    }
}

pub(crate) fn clear_actors(world: &mut World) {
    let mut query = world.query::<(Entity, &actor::Actor)>();
    let stale: Vec<Entity> = query.iter(world).map(|(entity, _)| entity).collect();
    for entity in stale {
        let _ = world.despawn(entity);
    }
    clear_shots(world);
}

pub(crate) fn clear_shots(world: &mut World) {
    let mut query = world.query::<(Entity, &item::InFlight)>();
    let flying: Vec<Entity> = query.iter(world).map(|(entity, _)| entity).collect();
    for entity in flying {
        let _ = world.despawn(entity);
    }
}

pub fn build(
    sim: &mut Sim,
    stage: Option<collision::StageData>,
    tables: Option<&crate::dzs::StageTables>,
) {
    sim.world.insert_resource(frame::CurrentFrame(0));
    sim.world.insert_resource(intent::MoveIntent::default());
    sim.world.insert_resource(intent::CameraYaw::default());
    sim.world.insert_resource(intent::CStick::default());
    sim.world.insert_resource(tact::Tact::default());
    sim.world.insert_resource(intent::PadButtons::default());
    sim.world.insert_resource(intent::DamageIntent::default());
    sim.world.insert_resource(intent::DoIntent::default());
    sim.world.insert_resource(intent::TargetIntent::default());
    sim.world.insert_resource(intent::ItemIntent::default());
    sim.world.insert_resource(intent::UseIntent::default());
    sim.world.insert_resource(intent::SelectedButton::default());
    sim.world.insert_resource(intent::GameOverChoice::default());
    sim.world.insert_resource(health::Health::default());
    sim.world.insert_resource(health::BottleDrink::default());
    sim.world.insert_resource(health::Magic::default());
    sim.world
        .insert_resource(magic_armor::MagicArmor::default());
    sim.world.insert_resource(part_btk::PartBtk::default());
    sim.world.insert_resource(guard::Guard::default());
    sim.world
        .insert_resource(actor_damage::DamageWait::default());
    sim.world.insert_resource(deku_leaf::Fan::default());
    sim.world.insert_resource(spin::Spin::default());
    sim.world.insert_resource(vibration::Vibration::default());
    sim.world.insert_resource(windmill::Wind::default());
    sim.world.insert_resource(wlvtag::WaterLevel::default());
    sim.world.insert_resource(events::SimEvents::default());
    sim.world.insert_resource(actor_anm::ActorAnms::default());
    sim.world.insert_resource(actor_anm::ActorBtps::default());
    sim.world.insert_resource(snap::SnapPacket::default());
    sim.world.insert_resource(snap::PhotoCapture::default());
    sim.world.insert_resource(shadow::ShadowControl::default());
    sim.world
        .insert_resource(scenery::SceneryInstances::default());
    sim.world.insert_resource(fade::Fade::default());
    sim.world.insert_resource(fade::Wipe::default());
    sim.world.insert_resource(fade::Fader::default());
    sim.world.insert_resource(fade::Monotone::default());
    sim.world.insert_resource(events::Stride::default());
    sim.world.insert_resource(water::Water::default());
    sim.world.insert_resource(swim::Swim::default());
    sim.world.insert_resource(roll::Roll::default());
    sim.world.insert_resource(hop::Hop::default());
    sim.world.insert_resource(lock::Lock::default());
    sim.world.insert_resource(camera::Camera::default());
    sim.world.insert_resource(jump::Jump::default());
    sim.world.insert_resource(combat::Combat::default());
    sim.world
        .insert_resource(player_pose::PlayerPose::default());
    sim.world.insert_resource(combat::Slain::default());
    sim.world
        .insert_resource(damage_resolve::HitStop::default());
    sim.world
        .insert_resource(damage_resolve::HitAudio::default());
    sim.world
        .insert_resource(damage_fx::DamageFxQueue::default());
    sim.world
        .insert_resource(damage_fx::DamageParticles::default());
    sim.world.insert_resource(pause::Pause::default());
    sim.world.insert_resource(hammer::Cut::default());
    sim.world.insert_resource(pickup::Rupees::default());
    sim.world.insert_resource(item::Held::default());
    sim.world.insert_resource(arrow::Selection::default());
    sim.world.insert_resource(item_use::ItemUse::default());
    sim.world
        .insert_resource(player_pose::HurtReaction::default());
    sim.world.insert_resource(boomerang::BoomCatch::default());
    sim.world.insert_resource(bombflower::Blasts::default());
    sim.world
        .insert_resource(crate::text::font::FontBank::default());
    sim.world
        .insert_resource(crate::text::msghio::MsgHio::default());
    sim.world
        .insert_resource(crate::assets::load_msg_archives());
    sim.world
        .insert_resource(crate::text::driver::TextEnv::default());
    sim.world
        .insert_resource(crate::text::driver::Stick::default());
    sim.world
        .insert_resource(crate::text::driver::Names::default());
    sim.world
        .insert_resource(crate::text::driver::TextFlags::default());
    sim.world
        .insert_resource(crate::text::driver::Counters::default());
    sim.world
        .insert_resource(crate::text::driver::Layout::default());
    sim.world
        .insert_resource(crate::text::driver::TextScreen::default());
    sim.world
        .get_resource_or_insert_with(crate::text::driver::TextDriver::default);
    sim.world
        .insert_resource(crate::text::msgproc::MsgFlags::default());
    sim.world
        .insert_resource(crate::text::msgproc::MsgGameInfo::default());
    sim.world
        .insert_resource(crate::text::msgproc::MsgProcs::default());
    sim.world
        .insert_resource(crate::text::msgbox::Msg2Box::default());
    sim.world
        .insert_resource(crate::text::msgbox1::Msg1Box::default());
    sim.world.insert_resource(talk::Dialogue::default());
    sim.world
        .insert_resource(mgboard::MgBoard::spawn(0x5EA_FA17));

    sim.world.insert_resource(magma::Magma::default());
    sim.world.insert_resource(flame::FlameTargets::default());
    sim.world.insert_resource(tribox::TriboxShared::default());
    sim.world.insert_resource(balancelift::Balance::default());
    sim.world
        .insert_resource(npc_kg2::CanonGameResult::default());
    sim.world
        .insert_resource(movebox::ExtraPlatforms::default());
    sim.world.insert_resource(movebox::RideEvents::default());
    sim.world.insert_resource(flags::EventFlags::default());
    sim.world.insert_resource(flags::Collect::default());
    sim.world.insert_resource(flags::MemBits::default());
    sim.world.insert_resource(morth::Statics::default());
    sim.world.insert_resource(knob00::NameEntry::default());
    sim.world
        .insert_resource(anim_clock::FrameClocks::default());
    // `Wait` is not a `MoveState` site, so `link_move::control` takes the
    // `!MoveState::owns(..)` branch on its first tick and resolves the real
    // process from the input intent.
    sim.world
        .insert_resource(link_proc::LinkProc::new(link_proc::Proc::Wait));
    sim.world.insert_resource(link_move::MoveState::default());
    sim.world.insert_resource(door::StayRoom::default());
    sim.world.insert_resource(door::LoadedRooms::default());
    sim.world.insert_resource(path::StagePaths::default());
    sim.world.insert_resource(toripost::Statics::default());
    sim.world.insert_resource(majuu_flag::Statics::default());
    sim.world.insert_resource(goal_flag::Statics::default());
    sim.world.insert_resource(goal_flag::RacePaths::default());
    sim.world
        .insert_resource(goal_flag::StartStagePoint::default());
    sim.world.insert_resource(goal_flag::MiniGame::default());
    sim.world.insert_resource(goal_flag::SaraceShip::default());
    sim.world.insert_resource(bridge::BridgeWeather::default());
    sim.world.insert_resource(bridge::BridgeCamera::default());
    sim.world.insert_resource(bgn3::Bgn3Static::default());
    sim.world.insert_resource(bgn3::Bgn3Siblings::default());
    sim.world.insert_resource(himo3::Himo3Statics::default());
    sim.world.insert_resource(himo3::Himo3Paths::default());
    sim.world.insert_resource(himo3::Himo3WindTouch::default());
    sim.world.insert_resource(ks::Statics::default());
    sim.world.insert_resource(dr2::Dr2Hio::default());
    sim.world.insert_resource(bmdhand::BmdhandHio::default());
    sim.world
        .insert_resource(bmdhand::BmdhandStatics::default());
    sim.world.insert_resource(obj_doguu::PointLights::default());
    sim.world.insert_resource(obj_doguu::AllColRatio::default());
    sim.world
        .insert_resource(obj_doguu::ParticleSets::default());
    sim.world
        .insert_resource(obj_doguu::LightInfluence::default());
    sim.world.insert_resource(sss::NonPos::default());
    sim.world.insert_resource(tag_hint::TagHintTmp::default());
    sim.world.insert_resource(tag_hint::TagHintLight::default());
    sim.world.insert_resource(tag_hint::TagHintFog::default());
    sim.world.insert_resource(tag_hint::TagHintMsg::default());
    sim.world
        .insert_resource(tag_hint::TagHintRequest::default());
    sim.world
        .insert_resource(tag_hint::TagHintPlayerRoom::default());
    sim.world.insert_resource(tag_md_cb::TagMdCbHio::default());
    sim.world.insert_resource(tag_md_cb::TagMdCbMsg::default());
    sim.world
        .insert_resource(tag_md_cb::TagMdCbGlobal::default());
    sim.world
        .insert_resource(tag_md_cb::TagMdCbPlayer::default());
    sim.world.insert_resource(obj_hha::BgwSets::default());
    sim.world.insert_resource(obj_hha::SplashSets::default());
    sim.world.insert_resource(title::TitleKirakira::default());
    sim.world.insert_resource(title::TitleScene::default());
    sim.world.insert_resource(shand::ShandStatic::default());
    sim.world
        .insert_resource(pirate_flag::PirateFlagHio::default());
    sim.world
        .insert_resource(pirate_flag::PirateFlagShip::default());
    sim.world.insert_resource(kamome2::Kamome2Hio::default());
    sim.world.insert_resource(kamome2::Kamome2Cam::default());
    sim.world.insert_resource(att::AttBoss::default());
    sim.world.insert_resource(att::AttNonPos::default());
    sim.world.insert_resource(bwdg::BwdgStatics::default());
    sim.world.insert_resource(npc_p1::StageStart::default());
    sim.world.insert_resource(kanban::Statics::default());
    sim.world.insert_resource(apzl::Statics::default());
    sim.world.insert_resource(bwds::Statics::default());
    sim.world
        .insert_resource(contact_run::ContactResults::default());
    kytag00::init(&mut sim.world);
    player_status::init(&mut sim.world);
    sim.world.insert_resource(scope::Scope::default());
    daynight::init(&mut sim.world);
    sim.world.insert_resource(cam_event::SplinePaths::default());
    weather::init(&mut sim.world);
    jpa::init(&mut sim.world);
    salvage::init(&mut sim.world);
    gy_ctrl::init(&mut sim.world);
    event_manager::init(&mut sim.world);
    demo::init(&mut sim.world);
    link_demo::init(&mut sim.world);
    shape::init(&mut sim.world);
    stage_data::init(&mut sim.world);
    vibration::init(&mut sim.world);
    isle_timer::init(&mut sim.world);
    registry::init(&mut sim.world);
    sim.world.insert_resource(flags::OrderFlags::default());
    sim.world.insert_resource(flags::ZoneActors::default());
    sim.world.insert_resource(event::ItemGets::default());
    sim.world.insert_resource(inventory::Equipped::default());
    sim.world.insert_resource(inventory::ItemSelect::default());
    sim.world.insert_resource(inventory::SmallKeys::default());
    sim.world.insert_resource(inventory::Got::default());
    sim.world.insert_resource(clock::Clock::default());
    sim.world.insert_resource(schedule::Schedule::from_header(
        tables.and_then(|tables| tables.stag()).as_ref(),
    ));
    sim.world.insert_resource(select::Select::default());
    sim.world.insert_resource(carry::Carry::default());
    sim.world.insert_resource(chest::Chests::default());
    sim.world.insert_resource(flags::StoryBits::default());
    sim.world.insert_resource(flags::TmpBits::default());
    sim.world.insert_resource(flags::BeastNum::default());
    sim.world.insert_resource(flags::Switches::default());
    sim.world.insert_resource(flags::Charts::default());
    sim.world.insert_resource(flags::Arrivals::default());
    let event_list = tables
        .and_then(|tables| crate::assets::load_event_list(tables.name()))
        .unwrap_or_default();
    sim.world.insert_resource(event_list);
    if let Ok(root) = crate::assets::AssetRoot::from_env() {
        // `dStage_Create` ends with `dComIfGp_evmng_create()` (`d_stage.cpp:2246`), whose
        // `dEvent_manager_c::create` reads `event_list.dat` out of the stage's `Stage.arc`
        // (`d_event_manager.cpp:166`). Without this the manager stays the default empty one and
        // every `dComIfGp_evmng_getEventIdx` misses.
        if let Some(tables) = tables {
            if let Some(manager) = event_manager::load_stage_event_list(&root, tables.name()) {
                sim.world.insert_resource(manager);
            }
        }
        let actor_table = stage_data::load_actor_table(&root).unwrap_or_default();
        sim.world.insert_resource(actor_table);
    }
    // `dMesg_c` reads its message archive through `JMessage`'s control, which the port's
    // text driver resolves from this resource. Without it a cutscene's JMSG code has an
    // entry but no text to show.
    sim.world
        .insert_resource(crate::assets::load_msg_archives());
    sim.world.insert_resource(event::ActiveEvent::default());
    sim.world.insert_resource(event::ItemPartner::default());
    sim.world
        .insert_resource(crate::assets::load_link_anms().unwrap_or_default());
    sim.world
        .insert_resource(crate::assets::load_ba_anms().unwrap_or_default());
    sim.world.insert_resource(msg::MsgBox::default());
    sim.world.insert_resource(demo::DemoPlayerShape::default());
    sim.world
        .insert_resource(event::PlaceNameRequest::default());
    sim.world
        .insert_resource(crate::assets::load_msg_table().unwrap_or_default());
    sim.world.insert_resource(death::GameOver::default());
    sim.world.insert_resource(transition::NextStage::default());
    sim.world.insert_resource(morth::Statics {
        next_id: 1,
        ..Default::default()
    });
    sim.world.insert_resource(toripost::Statics::default());
    sim.world.insert_resource(majuu_flag::Statics::default());
    sim.world.insert_resource(goal_flag::Statics::default());
    sim.world.insert_resource(goal_flag::RacePaths::default());
    sim.world
        .insert_resource(goal_flag::StartStagePoint::default());
    sim.world.insert_resource(goal_flag::MiniGame::default());
    sim.world.insert_resource(goal_flag::SaraceShip::default());
    sim.world.insert_resource(bridge::BridgeWeather::default());
    sim.world.insert_resource(bridge::BridgeCamera::default());
    sim.world.insert_resource(bgn3::Bgn3Static::default());
    sim.world.insert_resource(bgn3::Bgn3Siblings::default());
    sim.world.insert_resource(himo3::Himo3Statics::default());
    sim.world.insert_resource(himo3::Himo3Paths::default());
    sim.world.insert_resource(himo3::Himo3WindTouch::default());
    sim.world.insert_resource(ks::Statics::default());
    sim.world.insert_resource(dr2::Dr2Hio::default());
    sim.world.insert_resource(bmdhand::BmdhandHio::default());
    sim.world
        .insert_resource(bmdhand::BmdhandStatics::default());
    sim.world.insert_resource(obj_doguu::PointLights::default());
    sim.world.insert_resource(obj_doguu::AllColRatio::default());
    sim.world
        .insert_resource(obj_doguu::ParticleSets::default());
    sim.world
        .insert_resource(obj_doguu::LightInfluence::default());
    sim.world.insert_resource(sss::NonPos::default());
    sim.world.insert_resource(tag_hint::TagHintTmp::default());
    sim.world.insert_resource(tag_hint::TagHintLight::default());
    sim.world.insert_resource(tag_hint::TagHintFog::default());
    sim.world.insert_resource(tag_hint::TagHintMsg::default());
    sim.world
        .insert_resource(tag_hint::TagHintRequest::default());
    sim.world
        .insert_resource(tag_hint::TagHintPlayerRoom::default());
    sim.world.insert_resource(tag_md_cb::TagMdCbHio::default());
    sim.world.insert_resource(tag_md_cb::TagMdCbMsg::default());
    sim.world
        .insert_resource(tag_md_cb::TagMdCbGlobal::default());
    sim.world
        .insert_resource(tag_md_cb::TagMdCbPlayer::default());
    sim.world.insert_resource(obj_hha::BgwSets::default());
    sim.world.insert_resource(obj_hha::SplashSets::default());
    sim.world.insert_resource(title::TitleKirakira::default());
    sim.world.insert_resource(title::TitleScene::default());
    sim.world.insert_resource(shand::ShandStatic::default());
    sim.world
        .insert_resource(pirate_flag::PirateFlagHio::default());
    sim.world
        .insert_resource(pirate_flag::PirateFlagShip::default());
    sim.world.insert_resource(kamome2::Kamome2Hio::default());
    sim.world.insert_resource(kamome2::Kamome2Cam::default());
    sim.world.insert_resource(att::AttBoss::default());
    sim.world.insert_resource(att::AttNonPos::default());
    sim.world.insert_resource(bwdg::BwdgStatics::default());
    sim.world.insert_resource(npc_p1::StageStart::default());
    sim.world.insert_resource(light::LightGlobal::default());
    // `daPy_lk_c::create`'s start demo (`d_a_player_main.cpp:12328`) is resolved from the spawn
    // row the stage was entered through, so it is staged here and ordered once play begins.
    let start = stage
        .as_ref()
        .map_or_else(event::StartEvent::default, |stage| {
            event::StartEvent::from_player(stage.player, |index| {
                tables.and_then(|tables| tables.event_spawn_switch(index))
            })
        });
    sim.world.insert_resource(start);
    let mut area = area::Area::default();
    if let Some(stage) = stage {
        area.spawn = stage.spawn;
        let (bounds_min, bounds_max) = stage.collision.bounds();
        area.bounds_min = bounds_min;
        area.bounds_max = bounds_max;
        area.yaw = stage.yaw;
        sim.world.insert_resource(stage.collision);
    }
    if let Some(tables) = tables.filter(|tables| tables.has_sea_actor()) {
        let sea_tables = sea::SeaTables::new(|room| tables.wave_max(room));
        sim.world.insert_resource(sea::Sea::new(sea_tables));
    }
    cam_room::init(&mut sim.world);
    if let Some(tables) = tables {
        weight::init(&mut sim.world);
        link_proc::init(&mut sim.world);
        anim_clock::init(&mut sim.world);
        spawn_actors(&mut sim.world, tables);
    }
    let spawn = area.spawn;
    let yaw = area.yaw;
    sim.world.insert_resource(area);
    sim.world.insert_resource(area::StageName(
        tables
            .map(|tables| tables.name().to_owned())
            .unwrap_or_default(),
    ));
    sim.world.insert_resource(collision::MoveFrom(spawn));
    sim.world.spawn((
        player::Player {
            pos: spawn,
            yaw,
            face: yaw,
            speed: 0.0,
            speed_y: 0.0,
            drift: Vec3::ZERO,
            no_draw: false,
        },
        hammer::Hammer::idle(),
    ));
    // tww/src/d/actor/d_a_title.cpp:633-681: the title process runs while the sim clock is parked.
    sim.world.register_system_cached(title::control);
    sim.add_chained_systems(
        (
            (
                (
                    (
                        (
                            flags::clear_order_flags.in_set(WwSimSet::Execute),
                            event::begin.in_set(WwSimSet::Execute),
                            // `dScnPly_Execute` runs `dComIfGp_demo_update` ahead of
                            // `dComIfGp_evmng_execute` (`d_s_play.cpp:1100-1101`), and the camera
                            // pass follows both: the frame `store()` overlays is this step's
                            // (`d_camera.cpp:7883-7908`), so the demo steps before `camera::track`
                            // rather than after it.
                            demo::control.in_set(WwSimSet::Execute),
                            // The telescope's item arm runs before the view and the status word it
                            // feeds: `procScope_init` raises `daPyStts0_TELESCOPE_LOOK_e`
                            // (`d_a_player_main.cpp:5915`), and the same frame's camera
                            // (`d_camera.cpp:1297-1299`) and actors read it.
                            scope::control.in_set(WwSimSet::Execute),
                            registry::control.in_set(WwSimSet::Execute),
                            actor::snapshot.in_set(WwSimSet::Execute),
                            snap::control.in_set(WwSimSet::Execute),
                            snap::register_actors.in_set(WwSimSet::Execute),
                            snap::capture.in_set(WwSimSet::Execute),
                            shadow::control.in_set(WwSimSet::Execute),
                            camera::track.in_set(WwSimSet::Execute),
                            isle_timer::control.in_set(WwSimSet::Execute),
                            daynight::control.in_set(WwSimSet::Execute),
                            weather::control.in_set(WwSimSet::Execute),
                            weather::control_clouds.in_set(WwSimSet::Execute),
                            weather::control_draw.in_set(WwSimSet::Execute),
                            weather::sibuki_draw_state.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                        (
                            jpa::control.in_set(WwSimSet::Execute),
                            daioeye::control.in_set(WwSimSet::Execute),
                            ssturu::control.in_set(WwSimSet::Execute),
                            evsw::control.in_set(WwSimSet::Execute),
                            kaji::control.in_set(WwSimSet::Execute),
                            ikari::control.in_set(WwSimSet::Execute),
                            gbed::control.in_set(WwSimSet::Execute),
                            hami4::control.in_set(WwSimSet::Execute),
                            vrbox::control.in_set(WwSimSet::Execute),
                            tide::control.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                    )
                        .chain(),
                    (
                        pscnchg::control.in_set(WwSimSet::Execute),
                        vdora::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        otble::control.in_set(WwSimSet::Execute),
                        tenmado::control.in_set(WwSimSet::Execute),
                        omensmk::control.in_set(WwSimSet::Execute),
                        mmusic::control.in_set(WwSimSet::Execute),
                        ygush::control.in_set(WwSimSet::Execute),
                        deku_leaf::control.in_set(WwSimSet::Execute),
                        spin::control.in_set(WwSimSet::Execute),
                        player_status::control.in_set(WwSimSet::Execute),
                        bombflower::clear_blasts.in_set(WwSimSet::Execute),
                        ajav::control.in_set(WwSimSet::Execute),
                        agb::control.in_set(WwSimSet::Execute),
                        warpf::control.in_set(WwSimSet::Execute),
                        himo3::control.in_set(WwSimSet::Execute),
                        hsh::control.in_set(WwSimSet::Execute),
                        vmc::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        death::freeze.in_set(WwSimSet::Execute),
                        gy_ctrl::control.in_set(WwSimSet::Execute),
                        obj_rcloud::control.in_set(WwSimSet::Execute),
                        tori_flag::control.in_set(WwSimSet::Execute),
                        carry::control.in_set(WwSimSet::Execute),
                        tsubo::control.in_set(WwSimSet::Execute),
                        koisi::control.in_set(WwSimSet::Execute),
                        bomb::control.in_set(WwSimSet::Execute),
                        bombflower::flower_control.in_set(WwSimSet::Execute),
                        bombflower::crawler_control.in_set(WwSimSet::Execute),
                        ladder::control.in_set(WwSimSet::Execute),
                        arrow::control.in_set(WwSimSet::Execute),
                        stone::control.in_set(WwSimSet::Execute),
                        wall::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    // The idol reads the previous step's contact records, as `hit_co` does ahead of
                    // `dComIfG_Ccsp()->Set(&mCyl)` (`tww/src/d/actor/d_a_obj_vtil.cpp:473`).
                    (vtil::control
                        .in_set(WwSimSet::Execute)
                        .before(contact_run::run),),
                    (hookshot::control.in_set(WwSimSet::Execute),).chain(),
                    (
                        barrier::control.in_set(WwSimSet::Execute),
                        raft::control.in_set(WwSimSet::Execute),
                        barricade::control.in_set(WwSimSet::Execute),
                        trapdoor::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        (
                            torch::control.in_set(WwSimSet::Execute),
                            usovmc::control.in_set(WwSimSet::Execute),
                            obj_akabe::control.in_set(WwSimSet::Execute),
                            obj_ekskz::control.in_set(WwSimSet::Execute),
                            obj_htetu1::control.in_set(WwSimSet::Execute),
                            obj_itnak::control.in_set(WwSimSet::Execute),
                            acorn_leaf::control.in_set(WwSimSet::Execute),
                            molgera::control.in_set(WwSimSet::Execute),
                            magma::control.in_set(WwSimSet::Execute),
                            mozo::control.in_set(WwSimSet::Execute),
                            search::control.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                        (
                            flame::control.in_set(WwSimSet::Execute),
                            vyasi::control.in_set(WwSimSet::Execute),
                            firewall::control.in_set(WwSimSet::Execute),
                            tntrap::control.in_set(WwSimSet::Execute),
                            tag_kf1::control.in_set(WwSimSet::Execute),
                            magrock::control.in_set(WwSimSet::Execute),
                            daiocta::control.in_set(WwSimSet::Execute),
                            buoybarrel::control.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                        (
                            sie_flag::control.in_set(WwSimSet::Execute),
                            ftree::control.in_set(WwSimSet::Execute),
                            beam::control.in_set(WwSimSet::Execute),
                            vds::control.in_set(WwSimSet::Execute),
                            tapestry::control.in_set(WwSimSet::Execute),
                            tribox::control.in_set(WwSimSet::Execute),
                            barrel::control.in_set(WwSimSet::Execute),
                            fallrock::control.in_set(WwSimSet::Execute),
                            windmill::control.in_set(WwSimSet::Execute),
                            ice::control.in_set(WwSimSet::Execute),
                            kytag04::control.in_set(WwSimSet::Execute),
                            kytag06::control.in_set(WwSimSet::Execute),
                            dummy::control.in_set(WwSimSet::Execute),
                            spotbox::control.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                    )
                        .chain(),
                    (rectangle::control.in_set(WwSimSet::Execute),).chain(),
                    (
                        kanat::control.in_set(WwSimSet::Execute),
                        seatag::control.in_set(WwSimSet::Execute),
                        obj_correct::control.in_set(WwSimSet::Execute),
                        obj_mkie::control.in_set(WwSimSet::Execute),
                        scenechange::control.in_set(WwSimSet::Execute),
                        woodbox::control.in_set(WwSimSet::Execute),
                        cafelmp::control.in_set(WwSimSet::Execute),
                        pbka::control.in_set(WwSimSet::Execute),
                        gntakie::control.in_set(WwSimSet::Execute),
                        vmsdz::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        kytag07::control.in_set(WwSimSet::Execute),
                        kytag00::control.in_set(WwSimSet::Execute),
                        tag_msg::control.in_set(WwSimSet::Execute),
                        event_manager::control.in_set(WwSimSet::Execute),
                        shape::control.in_set(WwSimSet::Execute),
                        salvage_tbox::control.in_set(WwSimSet::Execute),
                        obj_paper::control.in_set(WwSimSet::Execute),
                        kytag01::control.in_set(WwSimSet::Execute),
                        atttag::control.in_set(WwSimSet::Execute),
                        kytag02::control.in_set(WwSimSet::Execute),
                        retag::control.in_set(WwSimSet::Execute),
                        turu::control.in_set(WwSimSet::Execute),
                        spcitem::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    vibration::control.in_set(WwSimSet::Execute),
                    (
                        ajavw::control.in_set(WwSimSet::Execute),
                        dmgroom::control.in_set(WwSimSet::Execute),
                        hotfloor::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        door::control.in_set(WwSimSet::Execute),
                        tag_volcano::control.in_set(WwSimSet::Execute),
                        andsw2::control.in_set(WwSimSet::Execute),
                        door::jail_control.in_set(WwSimSet::Execute),
                        bird::control.in_set(WwSimSet::Execute),
                        tingle::control.in_set(WwSimSet::Execute),
                        select::control.in_set(WwSimSet::Execute),
                        canon::control.in_set(WwSimSet::Execute),
                        mbdoor::control.in_set(WwSimSet::Execute),
                        machine::control.in_set(WwSimSet::Execute),
                        mdoor::control.in_set(WwSimSet::Execute),
                        iceisland::control.in_set(WwSimSet::Execute),
                        fan::control.in_set(WwSimSet::Execute),
                        hbrf1::control.in_set(WwSimSet::Execute),
                        shelf::control.in_set(WwSimSet::Execute),
                        knob00::control.in_set(WwSimSet::Execute),
                        demokmm::control.in_set(WwSimSet::Execute),
                        komore::control.in_set(WwSimSet::Execute),
                        npc_pf1::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (npc_co1::control.in_set(WwSimSet::Execute),).chain(),
                )
                    .chain(),
                (
                    (
                        adnno::control.in_set(WwSimSet::Execute),
                        roten::control.in_set(WwSimSet::Execute),
                        kanban::control.in_set(WwSimSet::Execute),
                        esekh::control.in_set(WwSimSet::Execute),
                        table::control.in_set(WwSimSet::Execute),
                        vteng::control.in_set(WwSimSet::Execute),
                        bscurtain::control.in_set(WwSimSet::Execute),
                        pbco::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        ivan::control.in_set(WwSimSet::Execute),
                        morth::control.in_set(WwSimSet::Execute),
                        kalle_demos::control.in_set(WwSimSet::Execute),
                        bmdhand::control.in_set(WwSimSet::Execute),
                        agbsw0::control.in_set(WwSimSet::Execute),
                        npc_tc::control.in_set(WwSimSet::Execute),
                        icelift::control
                            .in_set(WwSimSet::Execute)
                            .before(movebox::control),
                        movebox::control.in_set(WwSimSet::Execute),
                        npc_bmsw::control.in_set(WwSimSet::Execute),
                        npc_btsw::control.in_set(WwSimSet::Execute),
                        auction::control.in_set(WwSimSet::Execute),
                        kamome::control.in_set(WwSimSet::Execute),
                        npc_mt::control.in_set(WwSimSet::Execute),
                        npc_p1::control.in_set(WwSimSet::Execute),
                        npc_p2::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        npc_ds1::control.in_set(WwSimSet::Execute),
                        npc_ac1::control.in_set(WwSimSet::Execute),
                        npc_uk::control.in_set(WwSimSet::Execute),
                        npc_gp1::control.in_set(WwSimSet::Execute),
                        demodk::control.in_set(WwSimSet::Execute),
                        kmon::control.in_set(WwSimSet::Execute),
                        dk::control.in_set(WwSimSet::Execute),
                        kui::control.in_set(WwSimSet::Execute),
                        amos_knight::control.in_set(WwSimSet::Execute),
                        ganon_form3::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        talk::control.in_set(WwSimSet::Execute),
                        msdan2::control.in_set(WwSimSet::Execute),
                        flags::control.in_set(WwSimSet::Execute),
                        tbox::control.in_set(WwSimSet::Execute),
                        clock::control.in_set(WwSimSet::Execute),
                        ghostship::control.in_set(WwSimSet::Execute),
                        volcano::control.in_set(WwSimSet::Execute),
                        event::control.in_set(WwSimSet::Execute),
                        // The mount happens inside `event::control` and retail's `daDemo00_c::execute`
                        // runs after `dComIfGp_evmng_execute` in the same frame (`d_s_play.cpp:1100-1101`
                        // then the process pass), so the parameter actions the mount tick wrote are the
                        // ones this system sees.
                        demo00::control.in_set(WwSimSet::Execute),
                        fade::control.in_set(WwSimSet::Execute),
                        msg::control.in_set(WwSimSet::Execute),
                        sage::control.in_set(WwSimSet::Execute),
                        servant::control.in_set(WwSimSet::Execute),
                        merchant::control.in_set(WwSimSet::Execute),
                        pedestal::control.in_set(WwSimSet::Execute),
                        warphr::control.in_set(WwSimSet::Execute),
                        tagmk::control.in_set(WwSimSet::Execute),
                        kokiie::control.in_set(WwSimSet::Execute),
                        kantera::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    // `daDitem_c::Delete`'s `execItemGet` (`d_a_demo_item.cpp:432-435`) runs as
                    // the item cut removes the actor, so the grant lands in the same tick the cut
                    // ends; the actors that ordered the cut read it on their next execute.
                    (
                        demo::drain_item_gets.in_set(WwSimSet::Execute),
                        event::grant_items.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        aryll::control.in_set(WwSimSet::Execute),
                        aryll::grant_sword.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        actor_anm::clear.in_set(WwSimSet::Execute),
                        medli::control.in_set(WwSimSet::Execute),
                        makar::control.in_set(WwSimSet::Execute),
                        lenzo::control.in_set(WwSimSet::Execute),
                        zunari::control.in_set(WwSimSet::Execute),
                        ba1::control.in_set(WwSimSet::Execute),
                        actor_anm::ba1.in_set(WwSimSet::Execute),
                        actor_anm::chuchu.in_set(WwSimSet::Execute),
                        actor_anm::armos.in_set(WwSimSet::Execute),
                        actor_anm::floormaster.in_set(WwSimSet::Execute),
                        actor_anm::amos_knight.in_set(WwSimSet::Execute),
                        actor_anm::helmaroc.in_set(WwSimSet::Execute),
                        actor_anm::phantom_ganon.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        actor_anm::gohdan.in_set(WwSimSet::Execute),
                        actor_anm::gohma.in_set(WwSimSet::Execute),
                        actor_anm::kalle_demos.in_set(WwSimSet::Execute),
                        actor_anm::kamome2.in_set(WwSimSet::Execute),
                        actor_anm::kamome.in_set(WwSimSet::Execute),
                        actor_anm::npc_p1.in_set(WwSimSet::Execute),
                        actor_anm::npc_tc.in_set(WwSimSet::Execute),
                        actor_anm::bmdhand.in_set(WwSimSet::Execute),
                        actor_anm::medli.in_set(WwSimSet::Execute),
                        actor_anm::servant.in_set(WwSimSet::Execute),
                        actor_anm::npc_p2.in_set(WwSimSet::Execute),
                        actor_anm::zunari.in_set(WwSimSet::Execute),
                        actor_anm::makar.in_set(WwSimSet::Execute),
                        actor_anm::toripost.in_set(WwSimSet::Execute),
                        actor_anm::npc_bmsw.in_set(WwSimSet::Execute),
                        actor_anm::bwds.in_set(WwSimSet::Execute),
                        actor_anm::puppet_ganon.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        actor_anm::aryll.in_set(WwSimSet::Execute),
                        actor_anm::sage.in_set(WwSimSet::Execute),
                        actor_anm::npc_hi1.in_set(WwSimSet::Execute),
                        actor_anm::npc_nz.in_set(WwSimSet::Execute),
                        actor_anm::npc_km1.in_set(WwSimSet::Execute),
                        actor_anm::npc_jb1.in_set(WwSimSet::Execute),
                        actor_anm::npc_ho.in_set(WwSimSet::Execute),
                        actor_anm::lenzo.in_set(WwSimSet::Execute),
                        actor_anm::marlon.in_set(WwSimSet::Execute),
                        actor_anm::npc_ah.in_set(WwSimSet::Execute),
                        actor_anm::npc_tt.in_set(WwSimSet::Execute),
                        actor_anm::npc_mt.in_set(WwSimSet::Execute),
                        actor_anm::npc_btsw2.in_set(WwSimSet::Execute),
                        actor_anm::stalfos.in_set(WwSimSet::Execute),
                        actor_anm::npc_btsw.in_set(WwSimSet::Execute),
                        actor_anm::redead.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        (
                            actor_anm::molgera.in_set(WwSimSet::Execute),
                            actor_anm::tetra.in_set(WwSimSet::Execute),
                            actor_anm::dexivine.in_set(WwSimSet::Execute),
                            actor_anm::beedle.in_set(WwSimSet::Execute),
                            actor_anm::komali.in_set(WwSimSet::Execute),
                            actor_anm::komali_young.in_set(WwSimSet::Execute),
                            actor_anm::roberto.in_set(WwSimSet::Execute),
                            actor_anm::gp1.in_set(WwSimSet::Execute),
                            actor_anm::pf1.in_set(WwSimSet::Execute),
                            actor_anm::great_fairy.in_set(WwSimSet::Execute),
                            actor_anm::boko_moblin.in_set(WwSimSet::Execute),
                            actor_anm::darknut.in_set(WwSimSet::Execute),
                            actor_anm::merchants.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                        (
                            actor_anm::gull_bodies.in_set(WwSimSet::Execute),
                            actor_anm::balloon_bodies.in_set(WwSimSet::Execute),
                            actor_anm::ks_bodies.in_set(WwSimSet::Execute),
                            actor_anm::dr2_bodies.in_set(WwSimSet::Execute),
                            actor_anm::bemos_bodies.in_set(WwSimSet::Execute),
                            actor_anm::kn_bodies.in_set(WwSimSet::Execute),
                            actor_anm::daiocta_bodies.in_set(WwSimSet::Execute),
                            actor_anm::dragon_bodies.in_set(WwSimSet::Execute),
                            actor_anm::boko_bodies.in_set(WwSimSet::Execute),
                            actor_anm::bird_bodies.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                        (
                            actor_anm::dk_bodies.in_set(WwSimSet::Execute),
                            actor_anm::form3_bodies.in_set(WwSimSet::Execute),
                            actor_anm::shmrgrd_bodies.in_set(WwSimSet::Execute),
                            actor_anm::apzl_bodies.in_set(WwSimSet::Execute),
                            actor_anm::figure_bodies.in_set(WwSimSet::Execute),
                            actor_anm::keese_bodies.in_set(WwSimSet::Execute),
                            actor_anm::ivan_bodies.in_set(WwSimSet::Execute),
                            actor_anm::doguu_bodies.in_set(WwSimSet::Execute),
                            actor_anm::homen_bodies.in_set(WwSimSet::Execute),
                            actor_anm::scenery_bodies.in_set(WwSimSet::Execute),
                            actor_anm::gmjwp_bodies.in_set(WwSimSet::Execute),
                            actor_anm::knob_bodies.in_set(WwSimSet::Execute),
                            actor_anm::ikada_bodies.in_set(WwSimSet::Execute),
                            actor_anm::chest_bodies.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                        (
                            actor_anm::bomb_bodies.in_set(WwSimSet::Execute),
                            actor_anm::arrow_bodies.in_set(WwSimSet::Execute),
                            actor_anm::boomerang_bodies.in_set(WwSimSet::Execute),
                            actor_anm::spear_bodies.in_set(WwSimSet::Execute),
                            actor_anm::cannon_bodies.in_set(WwSimSet::Execute),
                            actor_anm::fgmahou_bodies.in_set(WwSimSet::Execute),
                            actor_anm::ff_bodies.in_set(WwSimSet::Execute),
                            actor_anm::jbaba_bodies.in_set(WwSimSet::Execute),
                            actor_anm::bombflower_bodies.in_set(WwSimSet::Execute),
                            actor_anm::esa_bodies.in_set(WwSimSet::Execute),
                            actor_anm::tornado_bodies.in_set(WwSimSet::Execute),
                            actor_anm::nh_bodies.in_set(WwSimSet::Execute),
                            actor_anm::syan_bodies.in_set(WwSimSet::Execute),
                            actor_anm::pickup_bodies.in_set(WwSimSet::Execute),
                        )
                            .chain(),
                    )
                        .chain(),
                    (
                        apzl::control.in_set(WwSimSet::Execute),
                        npc_nz::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        npc_ho::control.in_set(WwSimSet::Execute),
                        npc_hi1::control.in_set(WwSimSet::Execute),
                        npc_fa1::control.in_set(WwSimSet::Execute),
                        toripost::control.in_set(WwSimSet::Execute),
                        majuu_flag::control.in_set(WwSimSet::Execute),
                        goal_flag::control.in_set(WwSimSet::Execute),
                        obj_doguu::control.in_set(WwSimSet::Execute),
                        sss::control.in_set(WwSimSet::Execute),
                        tag_hint::control.in_set(WwSimSet::Execute),
                        tag_md_cb::control.in_set(WwSimSet::Execute),
                        shop::control.in_set(WwSimSet::Execute),
                        zelda::control.in_set(WwSimSet::Execute),
                        obj_hha::control.in_set(WwSimSet::Execute),
                        title::control.in_set(WwSimSet::Execute),
                        shand::control.in_set(WwSimSet::Execute),
                        pirate_flag::control.in_set(WwSimSet::Execute),
                        obj_eff::control.in_set(WwSimSet::Execute),
                        obj_mmrr::control.in_set(WwSimSet::Execute),
                        kamome2::control.in_set(WwSimSet::Execute),
                        crate::text::driver::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        tagkk1::control.in_set(WwSimSet::Execute),
                        steamtag::control.in_set(WwSimSet::Execute),
                        warpt::control.in_set(WwSimSet::Execute),
                        wbird::control.in_set(WwSimSet::Execute),
                        plant::control.in_set(WwSimSet::Execute),
                        quake::control.in_set(WwSimSet::Execute),
                        amiprop::control.in_set(WwSimSet::Execute),
                        msdan::control.in_set(WwSimSet::Execute),
                        msdansb::control.in_set(WwSimSet::Execute),
                        ritem::control.in_set(WwSimSet::Execute),
                        qtkhd::control.in_set(WwSimSet::Execute),
                        (
                            (
                                touseki::control,
                                pt::control,
                                ss::control,
                                oq::control,
                                bl::control,
                                nz::control,
                                ph::control,
                                pw::control,
                                npc_kg2::control,
                                npc_kg1::control,
                                npc_kp1::control,
                            )
                                .chain(),
                            (
                                npc_pm1::control,
                                npc_zk1::control,
                                npc_de1::control,
                                npc_ko1::control,
                                npc_bj1::control,
                                npc_bmcon1::control,
                                npc_ob1::control,
                                npc_kk1::control,
                                npc_bms1::control,
                                npc_gk1::control,
                                npc_kf1::control,
                                npc_ym1::control,
                                npc_sarace::control,
                                npc_yw1::control,
                                mgboard::control,
                                mswing::control,
                                hjump::control,
                                mkanoke::control,
                                klft::control,
                            )
                                .chain(),
                        )
                            .chain()
                            .in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        ground::ground_check.in_set(WwSimSet::Execute),
                        water::water_probe.in_set(WwSimSet::Execute),
                        swim::control.in_set(WwSimSet::Execute),
                        lock::control.in_set(WwSimSet::Execute),
                        // After `lock::control`: `Guard::control` reads `lock.target`, so it must
                        // see this tick's lock, not the previous one (tww `d_a_player_main.cpp:4329`).
                        guard::control.in_set(WwSimSet::Execute),
                        // Publishes `Health::no_damage` before any actor damage system runs.
                        magic_armor::control.in_set(WwSimSet::Execute),
                        part_btk::control.in_set(WwSimSet::Execute),
                        jump::control.in_set(WwSimSet::Execute),
                        roll::control.in_set(WwSimSet::Execute),
                        hop::control.in_set(WwSimSet::Execute),
                        schedule::control.in_set(WwSimSet::Execute),
                        esa::control.in_set(WwSimSet::Execute),
                        ki::control.in_set(WwSimSet::Execute),
                        ff::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        combat::tick_gates.in_set(WwSimSet::Execute),
                        item::apply_selection
                            .in_set(WwSimSet::Execute)
                            .before(item::control),
                    )
                        .chain(),
                    (
                        combat::control.in_set(WwSimSet::Execute),
                        hfuck1::control.in_set(WwSimSet::Execute),
                        jbaba::control.in_set(WwSimSet::Execute),
                        dragon::control.in_set(WwSimSet::Execute),
                        ykgr::control.in_set(WwSimSet::Execute),
                        mkiek::control.in_set(WwSimSet::Execute),
                        tagba1::control.in_set(WwSimSet::Execute),
                        qdghd::control.in_set(WwSimSet::Execute),
                        syan::control.in_set(WwSimSet::Execute),
                        item::control.in_set(WwSimSet::Execute),
                        item_use::control.in_set(WwSimSet::Execute),
                        boomerang::control.in_set(WwSimSet::Execute),
                        enemy::control.in_set(WwSimSet::Execute),
                        balloon::control.in_set(WwSimSet::Execute),
                        fire::control.in_set(WwSimSet::Execute),
                        gull::control.in_set(WwSimSet::Execute),
                        hammer::control.in_set(WwSimSet::Execute),
                        hammerhit::control.in_set(WwSimSet::Execute),
                        bgn3::control.in_set(WwSimSet::Execute),
                        ks::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (combat::reap.in_set(WwSimSet::Execute),).chain(),
                    (bemos::control.in_set(WwSimSet::Execute),).chain(),
                    (
                        swhammer::control.in_set(WwSimSet::Execute),
                        shmrgrd::control.in_set(WwSimSet::Execute),
                        statue::control.in_set(WwSimSet::Execute),
                        taglight::control.in_set(WwSimSet::Execute),
                        swlight::control.in_set(WwSimSet::Execute),
                        obj_swheavy::control.in_set(WwSimSet::Execute),
                        swhit0::control.in_set(WwSimSet::Execute),
                        rockfall::control.in_set(WwSimSet::Execute),
                        wind::control.in_set(WwSimSet::Execute),
                        homen::control.in_set(WwSimSet::Execute),
                        leaves::control.in_set(WwSimSet::Execute),
                        hcbh::control.in_set(WwSimSet::Execute),
                        swpush::control.in_set(WwSimSet::Execute),
                        swflat::control.in_set(WwSimSet::Execute),
                        mflft::control.in_set(WwSimSet::Execute),
                        ojtree::control.in_set(WwSimSet::Execute),
                        hmlif::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        kita::control.in_set(WwSimSet::Execute),
                        gryw::control.in_set(WwSimSet::Execute),
                        vgnfd::control.in_set(WwSimSet::Execute),
                        ylzou::control.in_set(WwSimSet::Execute),
                        kn::control.in_set(WwSimSet::Execute),
                        chuchu::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                )
                    .chain(),
                (
                    (
                        figure::control.in_set(WwSimSet::Execute),
                        salvage::control.in_set(WwSimSet::Execute),
                        obj_nest::control.in_set(WwSimSet::Execute),
                        armos::control.in_set(WwSimSet::Execute),
                        stalfos::control.in_set(WwSimSet::Execute),
                        boko::control.in_set(WwSimSet::Execute),
                        redead::control.in_set(WwSimSet::Execute),
                        iball::control.in_set(WwSimSet::Execute),
                        tama::control.in_set(WwSimSet::Execute),
                        swatk::control.in_set(WwSimSet::Execute),
                        rforce::control.in_set(WwSimSet::Execute),
                        mjdoor::control.in_set(WwSimSet::Execute),
                        vmsms::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (objtime::control.in_set(WwSimSet::Execute),).chain(),
                    (
                        swc00::control.in_set(WwSimSet::Execute),
                        swtdoor::control.in_set(WwSimSet::Execute),
                        tagkb::control.in_set(WwSimSet::Execute),
                        switem::control.in_set(WwSimSet::Execute),
                        nh::control.in_set(WwSimSet::Execute),
                        pirateship::control.in_set(WwSimSet::Execute),
                        helmaroc::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        gohdan::control.in_set(WwSimSet::Execute),
                        dr2::control.in_set(WwSimSet::Execute),
                        gohma::control.in_set(WwSimSet::Execute),
                        phantom_ganon::control.in_set(WwSimSet::Execute),
                        fgmahou::control.in_set(WwSimSet::Execute),
                        puppet_ganon::control.in_set(WwSimSet::Execute),
                        gntakis::control.in_set(WwSimSet::Execute),
                        xfuta::control.in_set(WwSimSet::Execute),
                        gaship2::control.in_set(WwSimSet::Execute),
                        eayogn::control.in_set(WwSimSet::Execute),
                        bwds::control.in_set(WwSimSet::Execute),
                        bwdg::control.in_set(WwSimSet::Execute),
                        doguud::control.in_set(WwSimSet::Execute),
                        ktaruo::control.in_set(WwSimSet::Execute),
                        gaship::control.in_set(WwSimSet::Execute),
                        hhyu::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                    (
                        xtower::control.in_set(WwSimSet::Execute),
                        tpota::control.in_set(WwSimSet::Execute),
                        bitem::control.in_set(WwSimSet::Execute),
                        kytag03::control.in_set(WwSimSet::Execute),
                        kytag05::control.in_set(WwSimSet::Execute),
                    )
                        .chain(),
                )
                    .chain(),
                (
                    pickup::control.in_set(WwSimSet::Execute),
                    (npc_ah::control, npc_aj1::control)
                        .chain()
                        .in_set(WwSimSet::Execute),
                    marlon::control.in_set(WwSimSet::Execute),
                    npc_btsw2::control.in_set(WwSimSet::Execute),
                    npc_jb1::control.in_set(WwSimSet::Execute),
                    npc_tt::control.in_set(WwSimSet::Execute),
                    ebomzo::control.in_set(WwSimSet::Execute),
                    sk2::control.in_set(WwSimSet::Execute),
                    rohat::control.in_set(WwSimSet::Execute),
                    nzg::control.in_set(WwSimSet::Execute),
                    smtoge::control.in_set(WwSimSet::Execute),
                    hys::control.in_set(WwSimSet::Execute),
                    ygcwp::control.in_set(WwSimSet::Execute),
                    ygawa::control.in_set(WwSimSet::Execute),
                    (trap::control, collision::remember_move_from)
                        .chain()
                        .in_set(WwSimSet::Execute),
                    link_move::control.in_set(WwSimSet::Execute),
                    player_pose::control.in_set(WwSimSet::Execute),
                    anim_clock::advance.in_set(WwSimSet::Execute),
                    (collision::splice_moving, walk::walk)
                        .chain()
                        .in_set(WwSimSet::Execute),
                    swim::surface.in_set(WwSimSet::Execute),
                )
                    .chain(),
                (bodies::attach_spawned
                    .in_set(WwSimSet::Execute)
                    .before(contact_run::run),),
                (
                    bodies::follow.in_set(WwSimSet::Execute),
                    (balancelift::control
                        .in_set(WwSimSet::Execute)
                        .before(contact_run::run),),
                )
                    .chain(),
                (
                    ship::control.in_set(WwSimSet::Execute),
                    area::clamp_to_area.in_set(WwSimSet::Execute),
                    transition::check.in_set(WwSimSet::Execute),
                    sea::sea_tick.in_set(WwSimSet::Execute),
                    warship::control.in_set(WwSimSet::Execute),
                    health::apply_damage.in_set(WwSimSet::Execute),
                    health::drink.in_set(WwSimSet::Execute),
                    player_pose::hurt_reaction.in_set(WwSimSet::Execute),
                    death::check.in_set(WwSimSet::Execute),
                    cleared::control.in_set(WwSimSet::Execute),
                    (att::control
                        .in_set(WwSimSet::Execute)
                        .before(contact_run::run),),
                    (hitobj::control
                        .in_set(WwSimSet::Execute)
                        .before(contact_run::run),),
                    contact_run::run.in_set(WwSimSet::Execute),
                    actor_damage::control.in_set(WwSimSet::Execute),
                    frame::advance.in_set(WwSimSet::After),
                )
                    .chain(),
                (
                    yboil::control.in_set(WwSimSet::Execute),
                    lamp::control.in_set(WwSimSet::Execute),
                    rflw::control.in_set(WwSimSet::Execute),
                    gtaki::control.in_set(WwSimSet::Execute),
                    tact::control.in_set(WwSimSet::Execute),
                    swtact::control.in_set(WwSimSet::Execute),
                    warpfo::control.in_set(WwSimSet::Execute),
                    atdoor::control.in_set(WwSimSet::Execute),
                    npc_km1::control.in_set(WwSimSet::Execute),
                    wlvtag::control.in_set(WwSimSet::Execute),
                    vfan::control.in_set(WwSimSet::Execute),
                    htobi3::control.in_set(WwSimSet::Execute),
                    branch::control.in_set(WwSimSet::Execute),
                )
                    .chain(),
                (
                    hami2::control.in_set(WwSimSet::Execute),
                    ashut::control.in_set(WwSimSet::Execute),
                    hami3::control.in_set(WwSimSet::Execute),
                    floormaster::control.in_set(WwSimSet::Execute),
                    andsw0::control.in_set(WwSimSet::Execute),
                    gnbtaki::control.in_set(WwSimSet::Execute),
                )
                    .chain(),
                (
                    msdansub2::control.in_set(WwSimSet::Execute),
                    swpropeller::control.in_set(WwSimSet::Execute),
                    ohatch::control.in_set(WwSimSet::Execute),
                    shutter2::control.in_set(WwSimSet::Execute),
                    auzu::control.in_set(WwSimSet::Execute),
                    hole::control.in_set(WwSimSet::Execute),
                    toge::control.in_set(WwSimSet::Execute),
                    lbridge::control.in_set(WwSimSet::Execute),
                    bridge::control.in_set(WwSimSet::Execute),
                    tornado::control.in_set(WwSimSet::Execute),
                    stair::control.in_set(WwSimSet::Execute),
                    sail::control.in_set(WwSimSet::Execute),
                    ferris::control.in_set(WwSimSet::Execute),
                    bita::control.in_set(WwSimSet::Execute),
                    coming3::control.in_set(WwSimSet::Execute),
                    grid::control.in_set(WwSimSet::Execute),
                    light::control.in_set(WwSimSet::Execute),
                ),
            )
                .chain(),
            (
                dekuitem::control.in_set(WwSimSet::Execute),
                ospbox::control.in_set(WwSimSet::Execute),
                bwd::control.in_set(WwSimSet::Execute),
                sbox::control.in_set(WwSimSet::Execute),
                tagetc::control.in_set(WwSimSet::Execute),
                warpgn::control.in_set(WwSimSet::Execute),
                warpmj::control.in_set(WwSimSet::Execute),
                waterfall::control.in_set(WwSimSet::Execute),
                canon2::control.in_set(WwSimSet::Execute),
                ep::control.in_set(WwSimSet::Execute),
            )
                .chain(),
            (
                vrbox2::control.in_set(WwSimSet::Execute),
                hlift::control.in_set(WwSimSet::Execute),
                lstair::control.in_set(WwSimSet::Execute),
                buoyrace::control.in_set(WwSimSet::Execute),
                scenery::control.in_set(WwSimSet::Execute),
                arrowice::control.in_set(WwSimSet::Execute),
                drift::control.in_set(WwSimSet::Execute),
                bg::control.in_set(WwSimSet::Execute),
                leaflift::control.in_set(WwSimSet::Execute),
                mtest::control.in_set(WwSimSet::Execute),
                dai::control.in_set(WwSimSet::Execute),
                zouk::control.in_set(WwSimSet::Execute),
                warpls::control.in_set(WwSimSet::Execute),
                mshokki::control.in_set(WwSimSet::Execute),
                arrowlight::control.in_set(WwSimSet::Execute),
                eskban::control.in_set(WwSimSet::Execute),
                warpdm20::control.in_set(WwSimSet::Execute),
                coming::control.in_set(WwSimSet::Execute),
                coming2::control.in_set(WwSimSet::Execute),
                ba1::control_draw.in_set(WwSimSet::After),
            )
                .chain(),
        )
            .chain(),
    );
}

pub mod auction;

pub mod bridge;
pub mod dekuitem;
pub mod dk;
pub mod ferris;
pub mod knob00;
pub mod ks;
pub mod kui;
pub mod mshokki;
pub mod ospbox;
pub mod sail;
pub mod title;
pub mod warpdm20;
pub mod warpls;
