use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

use repose_core::ImageHandle;

use crate::sim::flags;
use crate::ui_menu_fmap as ui;
use crate::ui_menu_fmap2 as chart;

/// Chart points come from the chart bits the player owns (tww d_menu_fmap.cpp:894-989).
struct SimChart<'a> {
    charts: &'a flags::Charts,
}

impl ui::ChartTable for SimChart<'_> {
    fn num(&self) -> usize {
        49
    }

    fn at(&self, index: usize) -> ui::ChartPoint {
        ui::ChartPoint {
            grid_no: (index % 7) as i8,
            collect_map_no: index as i8,
            cmap_no: index as i8,
            map_type: i8::from(self.charts.has(index)),
            ..Default::default()
        }
    }
}

/// Island marks come from the save's arrival bits (tww d_menu_fmap.cpp:732-754),
/// laid out on the chart's 7x7 grid, with the arrived flag in field_0x6.
struct SimMarks<'a> {
    arrived: &'a flags::Arrivals,
}

impl ui::IslandMarkTable for SimMarks<'_> {
    fn count(&self) -> usize {
        self.arrived.bytes().len()
    }

    fn at(&self, index: usize) -> ui::IslandMark {
        ui::IslandMark {
            sector_x: (index % 7) as i8,
            sector_y: (index / 7) as i8,
            field_0x2: 0,
            field_0x4: 0,
            field_0x6: u8::from(self.arrived.is_arrived(index)),
        }
    }
}

struct NoTextures;
impl ui::TextureSource for NoTextures {
    fn has(&self, _name: &str) -> bool {
        false
    }
}

struct NoText;
impl ui::TextResolver for NoText {
    fn message(&self, _msg_no: u32) -> String {
        String::new()
    }
    fn select_message(&self, _msg_no: u32) -> (String, String, String, String) {
        Default::default()
    }
}

/// The ported sea chart (`d_menu_fmap.cpp`), driven from the pause menu's SEA tab.
pub struct SeaMapStage {
    pub screen: ui::SeaMapScreen,
    pub out: ui::MapOutput,
    pub created: bool,
    pub opened: bool,
    pub compare_chart: Option<chart::ChartDraw>,
    pub draw: Option<ui::MapDraw>,
    pub image: Cell<Option<ImageHandle>>,
    pub uploaded: Cell<u64>,
    pub revision: u64,
}

impl Default for SeaMapStage {
    fn default() -> Self {
        Self {
            screen: ui::SeaMapScreen::new(),
            out: ui::MapOutput::default(),
            created: false,
            opened: false,
            compare_chart: None,
            draw: None,
            image: Cell::new(None),
            uploaded: Cell::new(0),
            revision: 1,
        }
    }
}

