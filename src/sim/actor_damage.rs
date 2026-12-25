use bevy_ecs::prelude::*;
use glam::Vec3;

use super::actor::Actor;
use super::bodies::{self, AtMeta, Volume};
use super::combat::Combat;
use super::contact::{AT_SPRM_SET, ObjSet, TG_SPRM_GRP_ALL, TG_SPRM_SET};
use super::contact_hit::{AtObj, TgObj};
use super::contact_run::{ContactBodies, ContactObj};
use super::damage_resolve::Attacker;
use super::events::{SimEvent, SimEvents};
use super::guard::Guard;
use super::health::Health;
use super::magic_armor::MagicArmor;
use super::player::Player;
use super::shape::Shape;

/// `cCcD_AtSPrm_VsPlayer_e` (`include/SSystem/SComponent/c_cc_d.h:23`).
const AT_SPRM_VS_PLAYER: u32 = 0x04;

/// `d_a_player_main.cpp:5153` sets `mDamageWaitTimer = m_HIO->mDam.m.field_0x2` on a landed
/// blow; `d_a_player_HIO_data.inc:214` gives that field 20.
pub const DAMAGE_WAIT_TICKS: i16 = 20;

/// `daPy_lk_c::mDamageWaitTimer` (`include/d/actor/d_a_player.h:482`), decremented by
/// `checkDamage` (`d_a_player_main.cpp:5059-5061`) while the player is not in a damage proc.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct DamageWait(pub i16);

/// `daPy_lk_c::l_cyl_src` (`d_a_player_main_data.inc:43-70`): the radius-30, height-125 player TG
/// cylinder, whose type excludes water, wind, light and the two unknown attack types.
const PLAYER_TG_TYPE: u32 = !(0x40 | 0x100 | 0x20000 | 0x200000 | 0x400000 | 0x800000);

/// The shape this volume reaches with once its owner is at `origin`, including triangles whose
/// vertices are stored in world coordinates rather than as a centre plus offset.
fn world_shape(volume: &Volume, origin: Vec3) -> Shape {
    let mut shape = volume.shape();
    if shape.is_triangle() {
        shape.verts = [
            shape.verts[0] + origin,
            shape.verts[1] + origin,
            shape.verts[2] + origin,
        ];
        shape.pos = (shape.verts[0] + shape.verts[1] + shape.verts[2]) * (1.0 / 3.0);
    } else {
        shape.pos += origin;
    }
    shape
}

/// `dCcS::Move`'s AT half for every stage actor's registered AT body against the player's TG
/// cylinder (`d_a_player_main.cpp:12215`, `:5132-5159`). `cCcS::ChkNoHitAtTg`
/// (`d_cc_s.cpp:101-112`) keeps only attack objects whose `VsPlayer` group reaches the player and
/// whose `SrcObjAt Type` shares a bit with `l_cyl_src.mObjTg.mType`; `CalcTgPlusDmg`
/// (`d_cc_s.cpp:126-131`) feeds `GetAtAtp()` to `setDamagePoint`, and `GetAtSpl()` is what
/// `checkSuccessGuard` reads (`d_a_player_main.cpp:5139-5149`, `d_cc_s.cpp:83-107`).
pub fn control(
    mut wait: ResMut<DamageWait>,
    mut actors: Query<(&Actor, &ContactBodies)>,
    players: Query<(Entity, &Player)>,
    mut health: ResMut<Health>,
    mut guard: ResMut<Guard>,
    mut combat: ResMut<Combat>,
    armor: Res<MagicArmor>,
    mut events: ResMut<SimEvents>,
) {
    if wait.0 > 0 {
        wait.0 -= 1;
        return;
    }
    let Ok((player_entity, player)) = players.single() else {
        return;
    };
    let mut ats: Vec<(AtMeta, AtObj)> = Vec::new();
    for (actor, _) in &actors {
        let Some(volumes) = bodies::rows_for(&actor.name) else {
            continue;
        };
        for volume in volumes {
            let Some(meta) = volume.atk() else {
                continue;
            };
            let set = volume.obj().set;
            if set.at_sprm & (AT_SPRM_SET | AT_SPRM_VS_PLAYER) != AT_SPRM_SET | AT_SPRM_VS_PLAYER {
                continue;
            }
            let at_sprm = set.at_sprm;
            let shape = world_shape(volume, actor.pos);
            ats.push((
                meta,
                AtObj::new(
                    shape,
                    at_sprm,
                    &meta,
                    Attacker {
                        name: actor.name.clone(),
                        pos: actor.pos,
                        speed: actor.speed,
                        ..Default::default()
                    },
                    actor.weight_uc,
                    0,
                ),
            ));
        }
    }
    if ats.is_empty() {
        return;
    }
    let mut player_bodies = ContactBodies::default();
    player_bodies.add(
        Shape::cylinder(player.pos, bodies::DEFAULT_RADIUS, bodies::DEFAULT_HEIGHT),
        ContactObj {
            set: ObjSet {
                tg_sprm: TG_SPRM_SET | TG_SPRM_GRP_ALL,
                tg_type: PLAYER_TG_TYPE,
                ..ObjSet::default()
            },
            g_stts: Some(Default::default()),
            gobj_inf: Some(Default::default()),
        },
    );
    let tg = [TgObj::new(player_entity, &player_bodies, 0, None)];
    let at_objs: Vec<AtObj> = ats.iter().map(|(_, at)| at.clone()).collect();
    let mut landed = false;
    for crossing in super::contact_hit::at_tg(&at_objs, &tg) {
        let Some((meta, at)) = ats.get(crossing.at) else {
            continue;
        };
        let attacker = at.atk.ac.as_ref().map(|ac| ac.pos).unwrap_or(player.pos);
        if super::guard::hurt(
            &mut health,
            &mut guard,
            player,
            attacker,
            meta.at_atp,
            meta.at_spl,
            armor.protects(),
        ) {
            continue;
        }
        landed = true;
        combat.soup = false;
        events.list.push(SimEvent::Hurt);
        let _ = crossing.cross;
    }
    if landed {
        wait.0 = DAMAGE_WAIT_TICKS;
    }
}
