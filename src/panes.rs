use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::archive::Archive;
use crate::assets::AssetRoot;
use crate::bti::{self, Image};
use crate::j2d::{Kind, Screen, ScreenPane};
use crate::text::font::{FontBank, ResFont};
use crate::text::msgbox::TextBox;
use crate::text::raster::Canvas;
use crate::ui_file_select::{FileSelectPanes, SCREEN_ARCHIVE, SCREEN_LABEL};
use crate::ui_menu_save::{Pane, SavePanes};

const NESTED_ARCHIVE: &str = "dat/file_select.arc";
const FONT_ARCHIVE: &str = "files/res/Msg/fontres.arc";
const MENU_ARCHIVE: &str = "files/res/Msg/menures.arc";
const MSG_ARCHIVE: &str = "files/res/Msg/msgres.arc";

/// `yazirushi_012.bti` is stored Yaz0-compressed inside `optres.arc`, just like
/// `option.blo` is; the resource loader decompresses before handing the TIMG to
/// `JUTTexture` (`JKRFileLoader::getGlbResource`).
fn decode_bti(bytes: &[u8], label: &str) -> Option<Image> {
    let decoded = if bytes.starts_with(&crate::archive::YAZ0_MAGIC) {
        crate::archive::yaz0_decode(bytes, label).ok()?
    } else {
        bytes.to_vec()
    };
    bti::decode(&decoded)
}

pub struct Assets {
    pub screen: Screen,
    pub parts: Option<crate::ui_file_select_parts::Parts>,
    pub textures: HashMap<String, Image>,
    names: Vec<String>,
    font_data: Vec<Vec<u8>>,
}

impl Assets {
    fn font_slot(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|entry| entry == name)
    }

    /// The font bank named by this screen's BLO, for menu state machines that render text
    /// through their own `FontBank` resource rather than this module's canvas helpers.
    pub fn font_bank(&self) -> FontBank {
        FontBank::with_fonts(
            self.font_data
                .iter()
                .map(|bytes| ResFont::from_bytes(bytes))
                .collect(),
        )
    }
}

pub fn load() -> Option<&'static Assets> {
    static CACHE: OnceLock<Option<Assets>> = OnceLock::new();
    CACHE.get_or_init(build).as_ref()
}

const NAME_ARCHIVE: &str = "files/res/Msg/nameres.arc";

/// The new-file name-entry screen: `name_input.blo` and its textures, from the
/// archive `d_s_logo.cpp:905` mounts as the name resource.
pub struct NameAssets {
    pub assets: Assets,
}

impl NameAssets {
    pub fn load(root: &AssetRoot) -> Option<Self> {
        Some(Self {
            assets: Assets::load_from(root, NAME_ARCHIVE, None, "name_input.blo")?,
        })
    }
}

/// The bytes of a BLO resource: an archive entry may hold the `SCRN` blocks directly or a
/// Yaz0 stream around them (`menu_item_02.blo` and `f_map.blo` are packed, `opening.blo` is not).
pub fn blo_bytes(raw: &[u8], label: &str) -> Option<Vec<u8>> {
    if raw.starts_with(&crate::archive::YAZ0_MAGIC) {
        crate::archive::yaz0_decode(raw, label).ok()
    } else {
        Some(raw.to_vec())
    }
}

pub fn blo_screen(raw: &[u8], label: &str) -> Option<crate::j2d::Screen> {
    crate::j2d::parse(&blo_bytes(raw, label)?)
}

pub fn name_assets() -> Option<&'static NameAssets> {
    static CACHE: OnceLock<Option<NameAssets>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            AssetRoot::from_env()
                .ok()
                .and_then(|root| NameAssets::load(&root))
        })
        .as_ref()
}

/// Draws the retail name-entry screen with the typed name in its `name` pane
/// (`d_name.cpp:1477`) and the END cell lifted when the pad has moved there.
pub fn draw_name_entry(canvas: &mut Canvas, assets: &NameAssets, name: &str, end: bool) {
    crate::cloth::draw_backdrop(canvas, true, 0.0);
    // `d_name.cpp:1424-1445`: the title pane is rewritten at runtime; the new-file screen
    // starts from stage "Name" and takes message 0x28 instead of the packed Japanese string.
    let mut screen = assets.assets.screen.clone();
    let messages = crate::assets::load_msg_archives();
    let title = crate::ui_menu_save::message_get(&messages, 0, 0x28);
    for pane in &mut screen.panes {
        if pane.name == "dtle" {
            pane.text = title.clone();
        }
        // `d_name.cpp:1489-1496`: the name pane's authored Shift-JIS string is replaced by the
        // typed name, with the message font and no character spacing.
        if pane.name == "name" {
            pane.text = name.to_string();
            pane.char_space = 0;
        }
        // `d_name.cpp:1976-1981`: moving to END ramps the `fin` button's alpha up; the name
        // string itself is never recoloured.
        if pane.name == "fin" && end {
            pane.alpha = 255;
        }
        // `d_name.cpp:2099-2103`: the initial cursor setup hides `2cu1` and shows the four
        // cursor pieces `field_0x8d4` was bound to (`:1497-1503`). The port has no grid
        // cursor yet, so `4cu` gets the character retail starts on, a space.
        if pane.name == "2cu1" {
            pane.visible = false;
        }
        if pane.name == "1cu1" || pane.name == "1cu2" || pane.name == "4cu" {
            pane.visible = true;
        }
        if pane.name == "4cu" {
            pane.text = " ".to_string();
            pane.char_space = 0;
        }
        // `d_name.cpp:2082-2100` (USA): only the English letter set shows; the hiragana and
        // katakana text panes, authored as Shift-JIS, are hidden.
        if pane.kind == crate::j2d::Kind::TextBox {
            if pane.name.starts_with("jh") || pane.name.starts_with("jk") {
                pane.visible = false;
            }
            if pane.name.starts_with("en") {
                pane.visible = true;
            }
        }
    }
    draw_screen_impl(canvas, &assets.assets, &screen, &HashMap::new(), true, None);
}

fn build() -> Option<Assets> {
    let root = AssetRoot::from_env().ok()?;
    Assets::load_from(&root, SCREEN_ARCHIVE, Some(NESTED_ARCHIVE), SCREEN_LABEL)
}

pub struct SaveAssets {
    pub assets: Assets,
    error: Option<Assets>,
    messages: crate::assets::MsgArchives,
}

impl SaveAssets {
    pub fn load(root: &AssetRoot) -> Option<Self> {
        // tww/src/d/d_menu_save.cpp:56-59
        Some(Self {
            assets: Assets::load_from(
                root,
                crate::ui_menu_save::SCREEN_ARCHIVE,
                None,
                crate::ui_menu_save::SCREEN_LABEL,
            )?,
            // tww/src/d/d_file_error.cpp:44-48
            error: Some(Assets::load_from(
                root,
                crate::ui_menu_save::ERROR_ARCHIVE,
                None,
                "file_error.blo",
            )?),
            messages: crate::assets::MsgArchives::load(root),
        })
    }