impl SeaMapStage {
    pub fn step(&mut self, world: &mut bevy_ecs::prelude::World, pad: ui::PadInput) {
        let Ok(root) = crate::assets::AssetRoot::from_env() else {
            return;
        };
        let Ok(screen_bytes) = root
            .read_archive(ui::SCREEN_ARCHIVE)
            .and_then(|archive| archive.read(ui::SCREEN_LABEL).map(|b| b.to_vec()))
        else {
            return;
        };
        let Some(blo) = crate::panes::blo_screen(&screen_bytes, ui::SCREEN_LABEL) else {
            return;
        };
        let arrivals = world.resource::<flags::Arrivals>();
        let charts = world.resource::<flags::Charts>();
        // Chart points and island marks come from the save's chart/arrival bits
        // (tww d_menu_fmap.cpp:732-754, 894-989).
        let (chart, marks, textures, text) = (
            SimChart { charts },
            SimMarks { arrived: arrivals },
            NoTextures,
            NoText,
        );
        let events = world.resource::<flags::EventFlags>();
        let regs = world.resource::<flags::StoryBits>();
        let collect = world.resource::<flags::Collect>();
        let mem = world.resource::<flags::MemBits>();
        let save_view = ui::SaveView::new(arrivals, charts, events, regs, collect, mem);
        let mut out = std::mem::take(&mut self.out);
        let mut ctx = ui::MapContext {
            flags: save_view,
            text: &text,
            marks: &marks,
            textures: &textures,
            env: ui::MapEnv::default(),
            pad,
            out: &mut out,
        };
        if !self.created {
            // `d_menu_fmap.cpp:780-781`: the sea map's comparison screen is its own
            // `dMenu_Fmap2_c` instance (`mFmap2`).
            if self.screen.compare.is_none() {
                self.screen.set_compare(Box::new(ChartCompare::new()));
            }
            self.screen.create(&blo, &mut ctx);
            self.created = true;
        }
        // `dMenu_Fmap_c::_open` (`d_menu_fmap.cpp:1790-1812`) fades the base panes in and
        // only then does `_move` start.
        if !self.opened {
            self.opened = self.screen.open();
            self.compare_chart = self
                .screen
                .compare
                .as_mut()
                .and_then(|compare| compare.chart_draw());
            self.out = out;
            self.draw = Some(self.screen.draw());
            return;
        }
        if std::env::var_os("CS_CAMDBG").is_some() {
            use std::sync::atomic::{AtomicU32, Ordering};
            static SHOWN: AtomicU32 = AtomicU32::new(0);
            if SHOWN.fetch_add(1, Ordering::Relaxed) % 20 == 0 {
                eprintln!(
                    "[sea] main={} cmp_proc={} cmp={} pad_y={}",
                    self.screen.main_proc_idx,
                    self.screen.compare_proc_idx,
                    self.screen.compare.is_some(),
                    ctx.pad.trig_y
                );
            }
        }
        self.screen.move_step(&mut ctx);
        self.compare_chart = self
            .screen
            .compare
            .as_mut()
            .and_then(|compare| compare.chart_draw());
        self.out = out;
        self.draw = Some(self.screen.draw());
    }

    pub fn render(
        canvas: &mut crate::text::raster::Canvas,
        assets: &crate::panes::Assets,
        draw: &ui::MapDraw,
    ) {
        let map_assets = map_assets().unwrap_or(assets);
        if draw.visible {
            draw_panes(canvas, map_assets, &draw.panes);
        }
        if draw.compare_visible {
            draw_panes(canvas, map_assets, &draw.compare_panes);
        }
    }
}

/// The sea chart's own BLO and textures: `SeaMapScreen::create` reads `f_map.blo` from
/// `fmapres.arc`, and the 49 sector images live beside it in `Fmap.arc`.
fn map_assets() -> Option<&'static crate::panes::Assets> {
    static CACHE: OnceLock<Option<crate::panes::Assets>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let root = crate::assets::AssetRoot::from_env().ok()?;
            let mut assets =
                crate::panes::Assets::load_from(&root, ui::SCREEN_ARCHIVE, None, ui::SCREEN_LABEL)?;
            assets.load_texture_archive(&root, "files/res/Fmap/Fmap.arc");
            Some(assets)
        })
        .as_ref()
}

fn draw_panes(
    canvas: &mut crate::text::raster::Canvas,
    assets: &crate::panes::Assets,
    panes: &[ui::MapPane],
) {
    let mut tags: Vec<&str> = Vec::new();
    let mut entries: Vec<crate::ui_menu_save::Pane> = Vec::new();
    let mut overrides: HashMap<&str, &str> = HashMap::new();
    for pane in panes {
        if !pane.visible || pane.size.x <= 0.0 || pane.size.y <= 0.0 {
            continue;
        }
        let Some(node) = assets
            .screen
            .panes
            .iter()
            .find(|node| node.name == pane.tag)
        else {
            draw_loose(canvas, assets, pane);
            continue;
        };
        // The chart swaps sector images in by name at runtime; the BLO's own picture keeps
        // its uv window and tint, only the texture changes.
        if let Some(texture) = pane.texture.as_deref() {
            let authored = node.texture.as_deref();
            if authored.is_none_or(|authored| !authored.eq_ignore_ascii_case(texture)) {
                overrides.insert(pane.tag, texture);
            }
        }
        let mut entry = crate::ui_menu_save::Pane::default();
        entry.visible = true;
        entry.now_alpha = pane.alpha;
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
        entry.rotation = (pane.rotation * (65536.0 / 360.0)) as u16;
        entry.text = pane.text.clone();
        entry.black = crate::ui_menu_save::Color::new(
            (pane.black >> 24) as u8,
            (pane.black >> 16) as u8,
            (pane.black >> 8) as u8,
            pane.black as u8,
        );
        entry.white = crate::ui_menu_save::Color::new(
            (pane.white >> 24) as u8,
            (pane.white >> 16) as u8,
            (pane.white >> 8) as u8,
            pane.white as u8,
        );
        tags.push(pane.tag);
        entries.push(entry);
    }
    let live: HashMap<&str, &crate::ui_menu_save::Pane> =
        tags.iter().copied().zip(entries.iter()).collect();
    crate::panes::draw_screen_textured(canvas, assets, &assets.screen, &live, &overrides);
}

