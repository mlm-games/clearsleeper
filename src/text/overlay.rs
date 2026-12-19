use std::fmt::Write;

use bevy_ecs::prelude::{Resource, World};

use super::font::{FontBank, ResFont};
use super::msgbox::{
    HBIND_CENTER, HBIND_LEFT, PaneSetup, PaneState, TextBox, TextPrint, VBIND_TOP,
};
use super::raster::Canvas;
use crate::j2d::{Screen, ScreenPane};
use crate::panes::{Assets, draw_picture_image_tinted};
use crate::sim::msg::{
    MSG_BOX_CLOSING, MSG_BOX_OPENING, MSG_CLOSE_WAIT, MSG_DISPLAYED, MSG_STOP, MSG_TYPING, MsgBox,
};
use crate::text::driver::COLOR_TABLE;

const WHITE: u32 = 0xFFFF_FFFF;
const TALK_WHITE: u32 = 0x1E1E_1ED7;
const TALK_BLACK: u32 = 0x1E1E_4B00;
const TALK_TEXT: [&str; 4] = ["tx02", "tx03", "txt0", "tx01"];
const SELECT_TEXT: [&str; 4] = ["txc2", "tec3", "txc0", "txc1"];

#[derive(Resource, Default)]
struct MessageScreens {
    demo: Option<Assets>,
    talk: Option<Assets>,
    item: Option<Assets>,
    tact: Option<Assets>,
    /// The conducting note layouts, one per melody (`d_msg.cpp:51-62,818`).
    tact_notes: Vec<TactNotes>,
}

struct TactNotes {
    assets: Assets,
    beats: u8,
}

pub struct Overlay {
    pub canvas: Canvas,
    pub live: bool,
}

pub fn active(world: &World) -> bool {
    world.get_resource::<MsgBox>().is_some_and(MsgBox::is_demo)
        || world
            .get_resource::<super::driver::TextDriver>()
            .is_some_and(|driver| driver.live)
}

fn pane_origin(pane: &PaneSetup) -> Option<[f32; 2]> {
    pane.visible.then_some([pane.bounds[0], pane.bounds[1]])
}

fn draw_pane(
    canvas: &mut Canvas,
    fonts: &mut FontBank,
    slot: usize,
    text: &str,
    origin: [f32; 2],
    width: f32,
) {
    if text.is_empty() {
        return;
    }
    let height = 32.0;
    let mut print = TextPrint::default();
    print.private_initiate(fonts, Some(slot), 0.0, 0.0, WHITE, WHITE, 0, WHITE, false);
    print.set_font_size(20.0, 20.0);
    print.locate(0.0, height);
    let layout = print.print_return(
        fonts,
        text.as_bytes(),
        width.max(64.0),
        height,
        0,
        0,
        0.0,
        0.0,
        0xFF,
    );
    if let Some(font) = fonts.get(slot) {
        canvas.draw_layout(&layout, font, origin, 0xFF);
    }
}