    pub fn from_parts(screen: Screen, textures: HashMap<String, Image>) -> Self {
        Self {
            assets: Assets::from_parts(screen, textures),
            error: None,
            messages: crate::assets::MsgArchives {
                normal: None,
                hyrule: None,
            },
        }
    }

    pub(crate) fn bind(&self, menu: &mut crate::ui_menu_save::SaveMenu) {
        let error = self
            .error
            .as_ref()
            .map(|a| a.screen.clone())
            .unwrap_or_else(|| Screen {
                width: 640,
                height: 480,
                color: 0,
                panes: Vec::new(),
            });
        menu.create(self.assets.screen.clone(), error);
    }

    pub(crate) fn sync_text(&self, menu: &mut crate::ui_menu_save::SaveMenu, clears: u8) {
        for pane in menu.panes.base[3..5]
            .iter_mut()
            .chain(std::iter::once(&mut menu.error.panes[2]))
        {
            if let Some(id) = pane
                .text
                .strip_prefix('\u{1}')
                .and_then(|id| id.parse().ok())
            {
                pane.set_string(&crate::ui_menu_save::message_get(
                    &self.messages,
                    clears,
                    id,
                ));
            }
        }
    }

    pub(crate) fn draw(&self, canvas: &mut Canvas, menu: &crate::ui_menu_save::SaveMenu) {
        draw_save_menu(canvas, &menu.panes, self);
        if let Some(error) = &self.error
            && menu.error.status == 1
        {
            let live = menu.error.panes.iter().map(|p| (p.tag, p)).collect();
            draw_screen(canvas, error, &live);
        }
    }
}

impl Assets {
    /// Load a top-level stage archive and, when the screen lives in a nested one,
    /// that archive inside it. `file_select.blo` is under `dat/file_select.arc`
    /// in `Stage.arc`; `menu_save.blo` and `gameover.blo` sit in their own archives.
    /// The file select archive also holds the prompt screen the retail draws
    /// over the file select (`d_s_name.cpp:362`).
    pub fn load_from(
        root: &AssetRoot,
        archive: &str,
        nested: Option<&str>,
        label: &str,
    ) -> Option<Assets> {
        let stage = root.read_archive(archive).ok()?;
        let inner = match nested {
            Some(name) => {
                let bytes = stage.read(name).ok()?.to_vec();
                Archive::parse(bytes, PathBuf::from(name)).ok()?
            }
            None => stage,
        };
        let bytes = inner.read(label).ok()?;
        let decoded = if bytes.starts_with(&crate::archive::YAZ0_MAGIC) {
            match crate::archive::yaz0_decode(bytes, label) {
                Ok(bytes) => bytes,
                Err(_) => return None,
            }
        } else {
            bytes.to_vec()
        };
        let screen = crate::j2d::parse(&decoded)?;
        let parts = inner
            .read(crate::ui_file_select_parts::PARTS_LABEL)
            .ok()
            .and_then(|bytes| blo_screen(bytes, crate::ui_file_select_parts::PARTS_LABEL))
            .map(crate::ui_file_select_parts::Parts::bind);
        let mut textures = HashMap::new();
        for name in inner.entries() {
            if !name.ends_with(".bti") {
                continue;
            }
            let Some(bytes) = inner.read(name).ok() else {
                continue;
            };
            if let Some(image) = decode_bti(bytes, name) {
                textures.insert(name.to_string(), image);
            }
        }
        // `dMenu_Option_c::screenSet` resolves PIC1 textures through the global
        // resource loader (`d_menu_option.cpp:47-48`), so the note/cursor pictures
        // come from `menures.arc`, not from `optres.arc` or the font archive.
        for texture_archive in [FONT_ARCHIVE, MENU_ARCHIVE, MSG_ARCHIVE] {
            let Ok(font_archive) = root.read_archive(texture_archive) else {
                continue;
            };
            for name in font_archive.entries() {
                if !name.ends_with(".bti") || textures.contains_key(name) {
                    continue;
                }
                if let Ok(bytes) = font_archive.read(name) {
                    if let Some(image) = decode_bti(bytes, name) {
                        textures.insert(name.to_string(), image);
                    }
                }
            }
        }
        let mut names = Vec::new();
        let mut font_data = Vec::new();
        for pane in &screen.panes {
            let Some(name) = pane.font.as_deref() else {
                continue;
            };
            if names.iter().any(|entry| entry == name) {
                continue;
            }
            let Some(bytes) = font_bytes(root, &inner, name) else {
                continue;
            };
            names.push(name.to_string());
            font_data.push(bytes);
        }
        Some(Assets {
            screen,
            parts,
            textures,
            names,
            font_data,
        })
    }

    /// A texture by the name a pane names it with. RARC entries are spelled in the archive's
    /// own case (`r01_col_0.bti`) while the BLO may name them differently (`R01_col_0.bti`),
    /// so an exact miss falls back to a case-insensitive match, the way the port's map texture
    /// lookup already compares names (`ui_menu_fmap2::lookup_texture`).
    pub fn texture(&self, name: &str) -> Option<&Image> {
        self.textures.get(name).or_else(|| {
            self.textures
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, image)| image)
        })
    }

    /// Add the `.bti` textures of another archive of the same resource set: a screen's BLO
    /// only embeds some of the images it names, and the sea chart's map images live beside it
    /// in `Fmap.arc` (`d_menu_fmap2.cpp`'s texture loader).
    pub fn load_texture_archive(&mut self, root: &AssetRoot, archive: &str) {
        let Ok(archive) = root.read_archive(archive) else {
            return;
        };
        for name in archive.entries() {
            if !name.ends_with(".bti") || self.textures.contains_key(name) {
                continue;
            }
            let Ok(bytes) = archive.read(name) else {
                continue;
            };
            if let Some(image) = decode_bti(bytes, name) {
                self.textures.insert(name.to_string(), image);
            }
        }
    }

    pub fn from_parts(screen: Screen, textures: HashMap<String, Image>) -> Assets {
        Assets {
            screen,
            parts: None,
            textures,
            names: Vec::new(),
            font_data: Vec::new(),
        }
    }
}

fn font_bytes(root: &AssetRoot, local: &Archive, name: &str) -> Option<Vec<u8>> {
    if let Some(bytes) = local.read(name).ok() {
        return Some(bytes.to_vec());
    }
    // A blo names the font with the language marker the screen was authored in
    // (`rock_24_20_4i_e.bfn`) while the disc spells the file with the region's
    // (`rock_24_20_4i_usa.bfn`, `d_msg.cpp:960`). The retail never resolves the blo's
    // name: it puts the message font on the text boxes instead
    // (`d_file_select.cpp:2347-2541`, the font from `:125`), so the name only has to
    // pick the same file the message font is.
    let base = name.strip_suffix(".bfn")?;
    let stem = base.rsplit_once('_').map(|(stem, _)| stem)?;
    let archive = root.read_archive(FONT_ARCHIVE).ok()?;
    let entries = archive.entries();
    let mut locale: Option<&str> = None;
    for entry in &entries {
        let Some(tail) = entry.strip_prefix(stem) else {
            continue;
        };
        if !tail.ends_with(".bfn") || !tail.starts_with('_') {
            continue;
        }
        if locale.is_none_or(|best| tail < best) {
            locale = Some(tail);
        }
    }
    let tail = locale?;
    archive
        .read(&format!("{stem}{tail}"))
        .ok()
        .map(|bytes| bytes.to_vec())
}

