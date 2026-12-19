use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

use repose_core::input::PhysicalKey;
use repose_core::{Color, Modifier, Sp, UnitExt, View};
use repose_material::material3::{Button, ButtonConfig, TextButton};
use repose_ui::{Center, Column, Image, ImageExt, Spacer, Text, TextStyle, ViewExt};

use crate::config::Settings;
use crate::save::{SLOTS, SaveGame};

const TITLE_HEX: &str = "#F4EAD5";
const DIM_HEX: &str = "#9FB2C8";
const CURSOR_HEX: &str = "#FFD86B";
const PANEL_HEX: &str = "#0B1522";
const PANEL_ALPHA: u8 = 170;

pub const TITLE_ITEMS: [&str; 3] = ["Play", "Settings", "Quit"];
pub const QUIT_ITEMS: [&str; 2] = ["Cancel", "Quit"];
pub const SETTINGS_ITEMS: [&str; 4] = ["Attention", "Ruby", "Vibration", "Sound"];

const SETTING_VALUES: [&[&str]; 4] = [
    &["Off", "On"],
    &["Off", "On"],
    &["Off", "On"],
    &["Mono", "Stereo", "Surround"],
];

const SETTING_LABEL_WIDTH: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    FileSelect,
    Playing,
    GameOver,
    Movie,
    ClearSave,
    PhotoAlbum,
    NameEntry,
    Pause,
    Settings,
    QuitConfirm,
}

/// State behind the in-game pause menu. `d_menu_window.cpp:1437-1580` opens it on Start and
/// moves between the item and collection pages with L/R; the port exposes the same pages as
/// tabs so the full menu is reachable with the keyboard as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PauseState {
    pub tab: usize,
    pub cursor: usize,
    pub assigning: bool,
    pub button: usize,
}

impl Default for PauseState {
    fn default() -> Self {
        Self {
            tab: 0,
            cursor: 0,
            assigning: false,
            button: 0,
        }
    }
}

