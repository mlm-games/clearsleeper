use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

use repose_core::ImageHandle;

use crate::text::font::FontBank;
use crate::text::msgdata::MsgLenState;
use crate::text::msglayout::MsgLayoutState;
use crate::ui_menu_dmap as ui;

/// The stage's `FLOR` entries as `(y, floorNo)` (`d_stage.h:296-305`). Floor
/// numbers are the retail's biased ones (`Floor_1F` is 128, `d_map.cpp:33`).
struct StageFloorList(Vec<(f32, u8, [i8; 14])>);

impl ui::StageFloors for StageFloorList {
    fn floor_no(&self, y: f32) -> u8 {
        // The entry whose interval holds y (`dMap_GetFloorInfoDtP`, `d_map.cpp:556-588`),
        // with `Floor_1F` as the default when the table is empty (`:655-661`).
        let mut no = FLOOR_1F;
        for (floor, entry, _) in self.0.iter() {
            if y >= *floor {
                no = *entry;
            }
        }
        no
    }

    fn floor_no_for_room(&self, room: i32, y: f32) -> u8 {
        // `dMap_GetFloorNoForDmap` (`d_map.cpp:610-650`): the floor whose
        // interval holds y, unless its room list omits the room - then the
        // room-listing floor nearest in y.
        let floor = self.floor_no(y);
        let Ok(room) = i8::try_from(room) else {
            return floor;
        };
        if room < 0 {
            return floor;
        }
        let lists = |rooms: &[i8; 14]| rooms.iter().any(|entry| *entry == room);
        if self
            .0
            .iter()
            .any(|(_, no, rooms)| *no == floor && lists(rooms))
        {
            return floor;
        }
        let mut best: Option<(f32, u8)> = None;
        for (fy, no, rooms) in &self.0 {
            if !lists(rooms) {
                continue;
            }
            let distance = (fy - y).abs();
            if best.is_none_or(|(closest, _)| distance < closest) {
                best = Some((distance, *no));
            }
        }
        best.map_or(floor, |(_, no)| no)
    }

    fn top_bottom_floor(&self, highest: &mut u8, lowest: &mut u8) -> bool {
        if self.0.is_empty() {
            *highest = FLOOR_1F;
            *lowest = FLOOR_1F;
            return false;
        }
        let mut high = 0u8;
        let mut low = u8::MAX;
        for (_, floor, _) in &self.0 {
            high = high.max(*floor);
            low = low.min(*floor);
        }
        *highest = high;
        *lowest = low;
        false
    }
}

pub const FLOOR_1F: u8 = 128;

/// Live facts the ported map needs, gathered from the sim by the caller.
#[derive(Clone, Debug, Default)]
pub struct DMapFacts {
    pub dungeon_item: u8,
    pub player_pos: [f32; 3],
    pub visited_room: [u8; ui::VISITED_ROOM_WORDS],
    pub stay_room: i32,
    /// The stage's `DMAP` map origin (`assets::load_stage_map_entry`).
    pub stage_map: Option<ui::StageMapEntry>,
    /// The stage's `FLOR` floor heights in stream order (`assets::load_stage_floors`).
    pub floors: Vec<(f32, u8, [i8; 14])>,
    /// The stage's `TGDR` treasure entries (`assets::load_stage_treasures`).
    pub treasures: Vec<ui::TreasureEntry>,
    /// The stage's `DOOR` entries (`assets::load_stage_doors`).
    pub doors: Vec<ui::DoorEntry>,
    /// Opened chest bits, `dComIfGs_isTbox`'s table.
    pub tbox_bits: u32,
    /// The stage's `STAG` type and save table (`d_stage.h` `stage_stag_info_class`).
    pub stage_type: u8,
    pub save_index: u8,
}

/// The ported dungeon map (`d_menu_dmap.cpp`), driven from the pause menu's MAP tab.
pub struct DMapStage {
    pub map: ui::DungeonMap,
    pub created: bool,
    pub draw: Option<ui::MapDraw>,
    pub image: Cell<Option<ImageHandle>>,
    pub uploaded: Cell<u64>,
    pub revision: u64,
}

impl Default for DMapStage {
    fn default() -> Self {
        Self {
            map: ui::DungeonMap::default(),
            created: false,
            draw: None,
            image: Cell::new(None),
            uploaded: Cell::new(0),
            revision: 1,
        }
    }
}

