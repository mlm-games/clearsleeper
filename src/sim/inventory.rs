use bevy_ecs::prelude::*;

pub const SLOT_COUNT: usize = 21;
pub const BOW_SLOT: usize = 12;
pub const BOMB_SLOT: usize = 13;
pub const WAKER_SLOT: usize = 2;
pub const HAMMER_SLOT: usize = 20;
pub const NO_ITEM: u8 = 0xFF;

pub const ITEM_BOW: u8 = 0x27;
/// `dItemNo_DEKU_LEAF_e`, `d_item_data.h:59`.
pub const ITEM_DEKU_LEAF: u8 = 0x34;
/// `dInvSlot_DEKU_LEAF_e`, `d_com_inf_game.h:1076`.
pub const SLOT_DEKU_LEAF: usize = 6;
/// `dInvSlot_CAMERA_e`, shared by both picture boxes (`d_com_inf_game.h:1076`).
pub const SLOT_PICTO_BOX: usize = 8;
pub const ITEM_WIND_WAKER: u8 = 0x22;
/// `dItemNo_PICTO_BOX_e` / `dItemNo_DELUXE_PICTO_BOX_e` (`d_item_data.h:42,45`).
pub const ITEM_PICTO_BOX: u8 = 0x23;
pub const ITEM_DELUXE_PICTO_BOX: u8 = 0x26;
pub const ITEM_SKULL_HAMMER: u8 = 0x33;
pub const FIRST_BOMB: u8 = 0x0B;

const SLOT_ITEMS: &[(u8, usize)] = &[
    (0x20, 0),
    (0x78, 1),
    (0x22, 2),
    (0x34, SLOT_DEKU_LEAF),
    (0x25, 3),
    (0x24, 4),
    (0x2D, 5),
    (0x34, 6),
    (0x21, 7),
    (0x23, SLOT_PICTO_BOX),
    (0x26, SLOT_PICTO_BOX),
    (0x29, 9),
    (0x2A, 10),
    (0x2C, 11),
    (0x27, 12),
    (0x35, BOW_SLOT),
    (0x36, BOW_SLOT),
    (0x31, BOMB_SLOT),
    (0x30, 18),
    (0x2F, 19),
    (0x33, 20),
];

pub fn slot_of(item: u8) -> Option<usize> {
    if (FIRST_BOMB..=0x0E).contains(&item) {
        return Some(BOMB_SLOT);
    }
    SLOT_ITEMS
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, slot)| *slot)
}

/// The X/Y/Z button→inventory-slot map (`mSelectItem` in
/// `d_com_inf_game.h:506-507`; `dComIfGs_getSelectItem` at `:1877-1879`, and
/// `dComIfGp_setSelectItem` at `:2926-2939` for the play-side selection). The
/// retail stores slot indices, not item ids, so a stack can change beneath a
/// button without the assignment going stale.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ItemSelect {
    pub slots: [u8; 3],
}

impl Default for ItemSelect {
    fn default() -> Self {
        Self {
            slots: [NO_ITEM; 3],
        }
    }
}

/// The current stage's small keys - `dSv_memBit_c::mKeyNum` (`tww/include/d/d_save.h:675`).
#[derive(
    Resource, Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct SmallKeys {
    pub count: u8,
}

impl ItemSelect {
    pub fn assign(&mut self, button: usize, slot: u8) {
        if let Some(entry) = self.slots.get_mut(button) {
            *entry = slot;
        }
    }