pub fn render(world: &mut World, width: usize, height: usize) -> Overlay {
    let mut canvas = Canvas::new(width, height);
    let mut fonts = world.remove_resource::<FontBank>().unwrap_or_default();
    let screens = world.get_resource::<MessageScreens>();
    let msg = world.get_resource::<MsgBox>().filter(|msg| msg.is_demo());
    if let Some(msg) = msg {
        if let Some(assets) = screens.and_then(|screens| screens.demo.as_ref()) {
            let name = world
                .get_resource::<super::driver::TextDriver>()
                .map(|driver| driver.names.player[..driver.names.player_len.min(20)].to_vec())
                .unwrap_or_default();
            draw_demo(&mut canvas, &mut fonts, assets, msg, &name);
        }
    } else if let Some(driver) = world.get_resource::<super::driver::TextDriver>()
        && driver.live
    {
        let one = world
            .get_resource::<super::msgbox1::Msg1Box>()
            .filter(|one| one.alive && driver.phase1 != 0);
        if let Some(one) = one {
            if std::env::var_os("CS_CAMDBG").is_some() {
                use std::sync::atomic::{AtomicBool, Ordering};
                static SHOWN: AtomicBool = AtomicBool::new(false);
                if !SHOWN.swap(true, Ordering::Relaxed) {
                    eprintln!(
                        "[overlay] textbox={} alive={} phase1={} item_assets={}",
                        one.mesg_entry.textbox_type,
                        one.alive,
                        driver.phase1,
                        screens.is_some_and(|screens| screens.item.is_some())
                    );
                    if let Ok(root) = crate::assets::AssetRoot::from_env() {
                        let stage = root.read_archive("files/res/Msg/msgres.arc");
                        eprintln!("[h09] archive={}", stage.is_ok());
                        if let Ok(stage) = stage {
                            let bytes = stage.read("hukidashi_09.blo").map(|b| b.to_vec());
                            eprintln!("[h09] read={:?}", bytes.as_ref().map(Vec::len));
                            if let Ok(bytes) = bytes {
                                let decoded =
                                    crate::archive::yaz0_decode(&bytes, "hukidashi_09.blo");
                                eprintln!("[h09] decoded={:?}", decoded.as_ref().map(Vec::len));
                                if let Ok(decoded) = decoded {
                                    let screen = crate::panes::blo_screen(&decoded, "h09");
                                    eprintln!("[h09] screen={}", screen.is_some());
                                }
                            }
                        }
                    }
                }
            }
            match one.mesg_entry.textbox_type {
                9 => {
                    if let Some(assets) = screens.and_then(|screens| screens.item.as_ref()) {
                        draw_item_box(&mut canvas, &mut fonts, assets, one);
                    }
                }
                // Type 1 is the talk window with item-style value init
                // (`d_mesg.cpp:2396-2401`), so it draws like any talk box.
                0xE => {
                    if let Some(assets) = screens.and_then(|screens| screens.tact.as_ref()) {
                        let notes = screens.map_or(&[][..], |screens| &screens.tact_notes[..]);
                        draw_tact(&mut canvas, &mut fonts, assets, notes, one);
                    }
                }
                5 => {}
                _ => {
                    if let Some(assets) = screens.and_then(|screens| screens.talk.as_ref()) {
                        draw_talk(&mut canvas, &mut fonts, assets, one);
                    }
                }
            }
        }
        draw_msg2(world, &mut canvas, &mut fonts);
    }
    world.insert_resource(fonts);
    let live = canvas.pixels.chunks_exact(4).any(|pixel| pixel[3] > 0);
    Overlay { canvas, live }
}

fn draw_msg2(world: &World, canvas: &mut Canvas, fonts: &mut FontBank) {
    if world.resource::<super::driver::TextDriver>().phase2 == 0 {
        return;
    }
    let Some(screen) = world.get_resource::<super::driver::TextScreen>() else {
        return;
    };
    let Some(two) = world.get_resource::<super::msgbox::Msg2Box>() else {
        return;
    };
    if two.msg_no == 0 || two.output_text.iter().all(String::is_empty) {
        return;
    }
    for index in 0..super::msgbox::MSG2_PANES {
        let Some(origin) = pane_origin(&screen.msg2.text[index]) else {
            continue;
        };
        let text = two.output_text[index].clone();
        let width = screen.msg2.text[index].bounds[2] - screen.msg2.text[index].bounds[0];
        draw_pane(canvas, fonts, 0, &text, origin, width);
    }
}

fn draw_box(
    canvas: &mut Canvas,
    fonts: &mut FontBank,
    text: &mut TextBox,
    string: &[u8],
    bounds: [f32; 4],
    alpha: u8,
) {
    text.set_string(string);
    if alpha == 0 || string.is_empty() || bounds[2] <= bounds[0] || bounds[3] <= bounds[1] {
        return;
    }
    let layout = text.draw_self(fonts, bounds, 0.0, 0.0, alpha);
    if let Some(font) = fonts.get(text.font_slot()) {
        canvas.draw_layout(&layout, font, [bounds[0], bounds[1]], 255);
    }
}

fn picture(
    canvas: &mut Canvas,
    assets: &Assets,
    node: &ScreenPane,
    rect: [f32; 4],
    alpha: f32,
    colors: [u32; 2],
) {
    if alpha <= 0.0 {
        return;
    }
    if let Some(image) = node
        .texture
        .as_ref()
        .and_then(|name| assets.textures.get(name))
    {
        draw_picture_image_tinted(
            canvas,
            image,
            node,
            rect,
            node.rotation,
            alpha,
            unpack(colors[0]),
            unpack(colors[1]),
        );
    }
}

