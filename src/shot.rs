use crate::menus;
use repose_core::RenderContext;
use repose_render_wgpu::apply_render_commands;
use repose_render_wgpu::offscreen::OffscreenRenderer;
use repose_ui::{Interactions, TextFieldState, layout_and_paint};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

pub const W: u32 = 640;
pub const H: u32 = 480;

/// Renders a settled file select through the same path the game uses -
/// `file_select_view` -> `layout_and_paint` -> offscreen WGPU - and returns
/// tightly packed RGBA8. Only the window is missing.
pub fn file_select_rgba(frames: u32) -> anyhow::Result<Vec<u8>> {
    let mut menu = menus::Menu::default();
    menu.open_file_select();

    let mut settled = 0;
    while settled < frames {
        menu.tick_file_select();
        settled += 1;
    }

    let ctx = RenderContext::new();
    let view = menus::file_select_view(&menu, &ctx);
    let states: HashMap<u64, Rc<RefCell<TextFieldState>>> = HashMap::new();
    let (scene, _, _) = layout_and_paint(&view, (W, H), &states, &Interactions::default(), None);

    let mut gpu = OffscreenRenderer::new_blocking(W, H, 1)?;
    apply_render_commands(gpu.renderer_mut(), ctx.drain()).log_failures();
    gpu.render_rgba(&scene, Some([0.0, 0.0, 0.0, 1.0]))
}

/// One offscreen target kept across frames. Adapter creation is the expensive
/// part of the render, so a capture run reuses the same renderer for every
/// retrace instead of building one per frame.
pub struct Shot {
    gpu: OffscreenRenderer,
    width: u32,
    height: u32,
}

impl Shot {
    pub fn new(width: u32, height: u32) -> anyhow::Result<Self> {
        Ok(Self {
            gpu: OffscreenRenderer::new_blocking(width, height, 1)?,
            width,
            height,
        })
    }

    /// Renders the app's current view through `root_view` and the same
    /// offscreen path the file-select shot uses, returning tightly packed
    /// RGBA8.
    pub fn app_rgba(
        &mut self,
        app: &crate::App,
        sched: &mut repose_core::runtime::Scheduler,
        ctx: &RenderContext,
    ) -> anyhow::Result<Vec<u8>> {
        let view = crate::root_view(app, sched, ctx);
        let states: HashMap<u64, Rc<RefCell<TextFieldState>>> = HashMap::new();
        let (scene, _, _) = layout_and_paint(
            &view,
            (self.width, self.height),
            &states,
            &Interactions::default(),
            None,
        );
        apply_render_commands(self.gpu.renderer_mut(), ctx.drain()).log_failures();
        self.gpu.render_rgba(&scene, Some([0.0, 0.0, 0.0, 1.0]))
    }
}

/// Writes tightly packed RGBA8 as a binary PPM (P6): the format BlueWake's
/// frame capture writes, so one compare tool reads both sides.
pub fn write_ppm(path: &Path, width: u32, height: u32, rgba: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    write!(file, "P6\n{width} {height}\n255\n")?;
    for pixel in rgba.chunks_exact(4) {
        file.write_all(&pixel[..3])?;
    }
    file.flush()
}
