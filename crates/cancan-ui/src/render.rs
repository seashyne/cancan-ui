use crate::element::{Element, NodeKind};
use crate::event::{ChangeValue, UiEvent};
use crate::style::{Align as UiAlign, Color, Justify as UiJustify, Style};
use eframe::egui::{
    self, Align as EguiAlign, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Vec2,
};

pub fn to_color32(color: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Vertical,
    Horizontal,
}

/// Draw an element tree into an egui `Ui` and collect interaction events.
///
/// The tree is not mutated except for widget-local values (for example the
/// text buffer of a `TextInput`). Events are returned so the caller can route
/// them to handlers or forward them to a Mellow script.
pub fn render_element(ui: &mut egui::Ui, element: &mut Element, events: &mut Vec<UiEvent>) {
    if let Some(id) = element.id.clone() {
        ui.push_id(id, |ui| render_node(ui, element, events));
    } else {
        render_node(ui, element, events);
    }
}

fn render_node(ui: &mut egui::Ui, element: &mut Element, events: &mut Vec<UiEvent>) {
    // Clone the kind so arms can still borrow `element` mutably for widgets.
    let kind = element.kind.clone();
    match &kind {
        NodeKind::Screen { .. } => {
            render_container(ui, element, events, Direction::Vertical, true, false)
        }
        NodeKind::Column => render_container(ui, element, events, Direction::Vertical, false, false),
        NodeKind::Row => render_container(ui, element, events, Direction::Horizontal, false, false),
        NodeKind::Panel => render_container(ui, element, events, Direction::Vertical, false, true),
        NodeKind::Text { text } => render_text(ui, text, &element.style),
        NodeKind::Button { label } => render_button(
            ui,
            element.id.as_deref(),
            label,
            &element.style,
            events,
        ),
        NodeKind::TextInput { placeholder, .. } => {
            if let NodeKind::TextInput { value, .. } = &mut element.kind {
                render_text_input(
                    ui,
                    element.id.as_deref(),
                    value,
                    placeholder,
                    &element.style,
                    events,
                );
            }
        }
        NodeKind::Checkbox { label, .. } => {
            if let NodeKind::Checkbox { checked, .. } = &mut element.kind {
                render_checkbox(ui, element.id.as_deref(), label, checked, &element.style, events);
            }
        }
        NodeKind::Slider { min, max, .. } => {
            if let NodeKind::Slider { value, .. } = &mut element.kind {
                render_slider(ui, element.id.as_deref(), value, *min, *max, &element.style, events);
            }
        }
        NodeKind::ProgressBar { value } => render_progress(ui, *value, &element.style),
        NodeKind::Spacer { size } => ui.add_space(size.max(0.0)),
        NodeKind::Divider => {
            ui.separator();
        }
    }
}

