use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;
use glam::Vec3;

use super::actor::Actor;
use super::events::{SimEvent, SimEvents};
use super::health::Health;
use super::item::{BOOMERANG, FIRST_ARROW, FIRST_BOMB, Held, LAST_ARROW, LAST_BOMB};
use super::player::Player;

pub const ITEM_ACTORS: [&str; 2] = ["item", "itemFLY"];

const NO_GET_TICKS: u8 = 16;
const MAX_LIFE: u8 = 0x50;
const HEART_ITEMS: u8 = 0x00;
const FIRST_RUPEE: u8 = 0x01;
const LAST_RUPEE: u8 = 0x06;
const SILVER_RUPEE: u8 = 0x0F;
const HEART_PIECE: u8 = 0x07;
const HEART_CONTAINER: u8 = 0x08;
const TRIPLE_HEART: u8 = 0x1E;
const RUPEE_VALUES: [u32; LAST_RUPEE as usize - FIRST_RUPEE as usize + 1] = [1, 5, 10, 20, 50, 100];

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rupees {
    pub count: u32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Pickup {
    pub item: u8,
    pub timer: u8,
    pub speed_f: f32,
    pub speed_y: f32,
    pub gravity: f32,
}

pub fn is_pickup(name: &str) -> bool {
    ITEM_ACTORS.contains(&name)
}

impl Pickup {
    pub fn spawn(parameters: u32) -> Self {
        Self {
            item: (parameters & 0xFF) as u8,
            timer: 0,
            speed_f: 0.0,
            speed_y: 0.0,
            gravity: 0.0,
        }
    }

    /// `fopAcM_fastCreateItem`: the item's forward speed, vertical launch speed and gravity.
    /// Hearts double the forward speed before the create.
    pub fn thrown(parameters: u32, speed_f: f32, speed_y: f32, gravity: f32) -> Self {
        let item = (parameters & 0xFF) as u8;
        let speed_f = if is_heart(item) {
            2.0 * speed_f
        } else {
            speed_f
        };
        Self {
            item,
            timer: 0,
            speed_f,
            speed_y,
            gravity,
        }
    }

    pub fn launch(&self) -> Vec3 {
        Vec3::new(self.speed_f.sin(), self.speed_y, self.speed_f.cos())
    }

    /// The pickup's own collision radius, `dItem_data::getR` (`d_item_data.cpp:8177-8250`): the
    /// heart piece and container and the arrow bundles are `0x32` (50), the rupees `0x23` (35)
    /// and everything else `0x1E` (30).
    fn radius(&self) -> f32 {
        match self.item {
            HEART_PIECE | HEART_CONTAINER => 50.0,
            FIRST_RUPEE..=LAST_RUPEE | SILVER_RUPEE => 35.0,
            FIRST_ARROW..=LAST_ARROW => 50.0,
            _ => 30.0,
        }
    }

    pub fn size(&self) -> f32 {
        match self.item {
            HEART_PIECE => 14.0,
            HEART_CONTAINER => 20.0,
            _ => 10.0,
        }
    }

    fn takes(&self) -> bool {
        matches!(
            self.item,
            HEART_ITEMS
                | FIRST_RUPEE..=LAST_RUPEE
                | SILVER_RUPEE
                | HEART_PIECE
                | HEART_CONTAINER
                | FIRST_BOMB..=LAST_BOMB
                | FIRST_ARROW..=LAST_ARROW
                | BOOMERANG
                | 0x16 | 0x1a | 0x28 | 0x38..=0x3f | 0x42..=0x43 | 0x4c..=0x4e | 0x61..=0x6b | 0x6d..=0x72
        ) || super::inventory::slot_of(self.item).is_some()
    }
}

fn is_heart(item: u8) -> bool {
    matches!(item, HEART_ITEMS | TRIPLE_HEART)
}

/// `dMeter_LifeMove` (`d_meter.cpp:1444-1467`) writes the life a pickup leaves behind: a piece
/// of heart or a heart container raises the ceiling and the life settles on the whole hearts
/// under it.
fn apply(item: u8, health: &mut Health, rupees: &mut Rupees, held: &mut Held) {
    match item {
        HEART_ITEMS => health.heal(4),
        FIRST_RUPEE..=LAST_RUPEE => {
            rupees.count = rupees
                .count
                .saturating_add(RUPEE_VALUES[(item - FIRST_RUPEE) as usize]);
        }
        SILVER_RUPEE => rupees.count = rupees.count.saturating_add(200),
        HEART_PIECE | 0x3f => {
            health.max = health.max.saturating_add(1).min(MAX_LIFE);
            health.units = health.ceiling();
        }
        HEART_CONTAINER => {
            health.max = health.max.saturating_add(4).min(MAX_LIFE);
            health.units = health.ceiling();
        }
        FIRST_BOMB..=LAST_BOMB | FIRST_ARROW..=LAST_ARROW | BOOMERANG | super::item::HOOKSHOT => {
            held.equip(item)
        }
        // tww/src/d/d_item.cpp:669-676,733-738,792-797.
        0x16 => health.heal(40),
        0x1a => rupees.count = rupees.count.saturating_add(10),
        0x27 => held.equip(LAST_ARROW),
        0x31 => held.equip(LAST_BOMB),
        _ => {}
    }
}

#[derive(SystemParam)]
pub struct Award<'w> {
    health: ResMut<'w, Health>,
    rupees: ResMut<'w, Rupees>,
    held: ResMut<'w, Held>,
    equipped: ResMut<'w, super::inventory::Equipped>,
    got: ResMut<'w, super::inventory::Got>,
    collect: ResMut<'w, super::flags::Collect>,
    charts: ResMut<'w, super::flags::Charts>,
    dungeon: ResMut<'w, super::flags::MemBits>,
    keys: ResMut<'w, super::inventory::SmallKeys>,
}