thread_local! {
    static FONTS: RefCell<FontBank> = RefCell::new(FontBank::new());
}

fn with_fonts<R>(assets: &Assets, run: impl FnOnce(&mut FontBank) -> R) -> R {
    FONTS.with(|cell| {
        let mut bank = cell.borrow_mut();
        if bank.len() != assets.font_data.len() {
            let fonts = assets
                .font_data
                .iter()
                .map(|bytes| ResFont::from_bytes(bytes))
                .collect();
            *bank = FontBank::with_fonts(fonts);
        }
        run(&mut bank)
    })
}

/// Draw a short label with the file-select font bank. Shell menus that have no BLO of
/// their own use this instead of anonymous rectangles so their text is readable.
fn draw_label_with_binding(
    canvas: &mut Canvas,
    assets: &Assets,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: u32,
    binding_h: u8,
) {
    if text.is_empty() {
        return;
    }
    with_fonts(assets, |fonts| {
        let Some(slot) = assets.names.first().and_then(|name| assets.font_slot(name)) else {
            return;
        };
        let mut box_ = TextBox::default();
        box_.initiate(fonts, Some(slot), text.as_bytes(), binding_h, 2);
        box_.set_char_color(color);
        box_.set_grad_color(color);
        box_.set_font_size(size, size);
        let width = text.len() as f32 * size;
        let height = size * 1.4;
        let layout = box_.draw_self(fonts, [0.0, 0.0, width, height], 0.0, 0.0, 0xFF);
        if let Some(font) = fonts.get(slot) {
            canvas.draw_layout(&layout, font, [x, y], 0xFF);
        }
    });
}

/// [`draw_label`] inside a box: a string wider than `width` shrinks its
/// horizontal size only, the fit `d_menu_dmap.cpp:1374-1379` gives text panes.
pub fn draw_label_fitted(
    canvas: &mut Canvas,
    assets: &Assets,
    text: &str,
    x: f32,
    y: f32,
    width: f32,
    size: f32,
    color: u32,
) {
    if text.is_empty() || width <= 0.0 || size <= 0.0 {
        return;
    }
    with_fonts(assets, |fonts| {
        let Some(slot) = assets.names.first().and_then(|name| assets.font_slot(name)) else {
            return;
        };
        let mut box_ = TextBox::default();
        box_.initiate(fonts, Some(slot), text.as_bytes(), 0, 2);
        box_.set_char_color(color);
        box_.set_grad_color(color);
        let mut size = size;
        box_.set_font_size(size, size);
        let measured = box_.draw_self(fonts, [0.0, 0.0, 1.0e6, size * 1.4], 0.0, 0.0, 0xFF);
        if measured.size[0] > width {
            size *= width / measured.size[0];
            box_.set_font_size(size, size);
        }
        let layout = box_.draw_self(fonts, [0.0, 0.0, width, size * 1.4], 0.0, 0.0, 0xFF);
        if let Some(font) = fonts.get(slot) {
            canvas.draw_layout(&layout, font, [x, y], 0xFF);
        }
    });
}

pub fn draw_label(
    canvas: &mut Canvas,
    assets: &Assets,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: u32,
) {
    draw_label_with_binding(canvas, assets, text, x, y, size, color, 0);
}

pub fn draw_label_left(
    canvas: &mut Canvas,
    assets: &Assets,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: u32,
) {
    draw_label_with_binding(canvas, assets, text, x, y, size, color, 2);
}

pub fn draw_file_select(canvas: &mut Canvas, panes: &FileSelectPanes, assets: &Assets) {
    // The retail hangs the file select over a night sky and a cloth: the sky
    // is the J3D model `vr_sky.bdl` the `Vrbox` actor loads
    // (`d_a_vrbox.cpp:165`, spawned by `d_stage.cpp:2241-2244`), the cloth the
    // `MENU_CLOTH_TYPE_FILE_SELECT` mesh `dScnName_c::cloth2D_create` builds
    // (`d_s_name.cpp:342-352`) and `dDlst_FLSEL_CLOTH_c::draw` lays over the sky
    // (`d_s_name.cpp:1495-1502`). Neither reaches the 2D canvas this screen is
    // drawn into, so the backdrop is the cloth colour at the cloth's own alpha
    // (`d_menu_cloth.cpp:66-69`) over the layer behind.
    //
    // `file_select.blo`'s BACK pane binds `sky_cloth.bti`, which is on no disc;
    // the retail draws the parchment with the runtime `dMCloth_c` mesh instead
    // (`d_s_name.cpp:342-352`). Paint the same silhouette into the canvas so the
    // world behind the menu does not show through the semi-transparent BLO panes.
    crate::cloth::draw_backdrop(canvas, true, 0.0);
    draw_screen_impl(
        canvas,
        assets,
        &assets.screen,
        &live_table(panes),
        false,
        None,
    );
    crate::ui_file_select_parts::draw(canvas, assets);
}

pub fn draw_save_menu(canvas: &mut Canvas, panes: &SavePanes, assets: &SaveAssets) {
    draw_screen_impl(
        canvas,
        &assets.assets,
        &assets.assets.screen,
        &save_live_table(panes),
        true,
        None,
    );
}

/// The save and game over screens give `fopMsgM_setAlpha` a live `mNowAlpha`
/// that is zero when hidden (`f_op_msg_mng.cpp:9900-9928`), while the file
/// select's `parts_set` leaves zero meaning "not written yet" and falls back to
/// the blo's alpha. `draw_screen` takes the live value unconditionally.
pub fn draw_screen(canvas: &mut Canvas, assets: &Assets, live: &HashMap<&str, &Pane>) {
    draw_screen_impl(canvas, assets, &assets.screen, live, true, None);
}

/// Draw one J2D screen with the live panes the retail bound to it.
pub fn draw_screen_table(
    canvas: &mut Canvas,
    assets: &Assets,
    screen: &Screen,
    live: &HashMap<&str, &Pane>,
) {
    draw_screen_impl(canvas, assets, screen, live, false, None);
}

/// [`draw_screen_table`] with the live alpha taken as written, zero hiding the pane: the
/// pause screens' `fopMsgM_setAlpha` leaves `mNowAlpha` authoritative, unlike the file
/// select's `parts_set`.
pub fn draw_screen_live(
    canvas: &mut Canvas,
    assets: &Assets,
    screen: &Screen,
    live: &HashMap<&str, &Pane>,
) {
    draw_screen_impl(canvas, assets, screen, live, true, None);
}

/// [`draw_screen_live`] with runtime texture substitutions: a pane named in `overrides`
/// draws that texture instead of the one the BLO or the live pane carries. The sea chart
/// swaps its sector images in by name (`d_menu_fmap.cpp`'s texture loading), and the BLO's
/// uv window, tint and draw order still belong to the original picture.
pub fn draw_screen_textured(
    canvas: &mut Canvas,
    assets: &Assets,
    screen: &Screen,
    live: &HashMap<&str, &Pane>,
    overrides: &HashMap<&str, &str>,
) {
    draw_screen_impl(canvas, assets, screen, live, true, Some(overrides));
}

