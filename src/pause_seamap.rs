use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

use repose_core::ImageHandle;

use crate::sim::flags;
use crate::ui_menu_fmap as ui;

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
            self.screen.create(&blo, &mut ctx);
            self.created = true;
        }
        self.screen.move_step(&mut ctx);
        self.out = out;
        self.draw = Some(self.screen.draw());
    }

    pub fn render(
        canvas: &mut crate::text::raster::Canvas,
        assets: &crate::panes::Assets,
        draw: &ui::MapDraw,
    ) {
        if std::env::var_os("CS_SEADBG").is_some() {
            use std::sync::atomic::{AtomicBool, Ordering};
            static PRINTED: AtomicBool = AtomicBool::new(false);
            if !PRINTED.swap(true, Ordering::Relaxed) {
                let loaded = map_assets();
                let nodes = loaded.map_or(0, |a| a.screen.panes.len());
                let (mut sized, mut matched, mut alphas) = (0, 0, 0);
                for pane in &draw.panes {
                    if !pane.visible || pane.size.x <= 0.0 || pane.size.y <= 0.0 {
                        continue;
                    }
                    sized += 1;
                    if pane.alpha > 0 {
                        alphas += 1;
                    }
                    if loaded.is_some_and(|a| a.screen.panes.iter().any(|n| n.name == pane.tag)) {
                        matched += 1;
                    }
                }
                eprintln!(
                    "[sea] assets={} nodes={} visible={} compare={} panes={} sized={} matched={} alpha={}",
                    loaded.is_some(),
                    nodes,
                    draw.visible,
                    draw.compare_visible,
                    draw.panes.len(),
                    sized,
                    matched,
                    alphas
                );
                for pane in draw.panes.iter().filter(|p| p.visible).take(8) {
                    eprintln!(
                        "[sea] {:?} a={} rect=({},{},{},{}) tex={:?} text={:?}",
                        pane.tag,
                        pane.alpha,
                        pane.pos_top_left.x,
                        pane.pos_top_left.y,
                        pane.size.x,
                        pane.size.y,
                        pane.texture,
                        pane.text
                    );
                }
                if let Some(root) = loaded.and_then(|a| a.screen.panes.first()) {
                    eprintln!(
                        "[sea] root {:?} visible={} kind={:?}",
                        root.name, root.visible, root.kind
                    );
                }
            }
        }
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