fn render_container(
    ui: &mut egui::Ui,
    element: &mut Element,
    events: &mut Vec<UiEvent>,
    dir: Direction,
    is_screen: bool,
    is_panel: bool,
) {
    let style = element.style.clone();
    let parent_horizontal = ui.layout().main_dir() == egui::Direction::LeftToRight;

    let default_padding = if is_screen { 16.0 } else if is_panel { 12.0 } else { 0.0 };
    let default_gap = if is_screen { 12.0 } else { 8.0 };
    let padding = style.padding.unwrap_or(default_padding).max(0.0);
    let pad_x = style.padding_x.unwrap_or(padding).max(0.0);
    let pad_y = style.padding_y.unwrap_or(padding).max(0.0);
    let gap = style.gap.unwrap_or(default_gap).max(0.0);

    let avail = ui.available_size();
    let max_w = style.width.unwrap_or_else(|| avail.x.max(0.0));
    let fills_height = style.grow == Some(true) || is_screen;
    let max_h = style
        .height
        .unwrap_or_else(|| if fills_height { avail.y.max(0.0) } else { 0.0 });

    let fill_inner_w = if let Some(width) = style.width {
        Some((width - 2.0 * pad_x).max(0.0))
    } else if !parent_horizontal {
        Some((avail.x - 2.0 * pad_x).max(0.0))
    } else {
        None
    };
    let fill_inner_h = if let Some(height) = style.height {
        Some((height - 2.0 * pad_y).max(0.0))
    } else if fills_height {
        Some((avail.y - 2.0 * pad_y).max(0.0))
    } else {
        None
    };

    let mut frame = egui::Frame::new().inner_margin(Margin {
        left: pad_x.round() as i8,
        right: pad_x.round() as i8,
        top: pad_y.round() as i8,
        bottom: pad_y.round() as i8,
    });

    let default_bg = is_panel.then(|| Color::rgb(0xff, 0xff, 0xff));
    if let Some(bg) = style.background.or(default_bg) {
        frame = frame.fill(to_color32(bg));
    }
    let border_width = style
        .border_width
        .unwrap_or(if is_panel { 1.0 } else { 0.0 });
    if border_width > 0.0 {
        let border_color = style
            .border
            .or_else(|| is_panel.then(|| Color::rgb(0xd9, 0xde, 0xe7)))
            .unwrap_or(Color::rgb(0xd0, 0xd5, 0xdd));
        frame = frame.stroke(Stroke::new(border_width, to_color32(border_color)));
    }
    let radius = style.radius.unwrap_or(if is_panel { 8.0 } else { 0.0 });
    if radius > 0.0 {
        frame = frame.corner_radius(CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8));
    }

    let cross_align = match style.align.unwrap_or(if dir == Direction::Horizontal {
        UiAlign::Center
    } else {
        UiAlign::Start
    }) {
        UiAlign::Start => EguiAlign::Min,
        UiAlign::Center => EguiAlign::Center,
        UiAlign::End => EguiAlign::Max,
    };
    let mut layout = match dir {
        Direction::Vertical => Layout::top_down(cross_align),
        Direction::Horizontal => Layout::left_to_right(cross_align),
    };
    layout = match style.justify.unwrap_or(UiJustify::Start) {
        UiJustify::Start => layout,
        UiJustify::Center => layout.with_main_align(EguiAlign::Center),
        UiJustify::End => layout.with_main_align(EguiAlign::Max),
        UiJustify::SpaceBetween => layout.with_main_justify(true),
    };

    let children = &mut element.children;
    ui.allocate_ui_with_layout(
        Vec2::new(max_w, max_h),
        Layout::top_down(EguiAlign::Min),
        |ui| {
            frame.show(ui, |ui| {
                if let Some(width) = fill_inner_w {
                    ui.set_min_width(width);
                }
                if let Some(height) = fill_inner_h {
                    ui.set_min_height(height);
                }
                ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                ui.with_layout(layout, |ui| {
                    for child in children.iter_mut() {
                        render_child(ui, child, events, dir);
                    }
                });
            });
        },
    );
}

fn render_child(ui: &mut egui::Ui, child: &mut Element, events: &mut Vec<UiEvent>, dir: Direction) {
    if child.style.grow != Some(true) {
        render_element(ui, child, events);
        return;
    }
    let avail = ui.available_size();
    let size = match dir {
        Direction::Vertical => Vec2::new(avail.x.max(0.0), avail.y.max(0.0)),
        Direction::Horizontal => Vec2::new(
            avail.x.max(0.0),
            child.style.height.unwrap_or(avail.y.max(0.0)),
        ),
    };
    let layout = match dir {
        Direction::Vertical => Layout::top_down(EguiAlign::Min),
        Direction::Horizontal => Layout::left_to_right(EguiAlign::Center),
    };
    ui.allocate_ui_with_layout(size, layout, |ui| {
        render_element(ui, child, events);
    });
}

fn rich_text(content: &str, style: &Style, default_size: f32) -> RichText {
    let mut rich = RichText::new(content).size(style.font_size.unwrap_or(default_size));
    if style.bold == Some(true) {
        rich = rich.strong();
    }
    if let Some(color) = style.foreground {
        rich = rich.color(to_color32(color));
    }
    rich
}

fn render_text(ui: &mut egui::Ui, content: &str, style: &Style) {
    let rich = rich_text(content, style, 15.0);
    let align = match style.align {
        Some(UiAlign::Center) => Some(EguiAlign::Center),
        Some(UiAlign::End) => Some(EguiAlign::Max),
        _ => None,
    };
    if style.width.is_some() || align.is_some() {
        let width = style
            .width
            .unwrap_or_else(|| ui.available_width().max(0.0))
            .max(0.0);
        let layout = Layout::top_down(align.unwrap_or(EguiAlign::Min));
        ui.allocate_ui_with_layout(Vec2::new(width, 0.0), layout, |ui| {
            ui.add(egui::Label::new(rich).wrap());
        });
    } else {
        ui.add(egui::Label::new(rich).wrap());
    }
}