pub const PAUSE_TABS: [&str; 6] = ["ITEM", "STATUS", "MAP", "CHART", "SEA", "COLLECT"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Confirm,
    Back,
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SlotInfo {
    Empty,
    File {
        name: String,
        units: u8,
        max: u8,
        tick: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Load(usize),
    New(usize),
    Quit,
}

#[derive(Debug)]
pub struct Menu {
    pub screen: Screen,
    pub slot: usize,
    pub slots: Vec<SlotInfo>,
    pub title_index: usize,
    pub quit_index: usize,
    pub settings_index: usize,
    pub settings: Settings,
    pub pause: PauseState,
    /// Name typed on the new-file screen before the game starts (tww d_s_name.cpp:1312-1370).
    pub name_entry: String,
    pub name_confirm: Rc<Cell<bool>>,
    pub name_slot: usize,
    /// The pad has moved the name cursor to the END cell (`d_s_name.cpp:1327-1342`).
    pub name_end: bool,
    pub fs: crate::ui_file_select::FileSelect,
    pub card: crate::ui_menu_save::MemCard,
    pub shot: std::cell::Cell<Option<repose_core::ImageHandle>>,
    pub uploaded: std::cell::Cell<u64>,
    pub revision: std::cell::Cell<u64>,
    pub name_shot: std::cell::Cell<Option<repose_core::ImageHandle>>,
    pub name_uploaded: std::cell::Cell<u64>,
    pub title_click: Rc<Cell<Option<usize>>>,
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl Menu {
    pub fn new() -> Self {
        Self {
            screen: Screen::Title,
            slot: 0,
            slots: vec![SlotInfo::Empty; SLOTS],
            title_index: 0,
            quit_index: 0,
            settings_index: 0,
            settings: Settings::defaults(),
            pause: PauseState::default(),
            name_entry: String::new(),
            name_confirm: Rc::new(Cell::new(false)),
            name_slot: 0,
            name_end: false,
            fs: crate::ui_file_select::FileSelect::default(),
            card: crate::ui_menu_save::MemCard::default(),
            shot: std::cell::Cell::new(None),
            uploaded: std::cell::Cell::new(u64::MAX),
            revision: std::cell::Cell::new(0),
            name_shot: std::cell::Cell::new(None),
            name_uploaded: std::cell::Cell::new(u64::MAX),
            title_click: Rc::new(Cell::new(None)),
        }
    }

    /// Binds the J2D screen, reads the card and pushes it into the panes so the
    /// file select compositor has something to draw.
    pub fn open_file_select(&mut self) {
        self.open_file_select_mode(crate::ui_file_select::MODE_NORMAL);
    }

    pub(crate) fn open_file_select_mode(&mut self, mode: u8) {
        self.fs.delete();
        self.fs.set_use_type(mode);
        let Some(assets) = crate::panes::load() else {
            return;
        };
        // The screen's messages are read out of the game's message archive
        // (`fopMsgM_messageGet`, `d_file_select.cpp:514-516`), so the texts are
        // resolved before the screen puts its title up.
        let archives = crate::assets::load_msg_archives();
        self.fs.set_message_archive(&archives, 0);
        self.fs.create(assets.screen.clone());
        // tww/src/d/d_s_name.cpp:964-972: the pane reads the card, including its per-slot checksums.
        self.card.restore();
        self.slots = self
            .card
            .slots
            .iter()
            .map(|slot| {
                slot.as_ref()
                    .filter(|s| !s.name.is_empty())
                    .map_or(SlotInfo::Empty, SlotInfo::from_save)
            })
            .collect();
        self.fs.set_save_data(&self.card);
        // Both trees reset focus to the first slot on entry (tww d_file_select.cpp:138,
        // HD d_file_select.cpp:528-535); the last-played slot is not the starting cursor.
        self.slot = 0;
        self.fs.select_num = 0;
    }

    /// Follows the menu cursor so the highlighted slot matches the drawn pane.
    pub fn sync_file_select_cursor(&mut self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        self.fs.select_num = self.slot as u8;
        // `recCursorMove`, `d_file_select.cpp:628-638`: the record cursor sits
        // on the selected slot's row.
        self.fs.rec_cursor_move();
    }

    /// `d_file_select.cpp` drives the opening through `open()`, one call per
    /// frame, until it reports the screen is up (`_open`,
    /// `d_file_select.cpp:267-291`).
    pub fn tick_file_select(&mut self) -> bool {
        if self.fs.open_done {
            return true;
        }
        let done = self.fs.open();
        self.revision.set(self.revision.get().wrapping_add(1));
        done
    }

    pub fn has_pending_click(&self) -> bool {
        self.title_click.get().is_some()
    }

    pub fn step(&mut self, cmds: &[Cmd]) -> Option<Action> {
        if self.screen == Screen::Title
            && let Some(index) = self.title_click.take()
        {
            self.title_index = index.min(TITLE_ITEMS.len().saturating_sub(1));
            return self.confirm_title();
        }
        for cmd in cmds {
            match (self.screen, cmd) {
                (Screen::Title, Cmd::Up) => self.title_index = self.title_index.saturating_sub(1),
                (Screen::Title, Cmd::Down) => {
                    let last = TITLE_ITEMS.len().saturating_sub(1);
                    self.title_index = (self.title_index + 1).min(last);
                }
                (Screen::Title, Cmd::Confirm) => return self.confirm_title(),
                (Screen::Settings, Cmd::Up) => {
                    self.settings_index = self.settings_index.saturating_sub(1);
                }
                (Screen::Settings, Cmd::Down) => {
                    let last = Settings::row_count().saturating_sub(1);
                    self.settings_index = (self.settings_index + 1).min(last);
                }
                (Screen::Settings, Cmd::Left) => self.shift_setting(-1),
                (Screen::Settings, Cmd::Right) => self.shift_setting(1),
                (Screen::Settings, Cmd::Back) => {
                    self.settings.save();
                    self.screen = Screen::Title;
                }
                (Screen::QuitConfirm, Cmd::Up) => {
                    self.quit_index = self.quit_index.saturating_sub(1);
                }
                (Screen::QuitConfirm, Cmd::Down) => {
                    let last = QUIT_ITEMS.len().saturating_sub(1);
                    self.quit_index = (self.quit_index + 1).min(last);
                }
                (Screen::QuitConfirm, Cmd::Confirm) => {
                    if self.quit_index == 1 {
                        return Some(Action::Quit);
                    }
                    self.screen = Screen::Title;
                }
                (Screen::QuitConfirm, Cmd::Back) => self.screen = Screen::Title,
                // The file select's cursor, the detail panel and the Start/Copy/Erase/Return
                // menu belong to the retail state machine (`d_file_select.cpp`), which the
                // shell drives with the pad, so the keys do not move the slot here.
                _ => {}
            }
        }
        None
    }

    /// The slot the retail state machine picked, with the card's data number and the init
    /// data a new game leaves in the slot (`menuSelect`, `d_file_select.cpp:904` and
    /// `dComIfGs_setInitDataToCard`, `d_menu_save.cpp:840`).
    pub fn file_select_pick(&mut self, slot: usize) -> Action {
        self.card.set_data_num(slot as u8);
        self.slot = slot;
        // tww/src/d/d_s_name.cpp:1165-1173: copy and erase change the same card the next pick reads.
        match self.card.slots.get(slot).and_then(Option::as_ref) {
            Some(save) if !save.name.is_empty() => Action::Load(slot),
            _ => {
                self.card
                    .set_memory_to_card(slot, crate::ui_menu_save::blank_save());
                self.card.set_checksum_game_data(slot);
                Action::New(slot)
            }
        }
    }

    fn confirm_title(&mut self) -> Option<Action> {
        match self.title_index {
            0 => self.screen = Screen::FileSelect,
            1 => {
                self.settings = Settings::load();
                self.settings_index = 0;
                self.screen = Screen::Settings;
            }
            2 => {
                self.quit_index = 0;
                self.screen = Screen::QuitConfirm;
            }
            _ => {}
        }
        None
    }

    fn shift_setting(&mut self, delta: i16) {
        let row = self.settings_index;
        let Some((value, range, _)) = self.settings.row(row) else {
            return;
        };
        let shifted = if delta < 0 {
            value.saturating_sub(1)
        } else {
            value.saturating_add(1).min(range)
        };
        if shifted == value {
            return;
        }
        self.settings.set_row(row, shifted);
        self.settings.save();
    }
}

impl SlotInfo {
    pub fn from_save(save: &SaveGame) -> Self {
        SlotInfo::File {
            name: save.name.clone(),
            units: save.health.units,
            max: save.health.max,
            tick: save.tick,
        }
    }
}

pub fn cmds_from(held: &HashSet<PhysicalKey>, prev: &HashSet<PhysicalKey>) -> Vec<Cmd> {
    let mut cmds = Vec::new();
    let pressed = |key: PhysicalKey| held.contains(&key) && !prev.contains(&key);
    if pressed(PhysicalKey::ArrowUp) || pressed(PhysicalKey::KeyW) {
        cmds.push(Cmd::Up);
    }
    if pressed(PhysicalKey::ArrowDown) || pressed(PhysicalKey::KeyS) {
        cmds.push(Cmd::Down);
    }
    if pressed(PhysicalKey::ArrowLeft) || pressed(PhysicalKey::KeyA) {
        cmds.push(Cmd::Left);
    }
    if pressed(PhysicalKey::ArrowRight) || pressed(PhysicalKey::KeyD) {
        cmds.push(Cmd::Right);
    }
    if pressed(PhysicalKey::Space) || pressed(PhysicalKey::Enter) {
        cmds.push(Cmd::Confirm);
    }
    if pressed(PhysicalKey::Escape) {
        cmds.push(Cmd::Back);
    }
    cmds
}

pub fn title_view(menu: &Menu) -> View {
    let mut items = Vec::with_capacity(TITLE_ITEMS.len());
    for (index, label) in TITLE_ITEMS.iter().enumerate() {
        let target = menu.title_click.clone();
        items.push(title_button(
            menu.title_index == index,
            move || target.set(Some(index)),
            label,
        ));
    }
    let mut children = vec![
        Text("ClearSleeper")
            .size(Sp(56.0))
            .color(Color::from_hex(TITLE_HEX)),
    ];
    children.push(Column(Modifier::new().gap(12.0.dp())).child(items));
    children.push(hint("Up/Down: move    Space: choose"));
    children.push(
        Text("A disc image is required: pass --disc <image> or put disc.iso beside the app")
            .size(Sp(14.0))
            .color(Color::from_hex(DIM_HEX)),
    );
    children.push(
        Text(format!("Version {}", env!("CARGO_PKG_VERSION")))
            .size(Sp(14.0))
            .color(Color::from_hex(DIM_HEX)),
    );
    overlay(children)
}

fn title_button(selected: bool, on_click: impl Fn() + 'static, label: &str) -> View {
    let config = ButtonConfig {
        modifier: Modifier::new().width(300.0.dp()),
        ..Default::default()
    };
    let content = || Text(label.to_owned()).size(Sp(20.0));
    if selected {
        Button(Modifier::new(), on_click, config, content)
    } else {
        TextButton(Modifier::new(), on_click, config, content)
    }
}

pub fn settings_view(menu: &Menu) -> View {
    let mut children = vec![
        Text("Settings")
            .size(Sp(40.0))
            .color(Color::from_hex(TITLE_HEX)),
    ];
    for row in 0..Settings::row_count() {
        children.push(settings_row(menu, row));
    }
    children.push(hint("Up/Down: move    Left/Right: change    Esc: back"));
    panel(children)
}

pub fn quit_confirm_view(menu: &Menu) -> View {
    let mut children = vec![
        Text("Quit?")
            .size(Sp(40.0))
            .color(Color::from_hex(TITLE_HEX)),
    ];
    for (index, label) in QUIT_ITEMS.iter().enumerate() {
        children.push(menu_item(index == menu.quit_index, *label));
    }
    children.push(hint("Up/Down: move    Space: choose    Esc: cancel"));
    panel(children)
}

pub fn file_select_view(menu: &Menu, ctx: &repose_core::RenderContext) -> View {
    let Some(assets) = crate::panes::load() else {
        return Spacer();
    };
    let handle = match menu.shot.get() {
        Some(handle) => handle,
        None => {
            let handle = ctx.alloc_image_handle();
            menu.shot.set(Some(handle));
            handle
        }
    };
    if menu.uploaded.get() != menu.revision.get() {
        let mut canvas = crate::text::raster::Canvas::new(640, 480);
        crate::panes::draw_file_select(&mut canvas, &menu.fs.panes, assets);
        ctx.set_image_rgba8(handle, 640, 480, canvas.pixels, true);
        menu.uploaded.set(menu.revision.get());
    }
    Image(Modifier::new().fill_max_size(), handle).image_fit(repose_core::ImageFit::Contain)
}

fn panel(children: Vec<View>) -> View {
    Center(Modifier::new().fill_max_size().hit_passthrough()).child(
        Column(
            Modifier::new()
                .gap(14.dp())
                .padding(28.dp())
                .background(Color::from_hex(PANEL_HEX).with_alpha(PANEL_ALPHA))
                .hit_passthrough(),
        )
        .child(children),
    )
}

fn hint(text: &str) -> View {
    Text(text).size(Sp(15.0)).color(Color::from_hex(DIM_HEX))
}

fn overlay(children: Vec<View>) -> View {
    Center(Modifier::new().fill_max_size().hit_passthrough()).child(
        Column(
            Modifier::new()
                .gap(14.dp())
                .padding(28.dp())
                .hit_passthrough(),
        )
        .child(children),
    )
}

fn menu_item(cursor: bool, label: &str) -> View {
    let marker = if cursor { "> " } else { "  " };
    let color = if cursor {
        Color::from_hex(CURSOR_HEX)
    } else {
        Color::from_hex(TITLE_HEX)
    };
    Text(format!("{marker}{label}")).size(Sp(24.0)).color(color)
}

fn settings_row(menu: &Menu, row: usize) -> View {
    let name = SETTINGS_ITEMS.get(row).copied().unwrap_or_default();
    let (value, _, _) = menu.settings.row(row).unwrap_or((0, 0, 0));
    let active = menu.settings_index == row;
    let marker = if active { "> " } else { "  " };
    let blank = " ".repeat(SETTING_LABEL_WIDTH.saturating_sub(name.len()));
    let shown = setting_value_text(row, value);
    let cell = if active {
        format!("< {shown} >")
    } else {
        shown
    };
    let color = if active {
        Color::from_hex(CURSOR_HEX)
    } else {
        Color::from_hex(TITLE_HEX)
    };
    Text(format!("{marker}{name}{blank}{cell}"))
        .size(Sp(24.0))
        .color(color)
}

fn setting_value_text(row: usize, value: u8) -> String {
    SETTING_VALUES
        .get(row)
        .and_then(|names| names.get(usize::from(value)))
        .map_or_else(|| value.to_string(), |name| (*name).to_string())
}

/// The new-file name entry screen (`tww/src/d/d_s_name.cpp:1312-1370`; HD
/// `wwhd_src/d/d_file_select.cpp:669-678`), drawn from the retail
/// `name_input.blo` when the name archive is available. Letters come from
/// physical key edges or the pad, staged by `stage_menu`.
pub fn name_entry_view(menu: &Menu, ctx: &repose_core::RenderContext) -> View {
    let Some(assets) = crate::panes::name_assets() else {
        return name_entry_fallback(menu);
    };
    let handle = match menu.name_shot.get() {
        Some(handle) => handle,
        None => {
            let handle = ctx.alloc_image_handle();
            menu.name_shot.set(Some(handle));
            handle
        }
    };
    // The preview is the character cells, not their count (`d_name.cpp:150-170`
    // reads `chrInfo`): a same-length edit must still repaint, so the key is a hash
    // of the string.
    let mut hash = 1469598103934665603u64;
    for byte in menu.name_entry.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(1099511628211);
    }
    let revision = hash << 1 | if menu.name_end { 1 } else { 0 };
    if menu.name_uploaded.get() != revision {
        let mut canvas = crate::text::raster::Canvas::new(640, 480);
        crate::panes::draw_name_entry(&mut canvas, assets, &menu.name_entry, menu.name_end);
        ctx.set_image_rgba8(handle, 640, 480, canvas.pixels, true);
        menu.name_uploaded.set(revision);
    }
    Image(Modifier::new().fill_max_size(), handle).image_fit(repose_core::ImageFit::Contain)
}

fn name_entry_fallback(menu: &Menu) -> View {
    let name = if menu.name_entry.is_empty() {
        "_".to_string()
    } else {
        format!("{}_", menu.name_entry)
    };
    panel(vec![
        Text("Enter your name".to_string())
            .size(Sp(28.0))
            .color(Color::from_hex(CURSOR_HEX)),
        Text(name).size(Sp(36.0)).color(Color::from_hex(TITLE_HEX)),
        hint(
            "A-Z: type   Backspace: delete   Enter: confirm   Escape: cancel   Pad: A type, START end",
        ),
    ])
}
