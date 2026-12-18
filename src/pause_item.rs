use std::cell::Cell;
use std::sync::OnceLock;

use bevy_ecs::prelude::*;
use repose_core::ImageHandle;

use crate::j2d;
use crate::sim;

/// The ported retail item menu (`d_menu_item.cpp`), driven from the pause menu's ITEM tab.
/// The port keeps its state in ECS resources so the same system the retail schedule uses can
/// step it here; its `select_item_writes` are the X/Y/Z assignments the sim consumes.
pub struct ItemMenuStage {
    pub opened: bool,
    pub draw: Option<crate::ui_menu_item::WindowDraw>,
    pub image: Cell<Option<ImageHandle>>,
    pub uploaded: Cell<u64>,
    pub revision: u64,
}

impl Default for ItemMenuStage {
    fn default() -> Self {
        Self {
            opened: false,
            draw: None,
            image: Cell::new(None),
            uploaded: Cell::new(0),
            revision: 1,
        }
    }
}

impl ItemMenuStage {
    pub fn install(world: &mut World) {
        use crate::ui_menu_item as ui;
        // The stage is re-entered every frame; recreating MenuWindow here would discard the
        // open page and its cursor before the state machine could advance.
        // `d_menu_window.cpp:710` constructs dMi_c once per session.
        if world.contains_resource::<ui::MenuWindow>() {
            return;
        }

        let Ok(root) = crate::assets::AssetRoot::from_env() else {
            return;
        };
        let Ok(archive) = root.read_archive("files/res/Msg/itemres.arc") else {
            return;
        };
        let Ok(bytes) = archive.read(ui::SCREEN_LABEL) else {
            return;
        };
        let Some(bytes) = crate::panes::blo_bytes(bytes, ui::SCREEN_LABEL) else {
            return;
        };
        let mut screens = j2d::Screens::default();
        if screens.load(ui::SCREEN_LABEL, &bytes).is_none() {
            return;
        }
        world.insert_resource(screens);
        let Ok(root) = crate::assets::AssetRoot::from_env() else {
            return;
        };
        if let Some(blo) = crate::panes::Assets::load_from(
            &root,
            "files/res/Msg/itemres.arc",
            None,
            ui::SCREEN_LABEL,
        ) {
            let fonts = blo.font_bank();
            if fonts.len() != 0 {
                world.insert_resource(fonts);
            }
        }
        world.insert_resource(crate::assets::load_msg_archives());
        world.insert_resource(ui::MenuWindow::new());
        world.insert_resource(ui::PadState::default());
        world.insert_resource(ui::ItemRecord::default());
        world.insert_resource(ui::MenuEnv::default());
        world.insert_resource(ui::MenuTuning::default());
        world.insert_resource(ui::ItemMoveBridge::default());
        world.insert_resource(ui::MenuOutput::default());
    }

