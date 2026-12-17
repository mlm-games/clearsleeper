use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

use bevy_ecs::prelude::*;
use repose_core::ImageHandle;

use crate::sim;
use crate::ui_menu_fmap2 as ui;

/// The chart's own BLO, textures and fonts: `ChartLayer::create` reads
/// `scrn/f_hikaku_1.blo` from `fmapres.arc` (`ui_menu_fmap2.rs:1723-1733`), and the pause
/// canvas draws that same screen.
fn chart_assets() -> Option<&'static crate::panes::Assets> {
    static CACHE: OnceLock<Option<crate::panes::Assets>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let root = crate::assets::AssetRoot::from_env().ok()?;
            let mut assets = crate::panes::Assets::load_from(
                &root,
                ui::CHART_TABLE_ARCHIVE,
                None,
                ui::MAIN_SCREEN_ENTRY,
            )?;
            assets.load_texture_archive(&root, ui::MAP_ARCHIVE);
            Some(assets)
        })
        .as_ref()
}

/// The ported sea-chart / comparison map (`d_menu_fmap2.cpp`), driven from the pause
/// menu's CHART tab through the same ECS state machine the retail menu uses.
pub struct ChartStage {
    pub draw: Option<ui::ChartDraw>,
    pub image: Cell<Option<ImageHandle>>,
    pub uploaded: Cell<u64>,
    pub revision: u64,
}

impl Default for ChartStage {
    fn default() -> Self {
        Self {
            draw: None,
            image: Cell::new(None),
            uploaded: Cell::new(0),
            revision: 1,
        }
    }
}

fn chart_menu_system(mut env: ui::ChartEnv) {
    ui::chart_menu(&mut env);
}

fn chart_draw_system(env: ui::ChartEnv) -> ui::ChartDraw {
    ui::chart_draw(&env)
}

impl ChartStage {
    pub fn install(world: &mut World) {
        if world.contains_resource::<ui::ChartLayer>() {
            return;
        }
        ui::init(world);
        let Ok(root) = crate::assets::AssetRoot::from_env() else {
            return;
        };
        let mut layer = world.resource_mut::<ui::ChartLayer>();
        ui::load_tables(&mut layer, &root);
        layer.create(&root);
    }

    pub fn step(world: &mut World, pad: ui::ChartPadInput) {
        Self::install(world);
        *world.resource_mut::<ui::ChartPadInput>() = pad;
        // `dMenu_Fmap2_c::initialize` reads the player's position and facing
        // (`d_menu_fmap2.cpp:406-427`); stage the live player entity into the chart's origin.
        let player = world
            .iter_entities()
            .find_map(|entity| entity.get::<sim::player::Player>().copied());
        let mut origin = ui::WorldOrigin {
            player_x: 0.0,
            player_z: 0.0,
            player_angle: 0,
            ship_room_id: 0,
            ocean: None,
        };
        if let Some(player) = player {
            origin.player_x = player.pos.x;
            origin.player_z = player.pos.z;
            origin.player_angle = sim::walk::to_s16(player.yaw);
        }
        world.init_resource::<ui::ChartOrigin>();
        world.resource_mut::<ui::ChartOrigin>().0 = origin;
        let _ = world.run_system_cached(chart_menu_system);
    }

    pub fn draw(world: &mut World) -> Option<ui::ChartDraw> {
        world.run_system_cached(chart_draw_system).ok()
    }

    /// The pause closed: `dMenu_Fmap2_c::_close` rewinds the open sequence
    /// (`d_menu_fmap2.cpp:1958-1970`), so the next visit fades in again.
    pub fn close(world: &mut World) {
        if let Some(mut layer) = world.get_resource_mut::<ui::ChartLayer>() {
            layer.close();
        }
    }

    pub fn render(
        canvas: &mut crate::text::raster::Canvas,
        assets: &crate::panes::Assets,
        draw: &ui::ChartDraw,
    ) {
        let Some(chart) = chart_assets() else {
            render_boxes(canvas, assets, draw);
            return;
        };
        // The state machine's live panes replace the BLO's alpha, text and visibility, the
        // way `fopMsgM_setPaneData`/`setAlpha` do on the retail's J2D screen; everything it
        // does not name is drawn as authored.
        let mut tags: Vec<&str> = Vec::new();
        let mut entries: Vec<crate::ui_menu_save::Pane> = Vec::new();
        for pane in &draw.panes {
            if !pane.visible || pane.w <= 0.0 || pane.h <= 0.0 {
                continue;
            }
            let Some(node) = chart.screen.panes.iter().find(|node| node.name == pane.tag) else {
                continue;
            };
            let black = crate::j2d::unpack_color(node.color_black);
            let white = crate::j2d::unpack_color(node.color_white);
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
            entry.rotation = (pane.rotate * (65536.0 / 360.0)) as u16;
            entry.text = pane.text.clone();
            entry.black = crate::ui_menu_save::Color::new(black[0], black[1], black[2], black[3]);
            entry.white = crate::ui_menu_save::Color::new(white[0], white[1], white[2], white[3]);
            tags.push(pane.tag.as_str());
            entries.push(entry);
        }
        let live: HashMap<&str, &crate::ui_menu_save::Pane> =
            tags.iter().copied().zip(entries.iter()).collect();
        crate::panes::draw_screen_live(canvas, chart, &chart.screen, &live);
    }
}

/// Fallback when the chart's BLO is unavailable: the state machine's pane rectangles.
fn render_boxes(
    canvas: &mut crate::text::raster::Canvas,
    assets: &crate::panes::Assets,
    draw: &ui::ChartDraw,
) {
    for pane in &draw.panes {
        if !pane.visible || pane.w <= 0.0 || pane.h <= 0.0 {
            continue;
        }
        canvas.fill_rect(
            [pane.x, pane.y, pane.x + pane.w, pane.y + pane.h],
            [40, 60, 90, pane.alpha],
        );
        if !pane.text.is_empty() {
            crate::panes::draw_label(
                canvas,
                assets,
                &pane.text,
                pane.x,
                pane.y,
                16.0,
                pane.alpha as u32 * 0x0101_0101,
            );
        }
    }
}