fn draw_screen_impl(
    canvas: &mut Canvas,
    assets: &Assets,
    screen: &Screen,
    live: &HashMap<&str, &Pane>,
    zero_alpha_clear: bool,
    overrides: Option<&HashMap<&str, &str>>,
) {
    let nodes = &screen.panes;
    let mut origin = vec![[0.0f32; 2]; nodes.len()];
    let mut shift = vec![[0.0f32; 2]; nodes.len()];
    let mut alpha = vec![0f32; nodes.len()];
    let mut shown = vec![false; nodes.len()];
    with_fonts(assets, |fonts| {
        for (index, node) in nodes.iter().enumerate() {
            let pane = live
                .get(node.name.as_str())
                .copied()
                .filter(|entry| bound_to(entry, node));
            // J2DPane::update adds `parent.globalBounds.origin - parent.bounds.origin`
            // (J2DPane.cpp:268). `changeUseTrans` has already rebased every
            // pane's bounds to (0,0) and moved that origin into the translate,
            // so `parent.bounds.origin` is zero here and the whole of the
            // parent's global origin is what lands on the child: stream bounds
            // are relative to the parent pane, not absolute.
            let parent_offset = node.parent.map_or([0.0f32; 2], |p| origin[p]);
            let parent_alpha = if node.influenced_alpha {
                node.parent.map_or(1.0f32, |p| alpha[p])
            } else {
                1.0
            };
            let parent_shown = node.parent.is_none_or(|p| shown[p]);
            let own_shift = pane.map_or([0.0f32; 2], |entry| {
                [
                    entry.pos_center.x - entry.pos_center_orig.x,
                    entry.pos_center.y - entry.pos_center_orig.y,
                ]
            });

            // The parent's global origin already carries the parent's own shift,
            // so the child adds only its own translation on top of the offset.
            // Accumulating the parent's shift here would apply it twice.
            shift[index] = own_shift;
            origin[index] = [
                parent_offset[0] + node.bounds.x + shift[index][0],
                parent_offset[1] + node.bounds.y + shift[index][1],
            ];
            alpha[index] = parent_alpha * own_alpha(node, pane, zero_alpha_clear);
            // A live pane carries the retail's own `show()`/`hide()` state, which
            // overrides the BLO's authored visibility (`J2DPane::show`/`hide`).
            shown[index] = parent_shown && own_visible(node, pane);
            let trace = std::env::var_os("FS_TRACE").is_some();
            let trace_slots = std::env::var_os("FS_SLOTS").is_some();
            if trace && (own_shift[0].abs() > 0.5 || own_shift[1].abs() > 0.5) {
                eprintln!(
                    "  RESIDUAL {:>10} shift=({:.1},{:.1}) drawn_at=({:.0},{:.0}) shown={} a={:.2}",
                    node.name,
                    own_shift[0],
                    own_shift[1],
                    origin[index][0],
                    origin[index][1],
                    shown[index],
                    alpha[index]
                );
            }
            if trace_slots {
                eprintln!(
                    "  PANE[{index:3}] {:>8} par={:?} at=({:.0},{:.0}) bounds=({:.0},{:.0} {:.0}x{:.0}) shown={} a={:.2} tex={:?} live={}",
                    node.name,
                    node.parent,
                    origin[index][0],
                    origin[index][1],
                    node.bounds.x,
                    node.bounds.y,
                    node.bounds.w,
                    node.bounds.h,
                    shown[index],
                    alpha[index],
                    node.texture,
                    pane.is_some()
                );
            }
            if shown[index] && alpha[index] > 0.0 {
                let size = pane.map_or([node.bounds.w, node.bounds.h], |entry| {
                    [entry.size.x, entry.size.y]
                });
                let rect = [origin[index][0], origin[index][1], size[0], size[1]];
                match node.kind {
                    Kind::Picture => draw_picture(
                        canvas,
                        assets,
                        node,
                        pane,
                        rect,
                        alpha[index],
                        overrides.and_then(|map| map.get(node.name.as_str()).copied()),
                    ),
                    Kind::TextBox => {
                        draw_text(canvas, fonts, assets, node, pane, rect, alpha[index])
                    }
                    Kind::Window => draw_window(canvas, assets, node, rect, alpha[index]),
                    _ => {}
                }
            }
        }
    });
}

fn lerp_color(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8)
}

/// One frame texture piece: `J2DWindow::drawFrameTexture` (`J2DWindow.cpp:282-332`).
/// The texture coordinates are GX texcoords (`S10.5` fixed point of texels), so a
/// value of `0x8000` reads as 1.0 here: past the end of these small frame textures,
/// where the clamp wrap pins it to the texture edge.
fn draw_frame_piece(canvas: &mut Canvas, image: &Image, rect: [f32; 4], uv: [f32; 4], alpha: f32) {
    if rect[2] <= 0.0 || rect[3] <= 0.0 {
        return;
    }
    let pivot = [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5];
    blit(
        canvas,
        image,
        rect,
        0.0,
        pivot,
        false,
        [[255, 255, 255, 255]; 4],
        alpha,
        uv,
        [0, 0, 0, 255],
        [255, 255, 255, 255],
    );
}

/// The parts [`draw_window_parts`] needs, from a stream pane or a ported menu pane.
pub struct WindowDraw<'a> {
    pub frame_textures: [Option<&'a Image>; 4],
    pub corner_color: [u32; 4],
    pub window_box: [f32; 4],
    pub window_field: u8,
    pub contents_texture: Option<&'a Image>,
}

fn draw_window(
    canvas: &mut Canvas,
    assets: &Assets,
    node: &ScreenPane,
    rect: [f32; 4],
    alpha: f32,
) {
    let window = WindowDraw {
        frame_textures: node
            .frame_textures
            .each_ref()
            .map(|texture| texture.as_deref().and_then(|name| assets.texture(name))),
        corner_color: node.corner_color,
        window_box: [
            node.window_box.x,
            node.window_box.y,
            node.window_box.w,
            node.window_box.h,
        ],
        window_field: node.window_field,
        contents_texture: node
            .contents_texture
            .as_deref()
            .and_then(|name| assets.texture(name)),
    };
    draw_window_parts(canvas, &window, rect, alpha);
}

