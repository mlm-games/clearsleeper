use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;
use glam::Vec3;

use super::actor::Actor;
use super::arrow;
use super::boomerang;
use super::chardata::CharTable;
use super::collision::Collision;
use super::combat::Combat;
use super::events::{SimEvent, SimEvents};
use super::flags::ZoneActors;
use super::ground;
use super::hammer;
use super::hammerhit;
use super::health::Health;
use super::hookshot;
use super::inventory::{Got, slot_of};
use super::pickup;
use super::player::Player;
use super::sea::Sea;
use super::stream;
use super::walk;
use super::water;

pub const IBALL_ACTORS: [&str; 1] = ["Iball"];

pub const MODE_WAIT: u8 = 0x0;
pub const MODE_WATER: u8 = 0x1;

pub const RADIUS: f32 = 30.0;
pub const HEIGHT: f32 = 80.0;
pub const GRAVITY: f32 = -7.0;
pub const MAX_FALL: f32 = -100.0;
pub const BOUNCE: f32 = 0.5;
pub const MOVE_DELAY: i32 = 32;
pub const LAND_GATE: f32 = 0.5;

const LIFT: f32 = 40.0;
const SWORD_OFFSET: f32 = 20.0;
const SWORD_REACH: f32 = 20.0;
const CUT_FIRST: u32 = 1;
const CUT_LAST: u32 = 6;

const SE_START: u32 = 0x5802;
const SE_BREAK: u32 = 0x5816;
/// `JA_SE_OBJ_FALL_MAGMA_S` (`JAZelAudio_SE.h:1816`), the lava death's sound.
const SE_LAVA: u32 = 0x691B;
/// `old.pos.y + 30 + mYOffset` (`d_a_ib.cpp:3344-3346`), the lava probe's height.
const LAVA_PROBE: f32 = 70.0;

const ITEM_COUNT: usize = 8;
const HEART: u8 = 0x00;
const GREEN_RUPEE: u8 = 0x01;
const YELLOW_RUPEE: u8 = 0x03;
const TRIPLE_HEART: u8 = 0x1E;
const JOY_PENDANT: u8 = 0x1F;
const SKULL_NECKLACE: u8 = 0x45;
const BOKOBABA_SEED: u8 = 0x46;
const GOLDEN_FEATHER: u8 = 0x47;
const KNIGHTS_CREST: u8 = 0x48;
const RED_JELLY: u8 = 0x49;
const GREEN_JELLY: u8 = 0x4A;
const BLUE_JELLY: u8 = 0x4B;
const ITEM_SPEED_F: f32 = 10.0;
const ITEM_SPEED_Y: f32 = 53.0;
const ITEM_RAND_SPEED_F: f32 = 4.0;
const ITEM_GRAVITY: f32 = -6.0;
const SEED: u32 = 0x9E37_79B9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    Idle,
    Sword,
    Hammer,
    Hook,
    Arrow,
    FireArrow,
    IceArrow,
    LightArrow,
    Boomerang,
}

impl At {
    fn reach(self) -> f32 {
        match self {
            Self::Sword => SWORD_REACH,
            Self::Hammer => hammer::AT_RADIUS,
            Self::Hook => hookshot::CAPSULE_RADIUS,
            Self::Arrow | Self::FireArrow | Self::IceArrow | Self::LightArrow => {
                arrow::CAPSULE_RADIUS
            }
            Self::Boomerang => boomerang::CAPSULE_RADIUS,
            Self::Idle => 0.0,
        }
    }