impl Award<'_> {
    // tww/src/d/d_item.cpp:533-536: loose items, chest rewards and demo presents use one dispatch.
    pub fn give(&mut self, item: u8) {
        apply(item, &mut self.health, &mut self.rupees, &mut self.held);
        if let Some(slot) = super::inventory::slot_of(item) {
            // tww/src/d/d_item.cpp:616-641,708-737,817-835
            let bit = match item {
                0x26 | 0x35 => 1,
                0x36 => 2,
                _ => 0,
            };
            self.got.gain(slot, bit);
            self.equipped.set(
                slot,
                if (0x0c..=0x0e).contains(&item) {
                    0x31
                } else {
                    item
                },
            );
        }
        // tww/src/d/d_item.cpp:740-744,847-896,952-965,1030-1117
        match item {
            0x28 => self.collect.set(2, 0),
            0x38..=0x3a => self.collect.set(0, item - 0x38),
            0x3b..=0x3c => self.collect.set(1, item - 0x3b),
            0x3d => self.collect.set(0, 0),
            0x3e => self.collect.set(0, 3),
            0x42..=0x43 => self.collect.set(3 + item - 0x42, 0),
            // `item_func_key` (`d_item.cpp`): a small key counts on the stage's key word
            // (`dSv_memBit_c::mKeyNum`, `d_save.h:675`).
            0x15 => self.keys.count = self.keys.count.saturating_add(1),
            0x4c => self.dungeon.on_map(),
            0x4d => self.dungeon.on_compass(),
            0x4e => self.dungeon.on_boss_key(),
            0x61..=0x68 => self.collect.on_triforce(item - 0x61),
            0x69..=0x6b => self.collect.on_symbol(item - 0x69),
            0x6d..=0x72 => self.collect.on_tact(item - 0x6d),
            // `item_func_collectmap01..64` (`d_item.cpp:207-270`, item `0xFF - n` for chart n),
            // which writes the chart flags rather than the inventory
            // (`wwhd/wwhd_src/d/d_item_3.cpp:319-320`).
            0xBF..=0xFE => self.charts.collect(usize::from(0xFF - item)),
            _ => {}
        }
    }
}

pub fn control(
    do_intent: Res<super::intent::DoIntent>,
    mut award: Award,
    mut partner: ResMut<super::event::ItemPartner>,
    mut zones: ResMut<super::flags::ZoneActors>,
    mut chest_flags: ResMut<super::chest::Chests>,
    mut switches: ResMut<super::flags::Switches>,
    mut events: ResMut<SimEvents>,
    players: Query<&Player>,
    mut items: Query<(Entity, &mut Pickup, &Actor)>,
    mut chests: Query<(
        Entity,
        &Actor,
        &mut super::chest::Chest,
        Option<&super::chest::ChestOpen>,
    )>,
    mut commands: Commands,
) {
    partner.max_life = award.health.max;
    let Some(player) = players.iter().next() else {
        return;
    };
    if award.health.units == 0 {
        return;
    }
    for (entity, mut pickup, actor) in &mut items {
        pickup.timer = pickup.timer.saturating_add(1).min(NO_GET_TICKS);
        if pickup.timer < NO_GET_TICKS || !pickup.takes() {
            continue;
        }
        let dx = player.pos.x - actor.pos.x;
        let dz = player.pos.z - actor.pos.z;
        let radius = pickup.radius();
        if dx * dx + dz * dz > radius * radius {
            continue;
        }
        award.give(pickup.item);
        events.list.push(SimEvent::Collect);
        zones.mark_done(actor.room, actor.set_id);
        let _ = commands.entity(entity).despawn();
    }
    for (entity, actor, mut chest, marker) in &mut chests {
        let tapped = do_intent.0 && !chest.pressed;
        chest.pressed = do_intent.0;
        if chest.opened || !super::chest::present(&chest, &switches) {
            continue;
        }
        let forced = marker.is_some();
        if !forced {
            if !tapped {
                continue;
            }
            let dx = player.pos.x - actor.pos.x;
            let dz = player.pos.z - actor.pos.z;
            let reach = super::chest::GRAB_RANGE;
            if dx * dx + dz * dz > reach * reach {
                continue;
            }
        }
        if marker.is_some() {
            commands
                .entity(entity)
                .try_remove::<super::chest::ChestOpen>();
        }
        chest.opened = true;
        chest_flags.open(super::chest::stage_of(&chest), chest.index);
        if chest.open_switch != super::flags::NO_SWITCH {
            switches.set(chest.open_switch);
        }
        award.give(chest.item);
        events.list.push(SimEvent::Collect);
    }
}