impl DMapStage {
    pub fn create(map: &mut ui::DungeonMap, facts: &DMapFacts) -> bool {
        let Ok(root) = crate::assets::AssetRoot::from_env() else {
            return false;
        };
        let Ok(archive) = root.read_archive("files/res/Msg/dmapres.arc") else {
            return false;
        };
        let (Ok(main_bytes), Ok(explain_bytes)) = (
            archive.read(ui::SCREEN_LABEL),
            archive.read(ui::EXPLAIN_LABEL),
        ) else {
            return false;
        };
        let (Some(main), Some(explain)) = (
            crate::panes::blo_screen(main_bytes, ui::SCREEN_LABEL),
            crate::panes::blo_screen(explain_bytes, ui::EXPLAIN_LABEL),
        ) else {
            return false;
        };
        let floors = StageFloorList(facts.floors.clone());
        let archives = crate::assets::load_msg_archives();
        let fonts = FontBank::default();
        let (len, layout) = (MsgLenState::default(), MsgLayoutState::default());
        let map_info = facts.stage_map.map(|entry| ui::StageMapInfo {
            entries: vec![entry],
        });
        if std::env::var_os("CS_CAMDBG").is_some() {
            use std::sync::atomic::{AtomicBool, Ordering};
            static SHOWN: AtomicBool = AtomicBool::new(false);
            if !SHOWN.swap(true, Ordering::Relaxed) {
                eprintln!(
                    "[dmapfacts] stage_map={:?} floors={:?} dungeon_item={}",
                    facts.stage_map, facts.floors, facts.dungeon_item
                );
            }
        }
        let env = ui::MapEnv {
            floors: &floors,
            player_pos: facts.player_pos,
            priest_flag: 0,
            priest_pos: [0.0; 3],
            cb1_player_pos: None,
            stage_type: facts.stage_type,
            save_index: facts.save_index,
            stage_map: map_info.as_ref(),
            stay_room: facts.stay_room,
            doors: &facts.doors,
            treasures: &facts.treasures,
            dungeon_item: facts.dungeon_item,
            visited_room: facts.visited_room,
            tbox_bits: facts.tbox_bits,
            collect_bits: [0; 8],
            opt_ruby: false,
        };
        let text = ui::MapText {
            archive: &archives,
            clear_count: 0,
            font: &fonts,
            main_font_slot: 0,
            ruby_font_slot: 0,
            note_font_size: 24,
            note_line_space: 28,
            len_state: len,
            layout_state: layout,
        };
        map.create(main, explain, &env, &text);
        true
    }

    pub fn step(
        map: &mut ui::DungeonMap,
        facts: &DMapFacts,
        pad: &mut ui::PadInput,
    ) -> Option<ui::MapDraw> {
        let floors = StageFloorList(facts.floors.to_vec());
        let archives = crate::assets::load_msg_archives();
        let fonts = FontBank::default();
        let (len, layout) = (MsgLenState::default(), MsgLayoutState::default());
        let map_info = facts.stage_map.map(|entry| ui::StageMapInfo {
            entries: vec![entry],
        });
        let env = ui::MapEnv {
            floors: &floors,
            player_pos: facts.player_pos,
            priest_flag: 0,
            priest_pos: [0.0; 3],
            cb1_player_pos: None,
            stage_type: facts.stage_type,
            save_index: facts.save_index,
            stage_map: map_info.as_ref(),
            stay_room: facts.stay_room,
            doors: &facts.doors,
            treasures: &facts.treasures,
            dungeon_item: facts.dungeon_item,
            visited_room: facts.visited_room,
            tbox_bits: facts.tbox_bits,
            collect_bits: [0; 8],
            opt_ruby: false,
        };
        let text = ui::MapText {
            archive: &archives,
            clear_count: 0,
            font: &fonts,
            main_font_slot: 0,
            ruby_font_slot: 0,
            note_font_size: 24,
            note_line_space: 28,
            len_state: len,
            layout_state: layout,
        };
        if map.opened {
            map.move_frame(&env, &text, pad);
        } else {
            map.opened = map.open(&env, &text);
        }
        Some(map.draw())
    }

    pub fn render(
        canvas: &mut crate::text::raster::Canvas,
        assets: &crate::panes::Assets,
        draw: &ui::MapDraw,
    ) {
        let Some(screens) = dmap_assets() else {
            render_boxes(canvas, draw);
            return;
        };
        draw_part(
            canvas,
            &screens.main,
            draw.main.iter().chain(draw.markers.iter()),
        );
        draw_part(canvas, &screens.explain, draw.explain.iter());
        let _ = assets;
    }
}

struct DmapAssets {
    main: crate::panes::Assets,
    explain: crate::panes::Assets,
}