fn talk_picture(
    canvas: &mut Canvas,
    assets: &Assets,
    tag: &str,
    state: &PaneState,
    colors: Option<[u32; 2]>,
) {
    if let Some(node) = assets.screen.find(tag) {
        picture(
            canvas,
            assets,
            node,
            [
                state.pos_top_left[0],
                state.pos_top_left[1],
                state.size[0],
                state.size[1],
            ],
            f32::from(state.now_alpha) / 255.0,
            colors.unwrap_or([node.color_black, node.color_white]),
        );
    }
}

fn draw_talk(
    canvas: &mut Canvas,
    fonts: &mut FontBank,
    assets: &Assets,
    one: &super::msgbox1::Msg1Box,
) {
    // tww d_msg.cpp:309-340,3473-3506; wwhd hd_screen_msg_window_main.cpp.
    talk_picture(
        canvas,
        assets,
        "ms00",
        &one.m049c,
        Some([one.frame_black, one.frame_white]),
    );
    talk_picture(canvas, assets, "yz00", &one.m_pane_arrow, None);
    talk_picture(
        canvas,
        assets,
        "dt00",
        &one.m050c,
        Some([one.color_bc_now, one.color_white_now]),
    );
    for panes in [&one.m0544, &one.m011c] {
        for pane in panes.iter().rev().filter(|pane| pane.is_visible()) {
            let mut text = pane.text.clone();
            let string = text.get_string().to_vec();
            draw_box(
                canvas,
                fonts,
                &mut text,
                &string,
                pane.state.pane.glb_bounds(),
                pane.state.now_alpha,
            );
        }
    }
}

/// The item text box, `dMesg_screenDataItem_c` (`d_mesg.cpp:1878-1904`): the item
/// window's frame, arrow and dot, the item's own icon from `/res/Msg/itemicon.arc`,
/// and the shared text panes.
fn draw_item_box(
    canvas: &mut Canvas,
    fonts: &mut FontBank,
    assets: &Assets,
    one: &super::msgbox1::Msg1Box,
) {
    if std::env::var_os("CS_CAMDBG").is_some() {
        use std::sync::atomic::{AtomicU32, Ordering};
        static SHOWN: AtomicU32 = AtomicU32::new(0);
        let n = SHOWN.fetch_add(1, Ordering::Relaxed);
        if n % 60 == 0 {
            eprintln!(
                "[itembox] n={n} frame_pos={:?} frame_size={:?} frame_alpha={} ms90tex={:?} icon_alpha={} rin_alpha={} lig_alpha={}",
                one.m049c.pos_top_left,
                one.m049c.size,
                one.m049c.now_alpha,
                assets
                    .screen
                    .find("ms90")
                    .and_then(|node| node.texture.as_deref()),
                one.m0624[8].now_alpha,
                one.m0624[9].now_alpha,
                one.m0624[0].now_alpha
            );
        }
    }
    talk_picture(
        canvas,
        assets,
        "ms90",
        &one.m049c,
        Some([one.frame_black, one.frame_white]),
    );
    talk_picture(canvas, assets, "yz90", &one.m_pane_arrow, None);
    talk_picture(
        canvas,
        assets,
        "dt90",
        &one.m050c,
        Some([one.color_bc_now, one.color_white_now]),
    );
    // The ring and light pictures (`d_mesg.cpp:1867-1900`): each pane keeps its BLO
    // texture, the state's placement and the rotation `lightMove`/`ringMove` wrote.
    for i in 0..10 {
        if i == 8 {
            continue;
        }
        let state = &one.m0624[i];
        if state.now_alpha == 0 || state.size[0] <= 0.0 || state.size[1] <= 0.0 {
            continue;
        }
        let Some(node) = assets.screen.find(&item_tag(i)) else {
            continue;
        };
        let Some(image) = node
            .texture
            .as_deref()
            .and_then(|name| assets.texture(name))
        else {
            continue;
        };
        let rot = one.m0624_rot[i];
        crate::panes::draw_picture_image_pivot(
            canvas,
            image,
            node,
            [
                state.pos_top_left[0],
                state.pos_top_left[1],
                state.size[0],
                state.size[1],
            ],
            (rot.angle.rem_euclid(360.0) * (65536.0 / 360.0)) as u16,
            [
                state.pos_top_left[0] + rot.cx,
                state.pos_top_left[1] + rot.cy,
            ],
            f32::from(state.now_alpha) / 255.0,
            [0, 0, 0, 255],
            [255, 255, 255, 255],
        );
    }
    // `d_mesg.cpp:1900-1904`: the item number is the message number past 101, and the
    // pane's size is the message's own (`item_icon_size`). The state carries both the
    // BLO placement and that override, so draw where the item box put it.
    let icon = &one.m0624[8];
    if (101..=356).contains(&one.msg_no)
        && let Some(image) = assets.texture(crate::ui_menu_item::item_icon_texture(
            (one.msg_no - 101) as u8,
        ))
    {
        crate::panes::blit_texture(
            canvas,
            image,
            [
                icon.pos_top_left[0],
                icon.pos_top_left[1],
                icon.size[0],
                icon.size[1],
            ],
            [255, 255, 255, 255],
            f32::from(icon.now_alpha) / 255.0,
        );
    }
    for pane in one.m0544.iter().rev().filter(|pane| pane.is_visible()) {
        let mut text = pane.text.clone();
        let string = text.get_string().to_vec();
        draw_box(
            canvas,
            fonts,
            &mut text,
            &string,
            pane.state.pane.glb_bounds(),
            pane.state.now_alpha,
        );
    }
}

