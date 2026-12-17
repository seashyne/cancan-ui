use crate::ctx::Ctx;
use crate::element::Element;
use crate::event::UiEvent;
use crate::render::render_element;
use eframe::egui;

/// Window configuration for [`run_desktop`].
#[derive(Debug, Clone)]
pub struct DesktopOptions {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

impl DesktopOptions {
    pub fn new(title: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            title: title.into(),
            width,
            height,
        }
    }
}

impl Default for DesktopOptions {
    fn default() -> Self {
        Self {
            title: "Cancan UI".to_string(),
            width: 640,
            height: 480,
        }
    }
}

/// Background fill used behind the root screen.
pub const PANEL_FILL: egui::Color32 = egui::Color32::from_rgb(0xf4, 0xf6, 0xfa);

/// Apply the default Cancan UI look to an egui context.
pub fn configure_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = PANEL_FILL;
    visuals.window_fill = egui::Color32::from_rgb(0xff, 0xff, 0xff);
    visuals.extreme_bg_color = egui::Color32::from_rgb(0xf1, 0xf5, 0xf9);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);
    // Buttons use `weak_bg_fill`, while the slider rail and handle use `bg_fill`.
    visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(0xff, 0xff, 0xff);
    visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(0xea, 0xf2, 0xff);
    visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(0xdb, 0xea, 0xfe);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(0xe2, 0xe8, 0xf0);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0xdb, 0xea, 0xfe);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0xdb, 0xea, 0xfe);
    visuals.widgets.inactive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(0xd0, 0xd5, 0xdd));
    visuals.widgets.hovered.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(0x3b, 0x82, 0xf6));
    visuals.widgets.inactive.fg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(0x33, 0x41, 0x55));
    visuals.slider_trailing_fill = true;
    visuals.selection.bg_fill = egui::Color32::from_rgb(0x3b, 0x82, 0xf6);
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
    });
}

/// Open a native desktop window and run the declarative app function.
///
/// `build` is called every frame with the state [`Ctx`]; the returned
/// [`Element`] tree is drawn with egui and widget events are dispatched back
/// to the tree's handlers. This function blocks until the window closes.
///
/// Requires a graphical display (X11/Wayland on Linux, a desktop session on
/// macOS/Windows). Without one it returns an error; use [`crate::Harness`]
/// for display-free tests.
pub fn run_desktop<F>(options: DesktopOptions, build: F) -> Result<(), String>
where
    F: FnMut(&mut Ctx) -> Element + 'static,
{
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([options.width as f32, options.height as f32])
        .with_min_inner_size([320.0, 240.0])
        .with_title(options.title.clone());
    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        &options.title,
        native_options,
        Box::new(move |cc| {
            configure_style(&cc.egui_ctx);
            Ok(Box::new(DesktopApp::new(build)))
        }),
    )
    .map_err(|err| format!("failed to run desktop window: {err}"))
}

struct DesktopApp<F> {
    build: F,
    ctx: Ctx,
}

impl<F> DesktopApp<F> {
    fn new(build: F) -> Self {
        Self {
            build,
            ctx: Ctx::new(),
        }
    }
}

impl<F> eframe::App for DesktopApp<F>
where
    F: FnMut(&mut Ctx) -> Element + 'static,
{
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut tree = (self.build)(&mut self.ctx);
        let mut events: Vec<UiEvent> = Vec::new();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(PANEL_FILL))
            .show(ui, |ui| {
                render_element(ui, &mut tree, &mut events);
            });
        for event in &events {
            tree.dispatch(&mut self.ctx, event);
        }
        if self.ctx.is_dirty() {
            self.ctx.clear_dirty();
            ui.ctx().request_repaint();
        }
    }
}