fn dmap_assets() -> Option<&'static DmapAssets> {
    static CACHE: OnceLock<Option<DmapAssets>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let root = crate::assets::AssetRoot::from_env().ok()?;
            let mut main = crate::panes::Assets::load_from(
                &root,
                "files/res/Msg/dmapres.arc",
                None,
                ui::SCREEN_LABEL,
            )?;
            // `d_menu_dmap.cpp:260` reads the dungeon item icons from the mounted
            // `/res/Msg/itemicon.arc` (`d_s_logo.cpp:890`).
            main.load_texture_archive(&root, "files/res/Msg/itemicon.arc");
            Some(DmapAssets {
                main,
                explain: crate::panes::Assets::load_from(
                    &root,
                    "files/res/Msg/dmapres.arc",
                    None,
                    ui::EXPLAIN_LABEL,
                )?,
            })
        })
        .as_ref()
}

/// Draw one of the dungeon map's BLO screens with the state machine's live panes: alpha,
/// tint, rotation and texture replace what the BLO authored, the way the retail's
/// `fopMsgM_setPaneData`/`setAlpha` writes them.
fn draw_part<'a>(
    canvas: &mut crate::text::raster::Canvas,
    assets: &'a crate::panes::Assets,
    items: impl Iterator<Item = &'a ui::DrawItem>,
) {
    let mut tags: Vec<&str> = Vec::new();
    let mut entries: Vec<crate::ui_menu_save::Pane> = Vec::new();
    for item in items {
        if std::env::var_os("CS_CAMDBG").is_some()
            && (item.tag.starts_with("it")
                || item.tag.starts_with("ik")
                || item.tag.starts_with("ip"))
        {
            eprintln!(
                "[dmap] {} vis={} alpha={} tex={:?} rect=({}, {}, {}, {})",
                item.tag,
                item.visible,
                item.alpha,
                item.texture,
                item.x,
                item.y,
                item.width,
                item.height
            );
        }
        if !item.visible || item.width <= 0.0 || item.height <= 0.0 {
            continue;
        }
        let Some(node) = assets
            .screen
            .panes
            .iter()
            .find(|node| node.name == item.tag)
        else {
            // The map markers are runtime pictures tagged by their texture name
            // (`d_menu_dmap.cpp:696-750`), which no BLO pane carries; draw them loose.
            if let Some(texture) = item.texture.and_then(|name| assets.texture(name)) {
                crate::panes::blit_texture(
                    canvas,
                    texture,
                    [item.x, item.y, item.width, item.height],
                    item.color,
                    f32::from(item.alpha) / 255.0,
                );
            }
            continue;
        };
        let mut entry = crate::ui_menu_save::Pane::default();
        entry.visible = true;
        entry.now_alpha = item.alpha;
        entry.pos_top_left_orig = crate::j2d::F2 {
            x: node.bounds.x,
            y: node.bounds.y,
        };
        entry.pos_center_orig = crate::j2d::F2 {
            x: node.bounds.x + node.bounds.w / 2.0,
            y: node.bounds.y + node.bounds.h / 2.0,
        };
        entry.size_orig = crate::j2d::F2 {
            x: node.bounds.w,
            y: node.bounds.h,
        };
        // No animation yet: the live and original positions coincide, so the pane is drawn
        // where the BLO puts it (`draw_screen_impl` adds pos_center - pos_center_orig).
        entry.pos_top_left = entry.pos_top_left_orig;
        entry.pos_center = entry.pos_center_orig;
        entry.size = entry.size_orig;
        entry.rotation = item.rotation;
        entry.texture = item.texture;
        entry.black = crate::ui_menu_save::Color::new(
            item.color_black[0],
            item.color_black[1],
            item.color_black[2],
            item.color_black[3],
        );
        entry.white = crate::ui_menu_save::Color::new(
            item.color[0],
            item.color[1],
            item.color[2],
            item.color[3],
        );
        if !item.text.is_empty() {
            entry.text = item.text.clone();
        }
        if item.font_size.0 > 0.0 {
            entry.font_size_x = item.font_size.0;
        }
        if item.font_size.1 > 0.0 {
            entry.font_size_y = item.font_size.1;
        }
        if item.char_space > 0.0 {
            entry.char_space = item.char_space;
        }
        if item.line_space > 0.0 {
            entry.line_space = item.line_space;
        }
        tags.push(item.tag);
        entries.push(entry);
    }
    let live: HashMap<&str, &crate::ui_menu_save::Pane> =
        tags.iter().copied().zip(entries.iter()).collect();
    crate::panes::draw_screen_live(canvas, assets, &assets.screen, &live);
}

/// Fallback when the dungeon map's BLO cannot be loaded: the state machine's rectangles.
fn render_boxes(canvas: &mut crate::text::raster::Canvas, draw: &ui::MapDraw) {
    for item in draw
        .main
        .iter()
        .chain(draw.markers.iter())
        .chain(draw.explain.iter())
    {
        if !item.visible || item.width <= 0.0 || item.height <= 0.0 {
            continue;
        }
        canvas.fill_rect(
            [item.x, item.y, item.x + item.width, item.y + item.height],
            item.color,
        );
    }
}