/// `J2DWindow::draw_private` (`J2DWindow.cpp:79-173`): the contents colour quad with the
/// optional contents texture, then the four frame textures around the window's edges.
pub fn draw_window_parts(canvas: &mut Canvas, node: &WindowDraw<'_>, rect: [f32; 4], alpha: f32) {
    let [x, y, w, h] = rect;
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let window = node.window_box;
    let contents = [
        x + window[0],
        y + window[1],
        window[2].min(w - window[0]),
        window[3].min(h - window[1]),
    ];
    if contents[2] > 0.0 && contents[3] > 0.0 {
        let colors = [
            unpack_color(node.corner_color[0]),
            unpack_color(node.corner_color[1]),
            unpack_color(node.corner_color[3]),
            unpack_color(node.corner_color[2]),
        ];
        let [cx, cy, cw, ch] = contents;
        let x0 = cx.max(0.0) as usize;
        let y0 = cy.max(0.0) as usize;
        let x1 = ((cx + cw).max(0.0) as usize).min(canvas.width);
        let y1 = ((cy + ch).max(0.0) as usize).min(canvas.height);
        for py in y0..y1 {
            let v = ((py as f32 + 0.5 - cy) / ch).clamp(0.0, 1.0);
            for px in x0..x1 {
                let u = ((px as f32 + 0.5 - cx) / cw).clamp(0.0, 1.0);
                let top = lerp_color(colors[0], colors[1], u);
                let bottom = lerp_color(colors[3], colors[2], u);
                let color = lerp_color(top, bottom, v);
                canvas.blend(px, py, color, alpha);
            }
        }
    }
    if let Some(image) = node.contents_texture {
        let pivot = [
            contents[0] + contents[2] * 0.5,
            contents[1] + contents[3] * 0.5,
        ];
        // `J2DWindow::drawContentsTexture` (`J2DWindow.cpp:312-330`) centres the
        // texture in the contents box rather than stretching it.
        let (tex_w, tex_h) = (image.width as f32, image.height as f32);
        let uv = if tex_w > 0.0 && tex_h > 0.0 {
            let s0 = -(contents[2] / tex_w - 1.0) / 2.0;
            let t0 = -(contents[3] / tex_h - 1.0) / 2.0;
            [s0, t0, s0 + contents[2] / tex_w, t0 + contents[3] / tex_h]
        } else {
            [0.0, 0.0, 1.0, 1.0]
        };
        blit(
            canvas,
            image,
            contents,
            0.0,
            pivot,
            false,
            [[255, 255, 255, 255]; 4],
            alpha,
            uv,
            [0, 0, 0, 255],
            [255, 255, 255, 255],
        );
    }
    let frame = node.frame_textures;
    let [Some(tex1), Some(tex2), Some(tex3), Some(tex4)] = frame else {
        return;
    };
    let field = node.window_field;
    let bit = |n: u8| field >> n & 1 != 0;
    let (tw1, th1) = (tex1.width as f32, tex1.height as f32);
    let (tw2, th2) = (tex2.width as f32, tex2.height as f32);
    let (tw3, th3) = (tex3.width as f32, tex3.height as f32);
    let (tw4, th4) = (tex4.width as f32, tex4.height as f32);
    // `J2DWindow::drawSelf` only draws when the pane is at least as large as the
    // frame textures it was built from (`J2DWindow.cpp:86-93,211`).
    if w < tw1 + tw2 || h < th1 + th3 {
        return;
    }
    let right = w - tw4;
    let top = h - th4;
    let left = tw1;
    let bottom = th1;
    let corner_uv = |flip_s: bool, flip_t: bool| {
        [
            if flip_s { 1.0 } else { 0.0 },
            if flip_t { 1.0 } else { 0.0 },
            if flip_s { 0.0 } else { 1.0 },
            if flip_t { 0.0 } else { 1.0 },
        ]
    };
    draw_frame_piece(
        canvas,
        tex1,
        [x, y, tw1, th1],
        corner_uv(bit(7), bit(6)),
        alpha,
    );
    draw_frame_piece(
        canvas,
        tex2,
        [x + right, y, tw2, th2],
        corner_uv(bit(5), bit(4)),
        alpha,
    );
    draw_frame_piece(
        canvas,
        tex4,
        [x + right, y + top, tw4, th4],
        corner_uv(bit(1), bit(0)),
        alpha,
    );
    draw_frame_piece(
        canvas,
        tex3,
        [x, y + top, tw3, th3],
        corner_uv(bit(3), bit(2)),
        alpha,
    );
    let s2 = if bit(5) { 1.0 } else { 0.0 };
    let t2 = if bit(4) { 0.0 } else { 1.0 };
    draw_frame_piece(
        canvas,
        tex2,
        [x + left, y, right - left, th2],
        [s2, 1.0 - t2, s2, t2],
        alpha,
    );
    let s4 = if bit(1) { 0.0 } else { 1.0 };
    let t4 = if bit(0) { 0.0 } else { 1.0 };
    // The edge strips read their own texcoords (`J2DWindow.cpp:155-166`): unlike the
    // corner calls, a set bit selects the far half rather than the near one.
    let edge_t4 = if bit(0) { 1.0 } else { 0.0 };
    draw_frame_piece(
        canvas,
        tex4,
        [x + right, y + bottom, tw4, top - bottom],
        [1.0 - s4, edge_t4, s4, edge_t4],
        alpha,
    );
    draw_frame_piece(
        canvas,
        tex4,
        [x + left, y + top, right - left, th4],
        [s4, 1.0 - t4, s4, t4],
        alpha,
    );
    let s3 = if bit(3) { 0.0 } else { 1.0 };
    let edge_t3 = if bit(2) { 1.0 } else { 0.0 };
    draw_frame_piece(
        canvas,
        tex3,
        [x, y + bottom, tw3, top - bottom],
        [1.0 - s3, edge_t3, s3, edge_t3],
        alpha,
    );
}

fn bound_to(pane: &Pane, node: &ScreenPane) -> bool {
    pane.pos_center_orig.x == node.bounds.x + node.bounds.w * 0.5
        && pane.pos_center_orig.y == node.bounds.y + node.bounds.h * 0.5
        && pane.size_orig.x == node.bounds.w
        && pane.size_orig.y == node.bounds.h
}

fn own_alpha(node: &ScreenPane, pane: Option<&Pane>, zero_alpha_clear: bool) -> f32 {
    let value = match pane {
        Some(entry) if zero_alpha_clear || entry.now_alpha != 0 => entry.now_alpha,
        Some(_) if node.kind == Kind::TextBox => return 0.0,
        _ => node.alpha,
    };
    f32::from(value) / 255.0
}

fn own_visible(node: &ScreenPane, pane: Option<&Pane>) -> bool {
    pane.map_or(node.visible, |p| p.visible)
}

fn draw_picture(
    canvas: &mut Canvas,
    assets: &Assets,
    node: &ScreenPane,
    pane: Option<&Pane>,
    rect: [f32; 4],
    alpha: f32,
    override_texture: Option<&str>,
) {
    let Some(name) = override_texture
        .or_else(|| pane.and_then(|p| p.texture))
        .or(node.texture.as_deref())
    else {
        return;
    };
    let Some(image) = assets.texture(name) else {
        return;
    };
    let rotation = pane.map_or(node.rotation, |p| p.rotation);
    let (black, white) = match pane {
        Some(pane) => (
            [pane.black.r, pane.black.g, pane.black.b, pane.black.a],
            [pane.white.r, pane.white.g, pane.white.b, pane.white.a],
        ),
        None => (
            unpack_color(node.color_black),
            unpack_color(node.color_white),
        ),
    };
    draw_picture_image_tinted(canvas, image, node, rect, rotation, alpha, black, white);
}