/// A pane the BLO has no node for: draw what the state machine carries, so runtime-only
/// panes (the comparison chart's) still appear.
fn draw_loose(
    canvas: &mut crate::text::raster::Canvas,
    assets: &crate::panes::Assets,
    pane: &ui::MapPane,
) {
    let [x, y] = [pane.pos_top_left.x, pane.pos_top_left.y];
    let (w, h) = (pane.size.x, pane.size.y);
    if w <= 0.0 || h <= 0.0 || pane.alpha == 0 {
        return;
    }
    let opacity = f32::from(pane.alpha) / 255.0;
    if let Some(image) = pane
        .texture
        .as_deref()
        .and_then(|name| assets.texture(name))
    {
        crate::panes::blit_texture(
            canvas,
            image,
            [x, y, w, h],
            [
                (pane.white >> 24) as u8,
                (pane.white >> 16) as u8,
                (pane.white >> 8) as u8,
                pane.white as u8,
            ],
            opacity,
        );
    }
    if !pane.text.is_empty() {
        let alpha = (pane.char_color & 0xFF) * u32::from(pane.alpha) / 255;
        crate::panes::draw_label(
            canvas,
            assets,
            &pane.text,
            x,
            y,
            pane.font_size_y.max(12.0),
            (pane.char_color & 0xFFFF_FF00) | alpha,
        );
    }
}

/// The sea map's comparison chart: `dMenu_Fmap2_c` as `dMenu_Fmap_c::mFmap2`
/// (`d_menu_fmap.cpp:780-781`). It owns its own chart state machine, separate from the
/// pause menu's CHART tab, and the sea map draws its panes through [`ui::CompareScreen`].
struct ChartCompare {
    layer: chart::ChartLayer,
    shared: chart::SharedCursor,
    charts: crate::sim::flags::Charts,
    open_tick: i16,
    opened: bool,
}

impl ChartCompare {
    fn layer_textures_has(&self, _name: &str) -> bool {
        true
    }

    fn new() -> Self {
        Self {
            layer: chart::ChartLayer::default(),
            shared: chart::SharedCursor::default(),
            charts: crate::sim::flags::Charts::default(),
            open_tick: 0,
            opened: false,
        }
    }

    fn pad() -> chart::ChartPad {
        chart::ChartPad {
            trig_a: false,
            trig_b: false,
            lock_l: false,
            lock_r: false,
            stick_value: 0.0,
            stick_angle: 0,
            opt_ruby: false,
        }
    }
}

struct NoChartText;

impl chart::MsgSource for NoChartText {
    fn message(&self, _msg_no: u32) -> String {
        String::new()
    }
}

impl ui::CompareScreen for ChartCompare {
    fn set_save(&mut self, _save: &ui::SaveState) {
        // The chart reads its saved charts from `Charts`; the sea map's save view is not the
        // same type, so the adapter keeps its own table (empty on a fresh file).
    }

    fn create(&mut self, _chart: &dyn ui::ChartTable) {
        let Ok(root) = crate::assets::AssetRoot::from_env() else {
            return;
        };
        self.layer.create(&root);
    }

    fn initialize(&mut self, _marks: &dyn ui::IslandMarkTable) {
        let origin = chart::WorldOrigin {
            player_x: 0.0,
            player_z: 0.0,
            player_angle: 0,
            ship_room_id: 0,
            ocean: None,
        };
        self.layer
            .initialize(&mut self.shared, "sea", &origin, &mut self.charts);
    }

    fn display_init(&mut self) {
        let pad = Self::pad();
        self.layer.display_init(
            &mut self.shared,
            &chart::WorldFacts::default(),
            &pad,
            &self.charts,
            &NoChartText,
        );
    }