/// The conducting window (`dMsg_screenDataSetTact`, `d_msg.cpp`): the tact frame
/// and the four text panes the box bound from `hukidashi_14.blo`.
fn draw_tact(
    canvas: &mut Canvas,
    fonts: &mut FontBank,
    assets: &Assets,
    notes: &[TactNotes],
    one: &super::msgbox1::Msg1Box,
) {
    let tag = if one.tact_alt_hidden { "m142" } else { "m141" };
    talk_picture(
        canvas,
        assets,
        tag,
        &one.m049c,
        Some([one.frame_black, one.frame_white]),
    );
    for pane in one.m0544.iter().rev().filter(|pane| pane.is_visible()) {
        let mut text = pane.text.clone();
        let string = text.get_string().to_vec();
        draw_box(
            canvas,
            fonts,
            &mut text,
            &string,
            pane.state.pane.glb_bounds(),
            pane.state.now_alpha,
        );
    }
    // The beat notes of the conducting demo (`d_msg.cpp:806-824`): the beat's
    // arrow, note and back panes from the melody's own layout.
    let Some(notes) = one
        .screen2_set
        .then(|| notes.get(usize::from(one.tact_melody)))
        .flatten()
    else {
        return;
    };
    let fade = f32::from(one.m0544[0].state.now_alpha) / 255.0;
    for beat in 0..usize::from(notes.beats) {
        for prefix in ["ar", "wn", "bs"] {
            let tag = format!("{prefix}{:02}", beat + 1);
            draw_note(canvas, notes, &tag, fade);
        }
        if one.tact_melody >= 5 {
            let tag = format!("i0{}{}", beat + 1, 1);
            draw_note(canvas, notes, &tag, fade);
        }
    }
}

fn draw_note(canvas: &mut Canvas, notes: &TactNotes, tag: &str, fade: f32) {
    let Some(node) = notes.assets.screen.find(tag) else {
        return;
    };
    let Some(image) = node
        .texture
        .as_deref()
        .and_then(|name| notes.assets.texture(name))
    else {
        return;
    };
    let opacity = fade * f32::from(node.alpha) / 255.0;
    crate::panes::blit_texture(
        canvas,
        image,
        [node.bounds.x, node.bounds.y, node.bounds.w, node.bounds.h],
        [255, 255, 255, 255],
        opacity,
    );
}