/// One `J2DPicture` draw: [`blit`] with the pane's uv window and corner tint.
/// `rotation` is in J2D angle units (1/65536 turn), the live pane's in the file
/// select screen and the blo's in the opening's.
/// Blit a decoded texture with the pane's own white tint and no uv window, the case the meter
/// panes use when they carry their own texture (`d_meter.cpp`'s `fopMsgM_setPaneData` path).
pub fn blit_texture(
    canvas: &mut Canvas,
    image: &Image,
    rect: [f32; 4],
    tint: [u8; 4],
    opacity: f32,
) {
    let pivot = [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5];
    blit(
        canvas,
        image,
        rect,
        0.0,
        pivot,
        false,
        [tint; 4],
        opacity,
        [0.0, 0.0, 1.0, 1.0],
        [0, 0, 0, 255],
        [255, 255, 255, 255],
    );
}

pub fn draw_picture_image(
    canvas: &mut Canvas,
    image: &Image,
    node: &ScreenPane,
    rect: [f32; 4],
    rotation: u16,
    alpha: f32,
) {
    draw_picture_image_tinted(
        canvas,
        image,
        node,
        rect,
        rotation,
        alpha,
        unpack_color(node.color_black),
        unpack_color(node.color_white),
    );
}

/// `J2DPicture::setBlackWhite` (`d_file_select.cpp:554` and `d_file_select.cpp:1709`) gives a
/// picture its two colours, and `J2DPicture::setTevMode` (`J2DPicture.cpp:522`) turns an
/// intensity texture into the ramp between them. The corner colours stay the vertex colours.
pub fn draw_picture_image_tinted(
    canvas: &mut Canvas,
    image: &Image,
    node: &ScreenPane,
    rect: [f32; 4],
    rotation: u16,
    alpha: f32,
    black: [u8; 4],
    white: [u8; 4],
) {
    draw_picture_image_at(
        canvas, image, node, rect, rotation, None, alpha, black, white,
    );
}

/// [`draw_picture_image_tinted`] about an explicit centre: the item box's ring and
/// light pictures rotate about the pivot `lightMove` computes (`d_mesg.cpp:2085-2099`).
pub fn draw_picture_image_pivot(
    canvas: &mut Canvas,
    image: &Image,
    node: &ScreenPane,
    rect: [f32; 4],
    rotation: u16,
    pivot: [f32; 2],
    alpha: f32,
    black: [u8; 4],
    white: [u8; 4],
) {
    draw_picture_image_at(
        canvas,
        image,
        node,
        rect,
        rotation,
        Some(pivot),
        alpha,
        black,
        white,
    );
}

fn draw_picture_image_at(
    canvas: &mut Canvas,
    image: &Image,
    node: &ScreenPane,
    rect: [f32; 4],
    rotation: u16,
    pivot: Option<[f32; 2]>,
    alpha: f32,
    black: [u8; 4],
    white: [u8; 4],
) {
    let tumble = node.pic_mirror & 4 != 0;
    let uv = tex_coord(node.pic_binding, node.pic_mirror, rect, image);
    // `J2DPane::makeMatrix` turns the pane's rotation with `MTXRotDeg`, so the
    // stream's rotation is a whole number of degrees (`J2DPane.cpp:250`), and the
    // pane turns about the base position `J2DPane::setBasePosition` picked from
    // the pane's own box (`J2DPane.cpp:260-277`).
    let offset = base_offset(node.base_position, [rect[2], rect[3]]);
    let pivot = pivot.unwrap_or([rect[0] + offset[0], rect[1] + offset[1]]);
    blit(
        canvas,
        image,
        rect,
        f32::from(rotation).to_radians(),
        pivot,
        tumble,
        node.corner_color.map(unpack_color),
        alpha,
        uv,
        black,
        white,
    );
}

/// A live pane carries the values the retail code changed after the screen was
/// loaded; a value it left at zero still comes from the screen.
fn live_or_blo(live: Option<f32>, blo: f32) -> f32 {
    match live {
        Some(value) if value != 0.0 => value,
        _ => blo,
    }
}

/// `J2DPane::setBasePosition` puts the pivot on a third of the pane's width and
/// a third of its height: `pos % 3` picks the column and `pos / 3` the row
/// (`J2DPane.cpp:260-277`).
fn base_offset(base: u8, size: [f32; 2]) -> [f32; 2] {
    let x = match base % 3 {
        0 => 0.0,
        1 => size[0] * 0.5,
        _ => size[0],
    };
    let y = match base / 3 {
        0 => 0.0,
        1 => size[1] * 0.5,
        _ => size[1],
    };
    [x, y]
}

fn wrap_axis(value: i64, size: usize, mode: u8) -> (usize, f32) {
    let span = size as i64;
    if mode == WRAP_MIRROR {
        let cycle = span * 2;
        let folded = value.rem_euclid(cycle);
        if folded < span {
            return (folded as usize, 0.0);
        }
        return ((cycle - folded - 1) as usize, 1.0);
    }
    if mode == WRAP_REPEAT {
        return (value.rem_euclid(span) as usize, 0.0);
    }
    (value.clamp(0, span - 1) as usize, 0.0)
}

fn sample_nearest(image: &Image, s: f32, t: f32) -> [f32; 4] {
    let sx = wrap_axis(
        (s * image.width as f32).floor() as i64,
        image.width,
        image.wrap_s,
    )
    .0;
    let sy = wrap_axis(
        (t * image.height as f32).floor() as i64,
        image.height,
        image.wrap_t,
    )
    .0;
    let from = (sy * image.width + sx) * 4;
    [
        f32::from(image.pixels[from]),
        f32::from(image.pixels[from + 1]),
        f32::from(image.pixels[from + 2]),
        f32::from(image.pixels[from + 3]),
    ]
}

fn sample_linear(image: &Image, s: f32, t: f32) -> [f32; 4] {
    let fx = s * image.width as f32 - 0.5;
    let fy = t * image.height as f32 - 0.5;
    let ix = fx.floor();
    let iy = fy.floor();
    let frac_x = fx - ix;
    let frac_y = fy - iy;
    let mut taps = [(0usize, 0f32); 4];
    for (index, (dx, dy, base_x, base_y)) in [
        (0i64, 0i64, 1.0 - frac_x, 1.0 - frac_y),
        (1, 0, frac_x, 1.0 - frac_y),
        (0, 1, 1.0 - frac_x, frac_y),
        (1, 1, frac_x, frac_y),
    ]
    .into_iter()
    .enumerate()
    {
        let (sx, mirror_x) = wrap_axis(ix as i64 + dx, image.width, image.wrap_s);
        let (sy, mirror_y) = wrap_axis(iy as i64 + dy, image.height, image.wrap_t);
        let wx = if mirror_x > 0.5 { 1.0 - base_x } else { base_x };
        let wy = if mirror_y > 0.5 { 1.0 - base_y } else { base_y };
        taps[index] = (sy * image.width + sx, wx * wy);
    }
    let mut out = [0f32; 4];
    for channel in 0..4 {
        let mut total = 0f32;
        for (from, weight) in taps {
            total += f32::from(image.pixels[from * 4 + channel]) * weight;
        }
        out[channel] = total;
    }
    out
}