    fn shaft(self) -> bool {
        matches!(
            self,
            Self::Arrow | Self::FireArrow | Self::IceArrow | Self::LightArrow
        )
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Iball {
    pub mode: u8,
    pub timer: i32,
    pub speed: Vec3,
    pub speed_f: f32,
    pub prev_speed_y: f32,
    pub gravity: f32,
    pub grounded: bool,
    pub played_se: bool,
    pub placed: bool,
    /// The lava face under the ball burned it (`d_a_ib.cpp:3340-3372`).
    pub burned: bool,
    /// The port's stand-in for `cM_rnd` in the item burst (the sim has no global RNG).
    pub seed: u32,
}

impl Iball {
    pub fn spawn() -> Self {
        Self {
            mode: MODE_WAIT,
            timer: 0,
            speed: Vec3::ZERO,
            speed_f: 0.0,
            prev_speed_y: 0.0,
            gravity: GRAVITY,
            grounded: false,
            played_se: false,
            placed: false,
            burned: false,
            seed: SEED,
        }
    }

    fn centre(&self, pos: Vec3) -> Vec3 {
        Vec3::new(pos.x, pos.y + LIFT, pos.z)
    }

    fn place(&mut self, actor: &mut Actor) {
        self.placed = true;
        actor.pos.y -= LIFT;
    }

    fn check_geo(&mut self, actor: &mut Actor, solid: Option<&Collision>, sea: Option<&Sea>) {
        self.timer = self.timer.saturating_add(1);
        self.prev_speed_y = self.speed.y;
        if self.timer > MOVE_DELAY {
            let (speed, _) = stream::calc_speed(
                self.speed_f,
                actor.angle[1],
                self.speed.y,
                self.gravity,
                MAX_FALL,
            );
            self.speed = speed;
            let from = actor.pos;
            actor.pos += self.speed;
            if let Some(solid) = solid {
                actor.pos = solid.slide(from, actor.pos);
            }
        }
        if let Some(floor) = ground::surface(solid, actor.pos)
            && actor.pos.y < floor
        {
            actor.pos.y = floor;
        }
        // `d_a_ib.cpp:3340-3372`: the lava face under the ball burns it. The
        // reference probes at `old.pos.y + 30 + mYOffset`; the port keeps no old
        // position, so the current one stands in.
        if let Some(solid) = solid {
            let probe = Vec3::new(actor.pos.x, actor.pos.y + LAVA_PROBE, actor.pos.z);
            let lava = solid
                .ground_cross_below(probe)
                .filter(|hit| {
                    solid.attribute_code(hit.tri) == Some(super::ground_code::AttrCode::Lava)
                })
                .map(|hit| hit.height);
            if let Some(lava_y) = lava {
                let floor = solid
                    .ground_at(actor.pos.x, actor.pos.z)
                    .unwrap_or(f32::NEG_INFINITY);
                let depth = lava_y - floor;
                if (depth < 20.0 && lava_y > actor.pos.y)
                    || (depth >= 20.0 && lava_y > actor.pos.y + 20.0)
                {
                    self.burned = true;
                }
            }
        }
        let resting = ground::grounded(solid, actor.pos);
        let landing = resting && !self.grounded;
        self.grounded = resting;
        if self.mode == MODE_WATER {
            self.mode_water(actor, sea);
        } else {
            self.mode_wait(actor, sea, landing);
        }
    }

    fn mode_wait(&mut self, actor: &mut Actor, sea: Option<&Sea>, landing: bool) {
        if landing {
            self.prev_speed_y *= BOUNCE;
            if self.prev_speed_y > self.gravity - LAND_GATE {
                self.speed_f = 0.0;
            } else {
                self.speed = Vec3::new(0.0, -self.prev_speed_y, 0.0);
            }
        }
        let (wet, sea_y) = water::probe(sea, actor.pos.x, actor.pos.z);
        if wet && sea_y > actor.pos.y {
            self.mode = MODE_WATER;
            actor.pos.y = sea_y;
        }
    }

    fn mode_water(&mut self, actor: &mut Actor, sea: Option<&Sea>) {
        let (wet, sea_y) = water::probe(sea, actor.pos.x, actor.pos.z);
        if !wet || sea_y < actor.pos.y {
            self.mode = MODE_WAIT;
        }
        if wet {
            actor.pos.y = sea_y;
        }
    }

    fn swept_reach(&self, from: Vec3, to: Vec3, pos: Vec3, reach: f32) -> bool {
        walk::swept(from, to, self.centre(pos), RADIUS + reach)
    }

    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0
    }

    fn rnd_f(&mut self, range: f32) -> f32 {
        self.rnd() * range
    }

    fn rnd_fx(&mut self, range: f32) -> f32 {
        (self.rnd() * 2.0 - 1.0) * range
    }

    /// `daIball_c::createItem` (`d_a_ib.cpp:3658-3994`): the burst of items an
    /// alive-ball holds, one per character-table slot.
    fn create_item(
        &mut self,
        actor: &Actor,
        table: Option<&CharTable>,
        got: &Got,
        health: &Health,
        commands: &mut Commands,
    ) {
        let ad_id = (actor.parameters & 0xFFFF) as usize;
        let bit_no = ((actor.parameters >> 16) & 0xFF) as i32;
        for slot in 0..ITEM_COUNT {
            let mut item = table
                .and_then(|table| Some(table.get_inf(table.item(slot)?, ad_id)))
                .unwrap_or(0xFF);
            if limited_item(item) {
                if matches!(bit_no, -1 | 0x1F | 0xFF) || is_item_for_ib(got, item) {
                    item = YELLOW_RUPEE;
                }
            } else if non_saved_emono(item) {
                if bit_no != 0 {
                    item = YELLOW_RUPEE;
                }
            }
            let sign = if self.rnd_fx(1.0) < 0.0 { -1.0 } else { 1.0 };
            let speed_f = sign * ITEM_SPEED_F + self.rnd_fx(ITEM_RAND_SPEED_F);
            let angle_y = walk::to_s16(self.rnd_f(0x7FFF as f32));
            let item = item_no_by_life(item, health);
            let parameters = u32::from(item);
            commands.spawn((
                Actor {
                    name: pickup::ITEM_ACTORS[0].to_owned(),
                    parameters,
                    pos: self.centre(actor.pos),
                    angle: [0, angle_y, 0],
                    set_id: 0,
                    room: actor.room,
                    ..Default::default()
                },
                pickup::Pickup::thrown(
                    parameters,
                    speed_f,
                    ITEM_SPEED_Y + self.rnd_f(10.0),
                    ITEM_GRAVITY,
                ),
            ));
        }
    }
}

/// `isLimitedItem` (`d_item.cpp:2811-2817`): only the blue chu jelly is limited.
fn limited_item(item: u8) -> bool {
    item == BLUE_JELLY
}

/// `isNonSavedEmono` (`d_item.cpp:2819-2828`).
fn non_saved_emono(item: u8) -> bool {
    matches!(
        item,
        JOY_PENDANT
            | SKULL_NECKLACE
            | BOKOBABA_SEED
            | GOLDEN_FEATHER
            | KNIGHTS_CREST
            | RED_JELLY
            | GREEN_JELLY
    )
}

/// `fopAcM_isItemForIb` (`f_op_actor_mng.h:422-431`). The port's obtained bits are
/// per inventory slot with three bits each, so the item's own bit stands for the
/// reference's item-table index; the blue jelly's save switch is not modeled.
fn is_item_for_ib(got: &Got, item: u8) -> bool {
    if item == BLUE_JELLY {
        return false;
    }
    let bit = match item {
        0x26 | 0x35 => 1,
        0x36 => 2,
        _ => 0,
    };
    slot_of(item).is_some_and(|slot| got.has(slot, bit))
}

/// `getItemNoByLife` (`d_item.cpp:2859-2878`): a full-health player gets a rupee
/// instead of a heart.
fn item_no_by_life(item: u8, health: &Health) -> u8 {
    let max = i32::from(health.max & 0xFC);
    if max == 0 {
        return item;
    }
    let percent = (100 * i32::from(health.units)) / max;
    if percent != 100 {
        return item;
    }
    match item {
        HEART => GREEN_RUPEE,
        TRIPLE_HEART => YELLOW_RUPEE,
        other => other,
    }
}

fn cyl_touches(base: Vec3, radius: f32, height: f32, at: Vec3, reach: f32) -> bool {
    let dx = at.x - base.x;
    let dz = at.z - base.z;
    let span = radius + reach;
    if span * span < dx * dx + dz * dz {
        return false;
    }
    at.y + reach >= base.y && at.y - reach <= base.y + height
}

#[derive(SystemParam)]
pub struct Watch<'w, 's> {
    collision: Option<Res<'w, Collision>>,
    sea: Option<Res<'w, Sea>>,
    combat: Res<'w, Combat>,
    cut: Res<'w, hammer::Cut>,
    players: Query<'w, 's, &'static Player>,
    arrows: Query<'w, 's, &'static arrow::Arrow>,
    bolts: Query<'w, 's, &'static boomerang::Boomerang>,
    chains: Query<'w, 's, &'static hookshot::Hookshot>,
    hammers: Query<'w, 's, &'static hammer::Hammer>,
}

fn source_at(watch: &Watch<'_, '_>) -> At {
    if watch
        .chains
        .iter()
        .any(|chain| chain.phase != hookshot::Phase::Wait)
    {
        return At::Hook;
    }
    for shaft in watch.arrows.iter() {
        if shaft.phase != arrow::Phase::Flying {
            continue;
        }
        return match shaft.kind {
            arrow::TYPE_FIRE => At::FireArrow,
            arrow::TYPE_ICE => At::IceArrow,
            arrow::TYPE_LIGHT => At::LightArrow,
            _ => At::Arrow,
        };
    }
    if watch
        .bolts
        .iter()
        .any(|bolt| bolt.parameter == boomerang::MODE_THROW)
    {
        return At::Boomerang;
    }
    if watch.cut.kind != hammer::CUT_NONE && watch.hammers.iter().any(|hammer| hammer.striking()) {
        return At::Hammer;
    }
    if watch.combat.active && watch.combat.frame >= CUT_FIRST && watch.combat.frame < CUT_LAST {
        return At::Sword;
    }
    At::Idle
}

fn struck(ball: &Iball, actor: &Actor, at: At, watch: &Watch<'_, '_>, player: &Player) -> bool {
    match at {
        At::Sword => {
            let tip = Vec3::new(
                player.pos.x + SWORD_OFFSET * player.yaw.sin(),
                player.pos.y,
                player.pos.z + SWORD_OFFSET * player.yaw.cos(),
            );
            cyl_touches(actor.pos, RADIUS, HEIGHT, tip, at.reach())
        }
        At::Hammer => {
            hammerhit::reaches(actor.pos, player.pos)
                || hammerhit::reaches(actor.pos, hammer::strike_origin(player))
        }
        At::Hook => watch.chains.iter().any(|chain| {
            if chain.phase == hookshot::Phase::Wait {
                return false;
            }
            if walk::within(chain.pos, ball.centre(actor.pos), RADIUS + at.reach()) {
                return true;
            }
            chain.phase == hookshot::Phase::Shot
                && ball.swept_reach(
                    chain.pos,
                    chain.pos + chain.heading * hookshot::SHOT_STEP,
                    actor.pos,
                    at.reach(),
                )
        }),
        At::Boomerang => watch.bolts.iter().any(|bolt| {
            bolt.parameter == boomerang::MODE_THROW
                && walk::within(bolt.pos, ball.centre(actor.pos), RADIUS + at.reach())
        }),
        _ if at.shaft() => watch.arrows.iter().any(|shaft| {
            shaft.phase == arrow::Phase::Flying
                && ball.swept_reach(shaft.pos - shaft.speed, shaft.pos, actor.pos, at.reach())
        }),
        _ => false,
    }
}

pub fn is_iball(name: &str) -> bool {
    IBALL_ACTORS.contains(&name)
}

pub fn control(
    watch: Watch<'_, '_>,
    table: Option<Res<CharTable>>,
    got: Res<Got>,
    health: Res<Health>,
    mut zones: ResMut<ZoneActors>,
    mut events: ResMut<SimEvents>,
    mut balls: Query<(Entity, &mut Actor, &mut Iball), Without<Player>>,
    mut commands: Commands,
) {
    let solid = watch.collision.as_deref();
    let sea = watch.sea.as_deref();
    let Some(player) = watch.players.iter().next().copied() else {
        return;
    };
    let at = source_at(&watch);
    let mut gone: Vec<(Entity, i8, u16)> = Vec::new();
    for (entity, mut actor, mut ball) in &mut balls {
        let actor = &mut *actor;
        let ball = &mut *ball;
        if !ball.placed {
            ball.place(actor);
        }
        if !ball.played_se {
            ball.played_se = true;
            events.list.push(SimEvent::Se(SE_START));
        }
        ball.check_geo(actor, solid, sea);
        if ball.burned {
            events.list.push(SimEvent::Se(SE_LAVA));
            gone.push((entity, actor.room, actor.set_id));
            continue;
        }
        if struck(ball, actor, at, &watch, &player) {
            events.list.push(SimEvent::Se(SE_BREAK));
            ball.create_item(actor, table.as_deref(), &got, &health, &mut commands);
            gone.push((entity, actor.room, actor.set_id));
        }
    }
    for (entity, room, set_id) in gone {
        zones.mark_done(room, set_id);
        let _ = commands.entity(entity).despawn();
    }
}