    fn open(&mut self) -> bool {
        if self.opened {
            return true;
        }
        let frames = self.layer.tune.open_frame;
        let faded = self.layer.pane_trans_base(
            &self.shared,
            self.open_tick,
            frames,
            0.0,
            0.0,
            0,
            self.layer.pane_zoom,
            0,
        );
        self.open_tick += 1;
        if faded {
            self.opened = true;
        }
        if std::env::var_os("CS_CAMDBG").is_some() {
            use std::sync::atomic::{AtomicU32, Ordering};
            static SHOWN: AtomicU32 = AtomicU32::new(0);
            if SHOWN.fetch_add(1, Ordering::Relaxed) % 20 == 0 {
                let panes = self.layer.draw(&self.shared, &self.charts).panes.len();
                eprintln!(
                    "[cmp] open tick={} faded={} opened={} panes={panes}",
                    self.open_tick, faded, self.opened
                );
            }
        }
        self.opened
    }

    fn move_step(&mut self) {
        self.layer.enter_chart(&mut self.shared);
        let pad = Self::pad();
        self.layer.move_pad(
            &mut self.shared,
            &pad,
            &mut self.charts,
            &chart::WorldFacts::default(),
            &NoChartText,
            None,
        );
    }

    fn close(&mut self) -> bool {
        self.layer.close();
        self.opened = false;
        self.open_tick = 0;
        true
    }

    fn draw(&mut self) -> Vec<ui::MapPane> {
        let draw = self.layer.draw(&self.shared, &self.charts);
        let screen = self.layer.screen.as_ref();
        if std::env::var_os("CS_CAMDBG").is_some() {
            use std::sync::atomic::{AtomicU32, Ordering};
            static SHOWN: AtomicU32 = AtomicU32::new(0);
            if SHOWN.fetch_add(1, Ordering::Relaxed) % 40 == 0 {
                let mut shown = 0;
                let mut textured = 0;
                let mut sample = Vec::new();
                for pane in &draw.panes {
                    if !pane.visible || pane.alpha == 0 {
                        continue;
                    }
                    shown += 1;
                    let texture = pane.texture.clone().or_else(|| {
                        screen.and_then(|screen| {
                            screen
                                .panes
                                .iter()
                                .find(|node| node.name == pane.tag)
                                .and_then(|node| node.texture.clone())
                        })
                    });
                    if texture
                        .as_deref()
                        .is_some_and(|name| self.layer_textures_has(name))
                    {
                        textured += 1;
                    }
                    if sample.len() < 4 {
                        sample.push((pane.tag.clone(), pane.alpha, texture));
                    }
                }
                eprintln!("[cmpdraw] shown={shown} textured={textured} sample={sample:?}");
            }
        }
        draw.panes
            .iter()
            .filter(|pane| pane.visible && pane.w > 0.0 && pane.h > 0.0)
            .map(|pane| {
                let node = screen
                    .and_then(|screen| screen.panes.iter().find(|node| node.name == pane.tag));
                let mut out = ui::MapPane::default();
                out.visible = true;
                out.pos_top_left = ui::F2 {
                    x: pane.x,
                    y: pane.y,
                };
                out.size = ui::F2 {
                    x: pane.w,
                    y: pane.h,
                };
                out.alpha = pane.alpha;
                // A pane that never swapped its texture draws the BLO's own picture.
                out.texture = pane
                    .texture
                    .clone()
                    .or_else(|| node.and_then(|node| node.texture.clone()));
                out.text = pane.text.clone();
                out.font_size_y = 24.0;
                out.white = node.map_or(0xFFFF_FFFF, |node| node.color_white);
                out.black = node.map_or(0xFF00_0000, |node| node.color_black);
                out.char_color = 0xFFFF_FFFF;
                out
            })
            .collect()
    }

    fn delete(&mut self) {}

    fn lock_b_button(&self) -> bool {
        false
    }

    fn button_icon_mode(&self) -> i32 {
        0
    }

    fn chart_draw(&mut self) -> Option<chart::ChartDraw> {
        Some(self.layer.draw(&self.shared, &self.charts))
    }
}