const WRAP_REPEAT: u8 = 1;
const WRAP_MIRROR: u8 = 2;

const BIND_BOTTOM: u8 = 1;
const BIND_TOP: u8 = 2;
const BIND_RIGHT: u8 = 4;
const BIND_LEFT: u8 = 8;

fn tex_coord(binding: u8, mirror: u8, rect: [f32; 4], image: &Image) -> [f32; 4] {
    let tumble = mirror & 4 != 0;
    let mirror_x = mirror & 2 != 0;
    let mirror_y = mirror & 1 != 0;
    let (bind_left, bind_right, bind_top, bind_bottom) = if !tumble {
        (
            if mirror_x {
                binding & BIND_RIGHT != 0
            } else {
                binding & BIND_LEFT != 0
            },
            if mirror_x {
                binding & BIND_LEFT != 0
            } else {
                binding & BIND_RIGHT != 0
            },
            if mirror_y {
                binding & BIND_BOTTOM != 0
            } else {
                binding & BIND_TOP != 0
            },
            if mirror_y {
                binding & BIND_TOP != 0
            } else {
                binding & BIND_BOTTOM != 0
            },
        )
    } else {
        (
            if mirror_x {
                binding & BIND_BOTTOM != 0
            } else {
                binding & BIND_TOP != 0
            },
            if mirror_x {
                binding & BIND_TOP != 0
            } else {
                binding & BIND_BOTTOM != 0
            },
            if mirror_y {
                binding & BIND_LEFT != 0
            } else {
                binding & BIND_RIGHT != 0
            },
            if mirror_y {
                binding & BIND_RIGHT != 0
            } else {
                binding & BIND_LEFT != 0
            },
        )
    };
    let (rect_w, rect_h) = if tumble {
        (rect[3], rect[2])
    } else {
        (rect[2], rect[3])
    };
    // `J2DPicture::drawFullSet` measures the window against the texture's own
    // width and height even when the quad is tumbled (`J2DPicture.cpp:291-295`).
    let (tex_w, tex_h) = (image.width as f32, image.height as f32);
    let (mut s0, mut s1) = if bind_left {
        (0.0f32, if bind_right { 1.0 } else { rect_w / tex_w })
    } else if bind_right {
        (1.0 - rect_w / tex_w, 1.0)
    } else {
        let half = rect_w / tex_w / 2.0;
        (0.5 - half, 0.5 + half)
    };
    let (mut t0, mut t1) = if bind_top {
        (0.0f32, if bind_bottom { 1.0 } else { rect_h / tex_h })
    } else if bind_bottom {
        (1.0 - rect_h / tex_h, 1.0)
    } else {
        let half = rect_h / tex_h / 2.0;
        (0.5 - half, 0.5 + half)
    };
    if mirror_x {
        core::mem::swap(&mut s0, &mut s1);
    }
    if mirror_y {
        core::mem::swap(&mut t0, &mut t1);
    }
    [s0, t0, s1, t1]
}

fn draw_text(
    canvas: &mut Canvas,
    fonts: &mut FontBank,
    assets: &Assets,
    node: &ScreenPane,
    pane: Option<&Pane>,
    rect: [f32; 4],
    alpha: f32,
) {
    let text = pane.map_or(node.text.as_str(), |p| p.text.as_str());
    if text.is_empty() || rect[2] <= 0.0 || rect[3] <= 0.0 {
        return;
    }
    let Some(slot) = node.font.as_deref().and_then(|name| assets.font_slot(name)) else {
        return;
    };
    let mut box_ = TextBox::default();
    box_.initiate(
        fonts,
        Some(slot),
        text.as_bytes(),
        node.binding_h,
        node.binding_v,
    );
    box_.set_char_color(node.char_color);
    box_.set_grad_color(node.grad_color);
    if let Some(live) = pane {
        box_.shift_set(live.shift_x, live.shift_y);
    }
    // `J2DTextBox`'s stream constructor takes the char space, the line space and
    // the font size straight from the stream (`J2DTextBox.cpp:44-47`); a live pane
    // only carries the values the retail code changed since (`fopMsgM_setPaneData`).
    let mut size_x = live_or_blo(pane.map(|p| p.font_size_x), f32::from(node.font_size_x));
    let size_y = live_or_blo(pane.map(|p| p.font_size_y), f32::from(node.font_size_y));
    box_.set_font_size(size_x, size_y);
    let space = live_or_blo(pane.map(|p| p.char_space), node.char_space as f32);
    box_.set_char_space(space);
    let line = live_or_blo(pane.map(|p| p.line_space), node.line_space as f32);
    box_.set_line_space(line);
    let bounds = [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]];
    let level = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    // `d_menu_dmap.cpp:1374-1379` fits an overlong string by shrinking the horizontal
    // size only, keeping the line height. The string is measured without the box's
    // wrap width, or a string that wraps would never read as too wide.
    let wide = [rect[0], rect[1], rect[0] + 1.0e6, rect[1] + rect[3]];
    let measured = box_.draw_self(fonts, wide, rect[0], rect[1], level);
    if measured.size[0] > rect[2] && measured.size[0] > 0.0 {
        size_x *= rect[2] / measured.size[0];
        box_.set_font_size(size_x, size_y);
    }
    let layout = box_.draw_self(fonts, bounds, rect[0], rect[1], level);
    if let Some(font) = fonts.get(slot) {
        // The draw alpha already rides in the layout's vertex colours
        // (`J2DPrint.cpp:171-172`), so the raster needs no second copy of it.
        canvas.draw_layout(&layout, font, [rect[0], rect[1]], 0xFF);
    }
}

/// `JUtility::TColor::toUInt32` (`TColor.h:20`) hands the `{r, g, b, a}` bytes to
/// the word in the GameCube's big-endian order, so a stored colour word reads back
/// as 0xRRGGBBAA: red in the top byte, alpha in the bottom one. The retail code
/// depends on that order (`J2DScreen.cpp:184` replaces the low byte with the
/// alpha, `J2DWindow.cpp:229` tests the low byte against 0xFF).
fn unpack_color(value: u32) -> [u8; 4] {
    crate::j2d::unpack_color(value)
}

fn corner(tint: [[u8; 4]; 4], u: f32, v: f32) -> [f32; 4] {
    let mut out = [0.0f32; 4];
    let weights = [(1.0 - u) * (1.0 - v), u * (1.0 - v), (1.0 - u) * v, u * v];
    for (channel, slot) in out.iter_mut().enumerate() {
        let mut sum = 0.0f32;
        for (index, weight) in weights.iter().enumerate() {
            sum += f32::from(tint[index][channel]) * weight;
        }
        *slot = sum;
    }
    out
}