fn render_button(
    ui: &mut egui::Ui,
    id: Option<&str>,
    label: &str,
    style: &Style,
    events: &mut Vec<UiEvent>,
) {
    let rich = rich_text(label, style, 15.0);
    let mut button = egui::Button::new(rich);
    if let Some(background) = style.background {
        button = button.fill(to_color32(background));
    }
    if let Some(radius) = style.radius {
        button = button.corner_radius(CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8));
    }
    button = button.min_size(Vec2::new(style.width.unwrap_or(0.0), style.height.unwrap_or(34.0)));
    let response = ui.add(button);
    if response.clicked() {
        if let Some(id) = id {
            events.push(UiEvent::Click { id: id.to_string() });
        }
    }
}

fn render_text_input(
    ui: &mut egui::Ui,
    id: Option<&str>,
    value: &mut String,
    placeholder: &str,
    style: &Style,
    events: &mut Vec<UiEvent>,
) {
    let in_row = ui.layout().main_dir() == egui::Direction::LeftToRight;
    let desired_width = style.width.unwrap_or_else(|| {
        if in_row {
            200.0
        } else {
            ui.available_width().max(160.0)
        }
    });
    let mut edit = egui::TextEdit::singleline(value)
        .desired_width(desired_width)
        .hint_text(placeholder.to_string());
    if let Some(font_size) = style.font_size {
        edit = edit.font(egui::FontId::proportional(font_size));
    }
    let response = ui.add(edit);
    if response.changed() {
        if let Some(id) = id {
            events.push(UiEvent::Change {
                id: id.to_string(),
                value: ChangeValue::Text(value.clone()),
            });
        }
    }
}

fn render_checkbox(
    ui: &mut egui::Ui,
    id: Option<&str>,
    label: &str,
    checked: &mut bool,
    style: &Style,
    events: &mut Vec<UiEvent>,
) {
    let rich = rich_text(label, style, 15.0);
    let response = ui.add(egui::Checkbox::new(checked, rich));
    if response.changed() {
        if let Some(id) = id {
            events.push(UiEvent::Change {
                id: id.to_string(),
                value: ChangeValue::Bool(*checked),
            });
        }
    }
}

fn render_slider(
    ui: &mut egui::Ui,
    id: Option<&str>,
    value: &mut f64,
    min: f64,
    max: f64,
    style: &Style,
    events: &mut Vec<UiEvent>,
) {
    if let Some(width) = style.width {
        ui.spacing_mut().slider_width = width.max(60.0);
    }
    let response = ui.add(egui::Slider::new(value, min..=max));
    if response.changed() {
        if let Some(id) = id {
            events.push(UiEvent::Change {
                id: id.to_string(),
                value: ChangeValue::Number(*value),
            });
        }
    }
}

fn render_progress(ui: &mut egui::Ui, value: f64, style: &Style) {
    let fraction = (value / 100.0).clamp(0.0, 1.0) as f32;
    let width = style
        .width
        .unwrap_or_else(|| ui.available_width().max(80.0))
        .max(1.0);
    let height = style.height.unwrap_or(22.0).max(8.0);
    let (rect, _response) =
        ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let radius = style.radius.unwrap_or(height / 2.0).clamp(0.0, height / 2.0);
    let corner = CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8);
    let track = style
        .background
        .map(to_color32)
        .unwrap_or_else(|| Color32::from_rgb(0xe2, 0xe8, 0xf0));
    ui.painter().rect_filled(rect, corner, track);
    let fill_color = style
        .foreground
        .map(to_color32)
        .unwrap_or_else(|| Color32::from_rgb(0x3b, 0x82, 0xf6));
    if fraction > 0.0 {
        let fill_width = (width * fraction).clamp(height.min(width), width);
        let fill_rect = egui::Rect::from_min_size(rect.min, Vec2::new(fill_width, height));
        ui.painter().rect_filled(fill_rect, corner, fill_color);
    }
    let label = format!("{}%", (fraction * 100.0).round() as i32);
    let text_color = if fraction >= 0.5 {
        Color32::from_rgb(0xff, 0xff, 0xff)
    } else {
        Color32::from_rgb(0x33, 0x41, 0x55)
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(12.0),
        text_color,
    );
}