fn draw_demo(
    canvas: &mut Canvas,
    fonts: &mut FontBank,
    assets: &Assets,
    msg: &MsgBox,
    player_name: &[u8],
) {
    if !matches!(msg.textbox_type(), 0 | 9)
        || msg.status() < MSG_BOX_OPENING
        || msg.status() > MSG_BOX_CLOSING
    {
        return;
    }
    let item = msg.textbox_type() == 9;
    let tags = if item {
        ["ms90", "yz90", "ms90", "tx92", "tx90"]
    } else {
        ["ms00", "yz00", "dt00", "tx02", "txt0"]
    };
    let Some(frame) = assets.screen.find(tags[0]) else {
        return;
    };
    // tww d_mesg.cpp:1737-1854 and 1958-2023; WWHD uses a different event window
    // animation in hd_screen_msg_window_event_handlers.cpp:55-77. Use GZLE01's BLO and timing.
    let (frame_y, arrow_y, text_y) = if item {
        (frame.bounds.y + 1.0, 0.0, 0.0)
    } else {
        match msg.screen_position() {
            1 => (21.0, 180.0, 64.0),
            2 => (144.0, 303.0, 184.0),
            _ => (273.0, 432.0, 318.0),
        }
    };
    let time = f32::from(msg.phase_frame());
    let width = frame.bounds.w;
    let (frame_width, opacity) = match msg.status() {
        MSG_BOX_OPENING if item => (
            width
                * if time < 5.0 {
                    0.6 + 0.5 * (time / 5.0).powi(2)
                } else {
                    1.1 - 0.1 * ((time - 5.0) / 3.0).powi(2)
                },
            (time / 5.0).min(1.0).powi(2),
        ),
        MSG_BOX_OPENING => (
            if time < 10.0 {
                100.0 + (width - 100.0) * (time / 10.0).powi(2)
            } else {
                width + (580.0 - width) * ((time - 10.0) * std::f32::consts::TAU / 6.0).sin()
            },
            (time / 13.0).powi(2),
        ),
        MSG_BOX_CLOSING => (
            width + (620.0 - width) * (time / 10.0).powi(2),
            1.0 - (time / 10.0).powi(2),
        ),
        _ => (width, 1.0),
    };
    let frame_height = frame.bounds.h * frame_width / width;
    picture(
        canvas,
        assets,
        frame,
        [
            frame.bounds.x + (width - frame_width) / 2.0,
            frame_y + (frame.bounds.h - frame_height) / 2.0,
            frame_width,
            frame_height,
        ],
        opacity * f32::from(frame.alpha) / 255.0,
        if item {
            [frame.color_black, frame.color_white]
        } else {
            [TALK_BLACK, TALK_WHITE]
        },
    );
    if !(MSG_TYPING..MSG_BOX_CLOSING).contains(&msg.status()) {
        return;
    }
    if let Some(indicator) = match msg.status() {
        MSG_STOP => assets.screen.find(tags[1]),
        MSG_DISPLAYED | MSG_CLOSE_WAIT => assets.screen.find(tags[2]),
        _ => None,
    } {
        let y = if item {
            indicator.bounds.y + 1.0
        } else {
            arrow_y
        };
        let mut rect = [
            indicator.bounds.x,
            y,
            indicator.bounds.w,
            indicator.bounds.h,
        ];
        let mut colors = [indicator.color_black, indicator.color_white];
        let alpha = demo_indicator(
            msg.status(),
            msg.phase_frame(),
            indicator,
            &mut rect,
            &mut colors,
        );
        picture(canvas, assets, indicator, rect, alpha, colors);
    }
    let (ink, shadow, lines) = demo_text(msg, player_name);
    for (tag, string, y_offset) in [(tags[4], &shadow, 2.0), (tags[3], &ink, 0.0)] {
        let Some(node) = assets.screen.find(tag) else {
            continue;
        };
        let y = if item {
            node.bounds.y - 5.0
        } else {
            text_y + y_offset
        };
        let mut text = TextBox::default();
        text.initiate(
            fonts,
            Some(super::driver::MAIN_FONT),
            string,
            if msg.text_alignment() == 3 {
                HBIND_CENTER
            } else {
                HBIND_LEFT
            },
            VBIND_TOP,
        );
        let size = msg.font_scale() as f32;
        text.set_font_size(size, size);
        text.set_line_space(30.0);
        text.shift_set(0.0, 15.0 * f32::from(4 - lines));
        draw_box(
            canvas,
            fonts,
            &mut text,
            string,
            [node.bounds.x, y, node.bounds.right(), y + node.bounds.h],
            node.alpha,
        );
    }
}