fn blit(
    canvas: &mut Canvas,
    image: &Image,
    rect: [f32; 4],
    angle: f32,
    pivot: [f32; 2],
    tumble: bool,
    tint: [[u8; 4]; 4],
    opacity: f32,
    uv: [f32; 4],
    black: [u8; 4],
    white: [u8; 4],
) {
    let opacity = opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 || rect[2] <= 0.0 || rect[3] <= 0.0 {
        return;
    }
    let linear = image.mag_linear;
    if image.width == 0 || image.height == 0 {
        return;
    }
    // The pane's own corner relative to the pivot, and the pivot relative to the
    // pane's box: `J2DPane::makeMatrix` turns the quad about the base position
    // (`J2DPane.cpp:245-257`).
    let origin = [pivot[0] - rect[0], pivot[1] - rect[1]];
    let (sin, cos) = angle.sin_cos();
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    // The quad's corners sit `origin` from the pivot (`J2DPane::makeMatrix`
    // rotates about the base position, `J2DPane.cpp:244-258` GC / `:243` HD),
    // not symmetrically around it.
    for corner in [
        [-origin[0], -origin[1]],
        [rect[2] - origin[0], -origin[1]],
        [rect[2] - origin[0], rect[3] - origin[1]],
        [-origin[0], rect[3] - origin[1]],
    ] {
        let rx = cos * corner[0] + sin * corner[1];
        let ry = -sin * corner[0] + cos * corner[1];
        min_x = min_x.min(pivot[0] + rx);
        max_x = max_x.max(pivot[0] + rx);
        min_y = min_y.min(pivot[1] + ry);
        max_y = max_y.max(pivot[1] + ry);
    }
    let x0 = min_x.floor().max(0.0) as usize;
    let y0 = min_y.floor().max(0.0) as usize;
    let x1 = (max_x.ceil().max(0.0) as usize).min(canvas.width);
    let y1 = (max_y.ceil().max(0.0) as usize).min(canvas.height);
    let span_u = uv[2] - uv[0];
    let span_v = uv[3] - uv[1];
    for y in y0..y1 {
        for x in x0..x1 {
            let dx = x as f32 + 0.5 - pivot[0];
            let dy = y as f32 + 0.5 - pivot[1];
            let local_x = cos * dx + sin * dy;
            let local_y = -sin * dx + cos * dy;
            let u = (local_x + origin[0]) / rect[2];
            let v = (local_y + origin[1]) / rect[3];
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                continue;
            }
            // A tumbled quad puts the texture's s along the pane's height and its
            // t along the pane's width (`J2DPicture::drawFullSet`,
            // `J2DPicture.cpp:327-331`).
            let (s, t) = if tumble {
                (uv[0] + span_u * v, uv[3] - span_v * u)
            } else {
                (uv[0] + span_u * u, uv[1] + span_v * v)
            };
            let texel = if linear {
                sample_linear(image, s, t)
            } else {
                sample_nearest(image, s, t)
            };
            let shade = corner(tint, u, v);
            let tex_alpha = if image.alpha_enabled {
                f32::from(texel[3]) / 255.0
            } else {
                1.0
            };
            // Tinted pictures blend alpha between the black/white colours by the texel
            // (`J2DPicture::setTevMode`, `J2DPicture.cpp:493`); untinted ones pass the
            // texel alpha through.
            let tinted = white != [255, 255, 255, 255]
                || !(black == [0, 0, 0, 0] || black == [0, 0, 0, 255]);
            let base_alpha = if tinted {
                (f32::from(black[3]) + (f32::from(white[3]) - f32::from(black[3])) * tex_alpha)
                    / 255.0
            } else {
                tex_alpha
            };
            let alpha = base_alpha * (shade[3] / 255.0) * opacity;
            if alpha <= 0.0 {
                continue;
            }
            let mut color = [0u8; 4];
            for channel in 0..3 {
                let tex = f32::from(texel[channel]);
                let mix = tex / 255.0;
                let base = f32::from(black[channel])
                    + (f32::from(white[channel]) - f32::from(black[channel])) * mix;
                color[channel] = (base * shade[channel] / 255.0).round().clamp(0.0, 255.0) as u8;
            }
            color[3] = 255;
            canvas.blend(x, y, color, alpha);
        }
    }
}

fn save_live_table(panes: &SavePanes) -> HashMap<&'static str, &Pane> {
    let mut table = HashMap::new();
    for pane in &panes.wipe {
        table.insert(pane.tag, pane);
    }
    table.insert(panes.mask.tag, &panes.mask);
    for pane in &panes.base {
        table.insert(pane.tag, pane);
    }
    table.insert(panes.title.tag, &panes.title);
    table.insert(panes.title_label.tag, &panes.title_label);
    table.insert(panes.cursor.tag, &panes.cursor);
    for pane in panes.yes.iter().chain(panes.no.iter()) {
        table.insert(pane.tag, pane);
    }
    table
}

fn live_table<'a>(panes: &'a FileSelectPanes) -> HashMap<&'static str, &'a Pane> {
    let mut table = HashMap::new();
    visit_all(panes, &mut |pane| {
        table.entry(pane.tag).or_insert(pane);
    });
    table
}

fn visit_all<'a>(panes: &'a FileSelectPanes, visit: &mut impl FnMut(&'a Pane)) {
    let slots = &panes.slots;
    for row in &slots.key {
        for pane in row {
            visit(pane);
        }
    }
    for row in &slots.info {
        for pane in row {
            visit(pane);
        }
    }
    for pane in &slots.record {
        visit(pane);
    }
    for pane in &slots.collect {
        visit(pane);
    }
    for pane in &slots.pearl {
        visit(pane);
    }
    for pane in &slots.pearl_shadow {
        visit(pane);
    }
    visit(&slots.triforce_bar);
    for pane in &slots.shard {
        visit(pane);
    }
    for pane in &slots.heart {
        visit(pane);
    }
    for pane in &slots.heart_shadow {
        visit(pane);
    }
    for pane in &slots.slot_mark {
        visit(pane);
    }
    for pane in &slots.slot_mark_key {
        visit(pane);
    }
    let groups = &panes.groups;
    visit(&groups.title_key);
    visit(&groups.title_label);
    for pane in &groups.title_text {
        visit(pane);
    }
    for pane in &groups.message_key {
        visit(pane);
    }
    visit(&groups.message_text);
    for pane in &groups.record_cursor {
        visit(pane);
    }
    visit(&groups.menu_cursor);
    for pane in &groups.yes_key {
        visit(pane);
    }
    visit(&groups.yes_label);
    visit(&groups.yes_text);
    for pane in &groups.no_key {
        visit(pane);
    }
    visit(&groups.no_label);
    visit(&groups.no_text);
    for pane in &groups.start_key {
        visit(pane);
    }
    visit(&groups.start_label);
    for pane in &groups.copy_key {
        visit(pane);
    }
    for pane in &groups.copy_pic {
        visit(pane);
    }
    visit(&groups.copy_label);
    for pane in &groups.erase_key {
        visit(pane);
    }
    for pane in &groups.erase_pic {
        visit(pane);
    }
    visit(&groups.erase_label);
    for pane in &groups.back_key {
        visit(pane);
    }
    visit(&groups.back_pic);
    visit(&groups.back_label);
    visit(&groups.back_text);
}