    /// Open the ported window directly. `menu_window_step` only opens on a Start edge, but the
    /// shell turns Escape into B on every non-Title screen, so the pause key can never reach it.
    /// Create the item page and enter `STATE_ITEM_OPEN` here instead
    /// (`d_menu_window.cpp:1509-1539`; the retail `dMs_item_create` call is `item_create`).
    pub fn open(&mut self, world: &mut World) {
        use crate::ui_menu_item as ui;
        Self::install(world);
        self.opened = true;
        if !world.contains_resource::<ui::MenuWindow>() {
            return;
        }
        let screen = world
            .get_resource::<crate::j2d::Screens>()
            .and_then(|screens| {
                screens
                    .cache
                    .iter()
                    .find(|(label, _)| label == ui::SCREEN_LABEL)
                    .map(|(_, screen)| screen.clone())
            });
        let equipped = *world.resource::<crate::sim::inventory::Equipped>();
        let mut record = *world.resource::<ui::ItemRecord>();
        // `d_menu_item.cpp:510-576`: the X/Y/Z icon slots are the save's own select-item
        // assignment (`dComIfGs_getSelectItem`), which the port keeps in `ItemSelect`.
        if let Some(select) = world.get_resource::<crate::sim::inventory::ItemSelect>() {
            for (slot, item) in record.select_item.iter_mut().zip(select.slots.iter()) {
                *slot = *item;
            }
        }
        // `menu_window_step` recreates the window from this resource, so the save's
        // select assignment has to live there too, not just in the local copy.
        world.insert_resource(record);
        let env = world
            .get_resource::<ui::MenuEnv>()
            .cloned()
            .unwrap_or_default();
        let mut out = std::mem::take(&mut *world.resource_mut::<ui::MenuOutput>());
        {
            let mut window = world.resource_mut::<ui::MenuWindow>();
            window.item_create(screen.as_ref(), &equipped, &record, &env, &mut out);
            window.state = ui::STATE_ITEM_OPEN;
            window.flag_set(ui::WINDOW_DRAW_ON);
            window.menu_status = ui::MENU_STATUS_ITEM;
            window.open_timer = 0;
            // `d_menu_window.cpp:1528` calls `dMi_c->setTriggerInfo(2)` before the open
            // proc, which is what makes the window slide in from +100 instead of -100
            // (`ui_menu_item.rs` `open_common`).
            if let Some(item) = window.item.as_mut() {
                item.set_trigger_info(2);
            }
        }
        *world.resource_mut::<ui::MenuOutput>() = out;
    }

    /// One frame of the ported state machine. Returns the button→slot writes it produced.
    pub fn step(&mut self, world: &mut World, pad: crate::ui_menu_item::PadState) -> Vec<(u8, u8)> {
        use crate::ui_menu_item as ui;
        Self::install(world);
        if !world.contains_resource::<ui::MenuWindow>() {
            return Vec::new();
        }
        if !self.opened {
            self.open(world);
        }
        *world.resource_mut::<ui::PadState>() = pad;
        if world.run_system_cached(ui::menu_window_step).is_err() {
            return Vec::new();
        }
        std::mem::take(&mut world.resource_mut::<ui::MenuOutput>().select_item_writes)
    }

    pub fn draw_window(world: &mut World) -> Option<crate::ui_menu_item::WindowDraw> {
        if !world.contains_resource::<crate::ui_menu_item::MenuWindow>() {
            return None;
        }
        let mut window = world.resource_mut::<crate::ui_menu_item::MenuWindow>();
        Some(window.draw())
    }