fn demo_indicator(
    status: u8,
    frame: u16,
    node: &ScreenPane,
    rect: &mut [f32; 4],
    colors: &mut [u32; 2],
) -> f32 {
    // tww d_mesg.cpp:1572-1669; WWHD's continuation indicator is animated by its event window.
    let alpha = f32::from(node.alpha) / 255.0;
    if frame <= 10 {
        return alpha * (f32::from(frame) / 10.0).powi(2);
    }
    if status == MSG_DISPLAYED || status == MSG_CLOSE_WAIT {
        let t = (frame - 10) % 60;
        let pulse = (f32::from(t.min(60 - t)) / 30.0).powi(2);
        for (color, target) in colors
            .iter_mut()
            .zip([[150u8, 150, 150], [255u8, 255, 220]])
        {
            let mut rgba = color.to_be_bytes();
            for (value, end) in rgba.iter_mut().zip(target.into_iter()) {
                *value = (f32::from(*value) + (f32::from(end) - f32::from(*value)) * pulse) as u8;
            }
            *color = u32::from_be_bytes(rgba);
        }
        return alpha + (1.0 - alpha) * pulse;
    }
    let t = (frame - 10) % 77;
    let steps = [60, 67, 71, 74, 76];
    let scales = [[1.0, 1.0], [1.3, 0.3], [0.8, 1.1], [1.2, 0.8], [1.0, 1.0]];
    for i in 1..steps.len() {
        if (steps[i - 1] + 1..=steps[i]).contains(&t) {
            let pulse = (f32::from(t - steps[i - 1]) / f32::from(steps[i] - steps[i - 1])).powi(2);
            let w = rect[2] * (scales[i - 1][0] + (scales[i][0] - scales[i - 1][0]) * pulse);
            let h = rect[3] * (scales[i - 1][1] + (scales[i][1] - scales[i - 1][1]) * pulse);
            *rect = [rect[0] + (rect[2] - w) / 2.0, rect[1] + rect[3] - h, w, h];
            break;
        }
    }
    alpha
}

fn demo_text(msg: &MsgBox, player_name: &[u8]) -> (Vec<u8>, Vec<u8>, u16) {
    // tww d_mesg.cpp:213-272,917-993,1509-1547; wwhd d_mesg_state.cpp::expandTagged.
    const COLORS: [u32; 9] = [
        0xFFFF_FFFF,
        0xFF5A_5AFF,
        0x78FF_78FF,
        0x7878_FFFF,
        0xFFFF_32FF,
        0x82FF_FFFF,
        0xDC6E_FFFF,
        0xA0A0_A0FF,
        0xFF82_00FF,
    ];
    let (page, visible, limit) = msg.page();
    let mut ink_string = String::new();
    let mut shadow_string = String::from("\u{1b}CC[000000ff]");
    let mut lines = 1;
    let mut at = 0;
    while let Some(&byte) = page.get(at) {
        if byte == 0 {
            break;
        }
        if byte == b'\n' {
            if lines == limit || page.get(at + 1) == Some(&0) {
                break;
            }
            lines += 1;
        }
        if byte == 0x1A {
            let len = usize::from(page.get(at + 1).copied().unwrap_or(0));
            let Some(tag) = page.get(at..at + len).filter(|tag| tag.len() >= 5) else {
                break;
            };
            if at < visible {
                match tag {
                    [0x1A, 5, 0, 0, 0, ..] => {
                        ink_string.push_str(&String::from_utf8_lossy(player_name));
                        shadow_string.push_str(&String::from_utf8_lossy(player_name));
                    }
                    [0x1A, 6, 0xFF, 0, 0, color, ..] => {
                        if let Some(color) = COLORS.get(*color as usize) {
                            let _ = write!(ink_string, "\u{1b}CC[{color:08x}]");
                        }
                    }
                    [0x1A, 7, 0xFF, 0, 1 | 6, hi, lo, ..] => {
                        let size = (u32::from(u16::from_be_bytes([*hi, *lo])) * 23 + 50) / 100;
                        let _ = write!(ink_string, "\u{1b}FX[{size}]\u{1b}FY[{size}]");
                        let _ = write!(shadow_string, "\u{1b}FX[{size}]\u{1b}FY[{size}]");
                    }
                    _ => {}
                }
            }
            at += len;
            continue;
        }
        if at < visible {
            ink_string.push(char::from(byte));
            shadow_string.push(char::from(byte));
        }
        at += 1;
    }
    (
        ink_string.into_bytes(),
        shadow_string.into_bytes(),
        lines.min(4),
    )
}