    pub fn item(&self, button: usize, equipped: &Equipped) -> u8 {
        self.slots
            .get(button)
            .map_or(NO_ITEM, |slot| equipped.item(usize::from(*slot)))
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Equipped {
    slots: [u8; SLOT_COUNT],
}

impl Default for Equipped {
    fn default() -> Self {
        Self {
            slots: [NO_ITEM; SLOT_COUNT],
        }
    }
}

impl Equipped {
    pub fn item(&self, slot: usize) -> u8 {
        self.slots.get(slot).copied().unwrap_or(NO_ITEM)
    }

    pub fn set(&mut self, slot: usize, item: u8) {
        if let Some(entry) = self.slots.get_mut(slot) {
            *entry = item;
        }
    }

    pub fn has(&self, slot: usize) -> bool {
        self.item(slot) != NO_ITEM
    }

    pub fn grant(&mut self, slot: usize, item: u8) {
        if self.has(slot) {
            return;
        }
        self.set(slot, item);
    }

    pub fn collect(&mut self, item: u8) {
        if let Some(slot) = slot_of(item) {
            self.grant(slot, item);
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Got {
    flags: [u8; SLOT_COUNT],
}

impl Default for Got {
    fn default() -> Self {
        Self {
            flags: [0; SLOT_COUNT],
        }
    }
}

impl Got {
    pub fn has(&self, field: usize, bit: u8) -> bool {
        bit < 8
            && self
                .flags
                .get(field)
                .is_some_and(|flags| flags & (1 << bit) != 0)
    }

    pub fn gain(&mut self, field: usize, bit: u8) {
        if bit < 8
            && let Some(flags) = self.flags.get_mut(field)
        {
            *flags |= 1 << bit;
        }
    }

    pub fn clear(&mut self, field: usize, bit: u8) {
        if bit < 8
            && let Some(flags) = self.flags.get_mut(field)
        {
            *flags &= !(1 << bit);
        }
    }

    pub fn words(&self) -> [u8; SLOT_COUNT] {
        self.flags
    }

    pub fn from_words(flags: [u8; SLOT_COUNT]) -> Self {
        Self { flags }
    }
}

pub const ITEM_BOOMERANG: u8 = 0x2D;
pub const ITEM_TELESCOPE: u8 = 0x20;
pub const ITEM_PIRATES_CHARM: u8 = 0x42;
pub const ITEM_HEROS_CHARM: u8 = 0x43;
pub const ITEM_TRIFORCE_1: u8 = 0x61;
pub const ITEM_PEARL_NAYRU: u8 = 0x69;
pub const ITEM_PEARL_DIN: u8 = 0x6A;
pub const ITEM_PEARL_FARORE: u8 = 0x6B;
pub const ITEM_WINDS_REQUIEM: u8 = 0x6D;
pub const ITEM_BALLAD_OF_GALES: u8 = 0x6E;
pub const ITEM_COMMAND_MELODY: u8 = 0x6F;
pub const ITEM_EARTH_GODS_LYRIC: u8 = 0x70;
pub const ITEM_WIND_GODS_ARIA: u8 = 0x71;
pub const ITEM_SONG_OF_PASSING: u8 = 0x72;

/// `dComIfGs_onCollect(0x0, 0)`, the write both `item_func_sword` (`d_item.cpp:853-857`) and
/// `dComIfGs_setSelectEquip` for a sword (`d_com_inf_game.cpp:1789-1793`) perform. The sword
/// takes no save-inventory slot in retail, so this collect bit is its whole state:
/// `ui_menu_collect.rs:4479` renders it and `d_a_npc_ba1.cpp:729-732` reads the same byte to
/// choose Grandma's line.
pub const SWORD_COLLECT_BYTE: u8 = 0;
pub const SWORD_COLLECT_LEVEL: u8 = 0;

/// The shield items and the collect byte their acquisition writes (`d_item_data.h:66-67`,
/// `d_item.cpp:900-912`; `wwhd/wwhd_src/d/d_item_2.cpp:60-68`).
pub const ITEM_SHIELD: u8 = 0x3B;
pub const ITEM_MIRROR_SHIELD: u8 = 0x3C;
pub const SHIELD_COLLECT_BYTE: u8 = 1;

/// `dComIfGs_getSelectEquip(1)`, derived from the same collect bits `setSelectEquip` writes
/// through (`d_com_inf_game.cpp:1905-1940`; HD `:967-990`). The mirror shield wins when both
/// bits are set, matching the collect byte's bit order.
pub fn shield(collect: &super::flags::Collect) -> u8 {
    if collect.test(SHIELD_COLLECT_BYTE, 1) {
        ITEM_MIRROR_SHIELD
    } else if collect.test(SHIELD_COLLECT_BYTE, 0) {
        ITEM_SHIELD
    } else {
        NO_ITEM
    }
}

/// The sword `dComIfGs_getSelectEquip(0)` answers with, read off the same collect bits the sword
/// item functions write: `item_func_sword` pairs bit 0 with `dItemNo_SWORD_e`, then the three
/// master-sword functions pair bits 1 to 3 with `dItemNo_MASTER_SWORD_1_e` to
/// `dItemNo_MASTER_SWORD_3_e` (`d_item.cpp:847-886`). A player who owns no sword has no bit, and
/// `NO_ITEM` is the `0xFF` `dComIfGs_setSelectEquip` starts at (`d_com_inf_game.cpp:116`).
pub fn sword(collect: &super::flags::Collect) -> u8 {
    for level in (0..4u8).rev() {
        if !collect.test(SWORD_COLLECT_BYTE, level) {
            continue;
        }
        return match level {
            0 => super::damage::ITEM_SWORD,
            1 => super::damage::MASTER_SWORD_1,
            2 => super::damage::MASTER_SWORD_2,
            _ => super::damage::MASTER_SWORD_3,
        };
    }
    NO_ITEM
}

pub fn check_get_item(equipped: &Equipped, collect: &super::flags::Collect, item: u8) -> bool {
    let tact = |no: u8| item == ITEM_WINDS_REQUIEM + no;
    if tact(0) {
        return collect.is_tact(0);
    }
    if tact(1) {
        return collect.is_tact(1);
    }
    if tact(2) {
        return collect.is_tact(2);
    }
    if tact(3) {
        return collect.is_tact(3);
    }
    if tact(4) {
        return collect.is_tact(4);
    }
    if tact(5) {
        return collect.is_tact(5);
    }
    let triforce = |no: u8| item == ITEM_TRIFORCE_1 + no;
    if triforce(0) {
        return collect.is_triforce(0);
    }
    if triforce(1) {
        return collect.is_triforce(1);
    }
    if triforce(2) {
        return collect.is_triforce(2);
    }
    if triforce(3) {
        return collect.is_triforce(3);
    }
    if triforce(4) {
        return collect.is_triforce(4);
    }
    if triforce(5) {
        return collect.is_triforce(5);
    }
    if triforce(6) {
        return collect.is_triforce(6);
    }
    if triforce(7) {
        return collect.is_triforce(7);
    }
    let pearl = |no: u8| item == ITEM_PEARL_NAYRU + no;
    if pearl(0) {
        return collect.is_symbol(super::flags::SYMBOL_NAYRU);
    }
    if pearl(1) {
        return collect.is_symbol(super::flags::SYMBOL_DIN);
    }
    if pearl(2) {
        return collect.is_symbol(super::flags::SYMBOL_FARORE);
    }
    if item == ITEM_PIRATES_CHARM {
        return collect.test(3, 0);
    }
    if item == ITEM_HEROS_CHARM {
        return collect.test(4, 0);
    }
    (0..60).any(|slot| equipped.item(slot) == item)
}