    /// Rasterise the port's quad/text descriptors onto the shared 640x480 canvas.
    pub fn render(
        canvas: &mut crate::text::raster::Canvas,
        assets: &crate::panes::Assets,
        draw: &crate::ui_menu_item::WindowDraw,
    ) {
        use crate::ui_menu_item as ui;
        if !draw.visible {
            return;
        }
        let Some(item) = draw.item.as_ref() else {
            return;
        };
        if std::env::var_os("CS_CAMDBG").is_some() {
            use std::sync::atomic::{AtomicU32, Ordering};
            static SHOWN: AtomicU32 = AtomicU32::new(0);
            eprintln!("[itemdraw] pass {}", SHOWN.fetch_add(1, Ordering::Relaxed));
            {
                for (index, quad) in item.quads.iter().enumerate() {
                    let tag = quad.tag;
                    if !(tag.starts_with("it") || tag.starts_with("chk") || tag.starts_with("ip")) {
                        continue;
                    }
                    eprintln!(
                        "[itemdraw] {index} {tag:?} vis={} alpha={} tex={:?} rect={:?}",
                        quad.visible, quad.alpha, quad.texture, quad.bounds
                    );
                }
            }
        }
        let Some(item_assets) = item_assets() else {
            render_boxes(canvas, assets, item);
            return;
        };
        for quad in &item.quads {
            if !quad.visible {
                continue;
            }
            let [x, y, w, h] = quad.bounds;
            if w <= 0.0 || h <= 0.0 {
                continue;
            }
            let opacity = f32::from(quad.alpha) / 255.0;
            if quad.kind == j2d::Kind::Window {
                let window = crate::panes::WindowDraw {
                    frame_textures: quad.frame_textures.each_ref().map(|texture| {
                        texture
                            .as_deref()
                            .and_then(|name| item_assets.texture(name))
                    }),
                    corner_color: quad.corner_color,
                    window_box: quad.window_box,
                    window_field: quad.window_field,
                    contents_texture: quad
                        .contents_texture
                        .as_deref()
                        .and_then(|name| item_assets.texture(name)),
                };
                crate::panes::draw_window_parts(canvas, &window, quad.bounds, opacity);
                continue;
            }
            let tint = [
                (quad.white >> 24) as u8,
                (quad.white >> 16) as u8,
                (quad.white >> 8) as u8,
                quad.white as u8,
            ];
            match quad
                .texture
                .as_deref()
                .and_then(|name| item_assets.texture(name))
            {
                Some(image) => {
                    crate::panes::blit_texture(canvas, image, [x, y, w, h], tint, opacity)
                }
                None => canvas.fill_rect(
                    [x, y, x + w, y + h],
                    [
                        (quad.white >> 16) as u8,
                        (quad.white >> 8) as u8,
                        quad.white as u8,
                        quad.alpha,
                    ],
                ),
            }
            // `J2DPicture`'s appended textures (`append`/`blend_init`) layer over the base
            // picture: the cursor and the note shadows. The TEV constant ratios the retail
            // blends them with are not part of this 2D raster, so each layer draws with the
            // pane's own alpha.
            for name in &quad.appended {
                if let Some(image) = item_assets.texture(name) {
                    crate::panes::blit_texture(
                        canvas,
                        image,
                        [x, y, w, h],
                        [255, 255, 255, 255],
                        opacity,
                    );
                }
            }
        }
        for text in &item.texts {
            if text.text.is_empty() {
                continue;
            }
            let [x, y, _, h] = text.bounds;
            crate::panes::draw_label_fitted(
                canvas,
                item_assets,
                &text.text,
                x,
                y,
                text.bounds[2],
                text.font_size.1.max(12.0).min(h.max(12.0)),
                text.alpha as u32 * 0x0101_0101,
            );
        }
    }
}

/// The item window's own BLO, textures and fonts: `ItemMenuStage::install` reads
/// `menu_item_02.blo` from `itemres.arc` (`d_menu_item.cpp`'s screen set).
fn item_assets() -> Option<&'static crate::panes::Assets> {
    static CACHE: OnceLock<Option<crate::panes::Assets>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let root = crate::assets::AssetRoot::from_env().ok()?;
            let mut assets = crate::panes::Assets::load_from(
                &root,
                "files/res/Msg/itemres.arc",
                None,
                crate::ui_menu_item::SCREEN_LABEL,
            )?;
            // `d_s_logo.cpp:890` mounts `/res/Msg/itemicon.arc` and `d_menu_item.cpp:290`
            // reads every icon TIMG from it, so the BLO's own key.bti placeholders are
            // never what the menu draws.
            assets.load_texture_archive(&root, "files/res/Msg/itemicon.arc");
            Some(assets)
        })
        .as_ref()
}

/// Fallback when the item window's BLO is unavailable: flat quads and the shell font.
fn render_boxes(
    canvas: &mut crate::text::raster::Canvas,
    assets: &crate::panes::Assets,
    item: &crate::ui_menu_item::ItemDraw,
) {
    for quad in &item.quads {
        if !quad.visible {
            continue;
        }
        let [x, y, w, h] = quad.bounds;
        if w <= 0.0 || h <= 0.0 {
            continue;
        }
        canvas.fill_rect(
            [x, y, x + w, y + h],
            [
                (quad.white >> 16) as u8,
                (quad.white >> 8) as u8,
                quad.white as u8,
                quad.alpha,
            ],
        );
    }
    for text in &item.texts {
        if text.text.is_empty() {
            continue;
        }
        let [x, y, _, h] = text.bounds;
        crate::panes::draw_label(
            canvas,
            assets,
            &text.text,
            x,
            y,
            text.font_size.1.max(12.0).min(h.max(12.0)),
            text.alpha as u32 * 0x0101_0101,
        );
    }
}