fn unpack(rgba: u32) -> [u8; 4] {
    rgba.to_be_bytes()
}

pub fn fallback_font() -> ResFont {
    ResFont::from_bytes(super::fontdata::ASCENT_FIX12)
}

pub fn table_name() -> &'static str {
    COLOR_TABLE
}

pub fn bind_message_screens(world: &mut bevy_ecs::prelude::World) {
    use crate::assets::AssetRoot;

    let Ok(root) = AssetRoot::from_env() else {
        return;
    };
    // tww d_mesg.cpp:1693-1704 and d_msg.cpp:309-337; wwhd hd_screen_msg_window_event.cpp
    // and hd_screen_msg_window_main.cpp use separate event and regular windows as well.
    let demo = Assets::load_from(
        &root,
        "files/res/Msg/dmsgres.arc",
        None,
        "hukidashi_d00.blo",
    );
    let talk = Assets::load_from(&root, "files/res/Msg/msgres.arc", None, "hukidashi_00.blo");
    let tact = Assets::load_from(&root, "files/res/Msg/msgres.arc", None, "hukidashi_14.blo");
    // `mLayout`/`mBeatNum` (`d_msg.cpp:51-62`): one layout per melody.
    const TACT_LAYOUTS: [(&str, u8); 8] = [
        ("hukidashi_14_1.blo", 3),
        ("hukidashi_14_1.blo", 4),
        ("hukidashi_14_3.blo", 4),
        ("hukidashi_14_5.blo", 6),
        ("hukidashi_14_6.blo", 6),
        ("hukidashi_14_6.blo", 3),
        ("hukidashi_14_0_1.blo", 3),
        ("hukidashi_14_0_2.blo", 4),
    ];
    let tact_notes: Vec<TactNotes> = TACT_LAYOUTS
        .iter()
        .filter_map(|(label, beats)| {
            Some(TactNotes {
                assets: Assets::load_from(&root, "files/res/Msg/msgres.arc", None, label)?,
                beats: *beats,
            })
        })
        .collect();
    let item = Assets::load_from(&root, "files/res/Msg/msgres.arc", None, "hukidashi_09.blo").map(
        |mut assets| {
            // `d_mesg.cpp:1902-1903` reads the item icon from the mounted
            // `/res/Msg/itemicon.arc` (`d_s_logo.cpp:890`).
            assets.load_texture_archive(&root, "files/res/Msg/itemicon.arc");
            assets
        },
    );
    if std::env::var_os("CS_CAMDBG").is_some() {
        eprintln!(
            "[bindmsg] demo={} talk={} item={}",
            demo.is_some(),
            talk.is_some(),
            item.is_some()
        );
    }
    {
        let mut driver = world.get_resource_or_insert_with(super::driver::TextDriver::default);
        let talk = talk.as_ref();
        // tww d_meter.cpp:374-414; the port's generic `MsgHio` default is not the
        // message window's HIO, so Grandma's text would otherwise be 1px tall.
        if let Some(talk) = talk {
            let screen = &talk.screen;
            let hio = &mut driver.msg1_hio;
            hio.field_0x5 = 0x1E1E_1ED7;
            hio.field_0x9 = 0x1E1E_4B00;
            hio.field_0x58 = 0x1D;
            hio.field_0x5a = 0;
            hio.field_0x5c = 0;
            hio.field_0x5e = 0x1E;
            hio.field_0x60 = 0x0D;
            hio.field_0x62 = 0;
            hio.field_0x66 = 0;
            hio.field_0x68 = 0x0F;
            hio.field_0x6e = 0xF0;
            hio.field_0x70 = 0x17;
            driver.screen.msg1 = super::msgbox1::Msg1Screen {
                frame: pane_setup(screen, "ms00"),
                dot: pane_setup(screen, "dt00"),
                arrow: pane_setup(screen, "yz00"),
                text: TALK_TEXT.map(|tag| pane_setup(screen, tag)),
                select: SELECT_TEXT.map(|tag| pane_setup(screen, tag)),
                cursor1: pane_setup(screen, "cur1"),
                cursor2: pane_setup(screen, "cur2"),
                sub_frame: std::array::from_fn(|i| pane_setup(screen, &format!("mc{i:02}"))),
                dot_black: screen.find("dt00").map_or(0, |pane| pane.color_black),
                dot_white: screen.find("dt00").map_or(WHITE, |pane| pane.color_white),
                text_binding_h: HBIND_LEFT,
                text_binding_v: VBIND_TOP,
                ..driver.screen.msg1
            };
        }
        if let Some(tact) = &tact {
            let screen = &tact.screen;
            // `dMsg_screenDataSetTact`: the two frames by message range, and the
            // text panes that go with each.
            let mut msg1 = driver.screen.msg1;
            msg1.tact_frame = pane_setup(screen, "m142");
            msg1.tact_text = ["t142", "r142", "k142", "b142"].map(|tag| pane_setup(screen, tag));
            msg1.tact_frame_alt = pane_setup(screen, "m141");
            msg1.tact_text_alt =
                ["t141", "r141", "k141", "b141"].map(|tag| pane_setup(screen, tag));
            driver.screen.msg1 = msg1;
        }
        if let Some(item) = &item {
            let screen = &item.screen;
            driver.screen.msg1_item = super::msgbox1::Msg1Screen {
                frame: pane_setup(screen, "ms90"),
                dot: pane_setup(screen, "dt90"),
                arrow: pane_setup(screen, "yz90"),
                text: ["tx92", "tx93", "tx90", "tx91"].map(|tag| pane_setup(screen, tag)),
                item: std::array::from_fn(|i| pane_setup(screen, &item_tag(i))),
                dot_black: screen.find("dt90").map_or(0, |pane| pane.color_black),
                dot_white: screen.find("dt90").map_or(WHITE, |pane| pane.color_white),
                text_binding_h: HBIND_LEFT,
                text_binding_v: VBIND_TOP,
                ..driver.screen.msg1_item
            };
        }
    }
    // The sim reads the note panes through this resource; the shell owns the BLOs.
    let mut layouts = super::msgbox1::TactLayouts::default();
    for (index, notes) in tact_notes.iter().enumerate() {
        let screen = &notes.assets.screen;
        layouts.layouts[index] = super::msgbox1::TactLayout {
            ar: std::array::from_fn(|i| pane_setup(screen, &format!("ar{:02}", i + 1))),
            wn: std::array::from_fn(|i| pane_setup(screen, &format!("wn{:02}", i + 1))),
            bs: std::array::from_fn(|i| pane_setup(screen, &format!("bs{:02}", i + 1))),
            i0: std::array::from_fn(|i| pane_setup(screen, &format!("i0{}{}", i + 1, 1))),
        };
    }
    world.insert_resource(layouts);
    world.insert_resource(MessageScreens {
        demo,
        talk,
        item,
        tact,
        tact_notes,
    });
}

/// The item window's ten picture panes in `dMesg_screenDataItem_c`'s order
/// (`d_mesg.cpp:1878-1884`): `lig1..8`, then `item`, then `rin1`.
fn item_tag(i: usize) -> String {
    match i {
        0..=7 => format!("lig{}", i + 1),
        8 => "item".to_string(),
        _ => "rin1".to_string(),
    }
}

fn pane_setup(screen: &Screen, tag: &str) -> Option<PaneSetup> {
    let pane = screen.find(tag)?;
    let b = pane.bounds;
    Some(PaneSetup {
        bounds: [b.x, b.y, b.right(), b.bottom()],
        alpha: pane.alpha,
        visible: pane.visible,
    })
}
