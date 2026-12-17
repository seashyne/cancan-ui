use cancan_ui::desktop::configure_style;
use cancan_ui::prelude::*;
use cancan_ui::render::render_element;
use cancan_ui::{element_from_json, UiTree};
use eframe::egui;
use serde_json::json;

fn all_widgets_tree() -> Element {
    screen([
        column([text("in column")]).gap(4.0),
        row([text("in row")]).gap(6.0),
        panel([
            text("Profile").bold(true),
            text_input("name", "Mali").placeholder("Your name"),
            checkbox("agree", "I agree", true),
            slider("volume", 25.0, 0.0, 100.0),
            progress(60.0),
        ])
        .padding(10.0)
        .radius(12.0),
        button("inc", "+1"),
        spacer(12.0),
        divider(),
        text("Hello")
            .font_size(18.0)
            .bold(true)
            .foreground(Color::rgb(0x1f, 0x29, 0x37)),
    ])
    .padding(20.0)
}

fn run_frame(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    build: impl FnMut() -> Element,
    collected: &mut Vec<UiEvent>,
) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(480.0, 320.0),
        )),
        events,
        ..Default::default()
    };
    let mut build = build;
    let mut output = ctx.run_ui(input, |ui| {
        let mut tree = build();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(cancan_ui::desktop::PANEL_FILL))
            .show(ui, |ui| {
                render_element(ui, &mut tree, collected);
            });
    });
    output.textures_delta.clear();
}

fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

#[test]
fn every_widget_builds_expected_tree() {
    let harness = Harness::new(|_| all_widgets_tree());
    let tree = harness.tree();

    assert_eq!(tree.kind, "screen");
    assert_eq!(tree.style.padding, Some(20.0));
    assert_eq!(tree.children.len(), 7);

    let column = &tree.children[0];
    assert_eq!(column.kind, "column");
    assert_eq!(column.style.gap, Some(4.0));
    assert_eq!(column.children[0].kind, "text");
    assert_eq!(column.children[0].prop_str("text"), Some("in column"));

    let row = &tree.children[1];
    assert_eq!(row.kind, "row");
    assert_eq!(row.style.gap, Some(6.0));
    assert_eq!(row.children[0].prop_str("text"), Some("in row"));

    let panel = &tree.children[2];
    assert_eq!(panel.kind, "panel");
    assert_eq!(panel.style.padding, Some(10.0));
    assert_eq!(panel.style.radius, Some(12.0));
    assert_eq!(panel.children.len(), 5);
    assert_eq!(panel.children[0].kind, "text");
    assert_eq!(panel.children[0].style.bold, Some(true));
    let input = panel.children[1].clone();
    assert_eq!(input.kind, "text_input");
    assert_eq!(input.id.as_deref(), Some("name"));
    assert_eq!(input.prop_str("value"), Some("Mali"));
    assert_eq!(input.prop_str("placeholder"), Some("Your name"));
    let checkbox = &panel.children[2];
    assert_eq!(checkbox.kind, "checkbox");
    assert_eq!(checkbox.id.as_deref(), Some("agree"));
    assert_eq!(checkbox.prop_str("label"), Some("I agree"));
    assert_eq!(checkbox.prop_bool("checked"), Some(true));
    let slider = &panel.children[3];
    assert_eq!(slider.kind, "slider");
    assert_eq!(slider.id.as_deref(), Some("volume"));
    assert_eq!(slider.prop_f64("value"), Some(25.0));
    assert_eq!(slider.prop_f64("min"), Some(0.0));
    assert_eq!(slider.prop_f64("max"), Some(100.0));
    let progress = &panel.children[4];
    assert_eq!(progress.kind, "progress");
    assert_eq!(progress.prop_f64("value"), Some(60.0));

    let button = &tree.children[3];
    assert_eq!(button.kind, "button");
    assert_eq!(button.id.as_deref(), Some("inc"));
    assert_eq!(button.prop_str("label"), Some("+1"));

    let spacer = &tree.children[4];
    assert_eq!(spacer.kind, "spacer");
    assert_eq!(spacer.prop_f64("size"), Some(12.0));

    let divider = &tree.children[5];
    assert_eq!(divider.kind, "divider");
    assert!(divider.props.is_empty());
    assert!(divider.children.is_empty());

    let text = &tree.children[6];
    assert_eq!(text.kind, "text");
    assert_eq!(text.prop_str("text"), Some("Hello"));
    assert_eq!(text.style.font_size, Some(18.0));
    assert_eq!(text.style.bold, Some(true));
    assert_eq!(text.style.foreground, Some(Color::rgb(0x1f, 0x29, 0x37)));
}

#[test]
fn text_widget_props_and_style() {
    let harness = Harness::new(|_| {
        text("Hello")
            .font_size(22.0)
            .bold(true)
            .foreground(Color::rgb(0x11, 0x22, 0x33))
            .align(Align::Center)
            .width(200.0)
    });
    let tree = harness.tree();
    assert_eq!(tree.kind, "text");
    assert_eq!(tree.prop_str("text"), Some("Hello"));
    assert_eq!(tree.style.font_size, Some(22.0));
    assert_eq!(tree.style.bold, Some(true));
    assert_eq!(tree.style.foreground, Some(Color::rgb(0x11, 0x22, 0x33)));
    assert_eq!(tree.style.align, Some(Align::Center));
    assert_eq!(tree.style.width, Some(200.0));
}

#[test]
fn button_click_dispatches_event() {
    fn app(ctx: &mut Ctx) -> Element {
        let count: i64 = ctx.state("count", 0);
        screen([
            text(format!("Count: {count}")).id("label"),
            button("inc", "+1").on_click(|ctx| {
                ctx.update("count", |value: &mut i64| *value += 1);
            }),
        ])
    }

    let mut harness = Harness::new(app);
    assert!(harness.click("inc"));
    assert_eq!(
        harness.tree().find("label").unwrap().prop_str("text"),
        Some("Count: 1")
    );
    assert!(!harness.click("missing"));
    assert_eq!(harness.ctx().get::<i64>("count"), Some(1));
}

#[test]
fn text_input_change_dispatches_event() {
    fn app(ctx: &mut Ctx) -> Element {
        let name: String = ctx.state("name", String::new());
        screen([
            text_input("name", &name)
                .placeholder("Your name")
                .on_change(|ctx, value| {
                    if let ChangeValue::Text(text) = value {
                        ctx.set("name", text);
                    }
                }),
            text(format!("Hello {name}")).id("greeting"),
        ])
    }

    let mut harness = Harness::new(app);
    assert_eq!(
        harness.tree().find("name").unwrap().prop_str("placeholder"),
        Some("Your name")
    );
    assert!(harness.change("name", "Mali"));
    assert_eq!(
        harness.tree().find("name").unwrap().prop_str("value"),
        Some("Mali")
    );
    assert_eq!(
        harness.tree().find("greeting").unwrap().prop_str("text"),
        Some("Hello Mali")
    );
}

#[test]
fn checkbox_change_dispatches_event() {
    fn app(ctx: &mut Ctx) -> Element {
        let agreed: bool = ctx.state("agreed", false);
        screen([
            checkbox("agree", "I agree", agreed).on_change(|ctx, value| {
                if let ChangeValue::Bool(checked) = value {
                    ctx.set("agreed", checked);
                }
            }),
            text(if agreed { "Agreed" } else { "Not agreed" }).id("status"),
        ])
    }

    let mut harness = Harness::new(app);
    assert_eq!(
        harness.tree().find("agree").unwrap().prop_bool("checked"),
        Some(false)
    );
    assert!(harness.change("agree", true));
    assert_eq!(
        harness.tree().find("agree").unwrap().prop_bool("checked"),
        Some(true)
    );
    assert_eq!(
        harness.tree().find("status").unwrap().prop_str("text"),
        Some("Agreed")
    );
    assert!(harness.change("agree", false));
    assert_eq!(
        harness.tree().find("status").unwrap().prop_str("text"),
        Some("Not agreed")
    );
}

#[test]
fn slider_change_dispatches_event() {
    fn app(ctx: &mut Ctx) -> Element {
        let volume: f64 = ctx.state("volume", 30.0);
        screen([
            slider("volume", volume, 0.0, 100.0).on_change(|ctx, value| {
                if let ChangeValue::Number(number) = value {
                    ctx.set("volume", number);
                }
            }),
            text(format!("Volume: {volume}")).id("volume_label"),
        ])
    }

    let mut harness = Harness::new(app);
    let slider = harness.tree().find("volume").unwrap();
    assert_eq!(slider.prop_f64("min"), Some(0.0));
    assert_eq!(slider.prop_f64("max"), Some(100.0));
    assert_eq!(slider.prop_f64("value"), Some(30.0));
    assert!(harness.change("volume", 80.0f64));
    assert_eq!(
        harness.tree().find("volume").unwrap().prop_f64("value"),
        Some(80.0)
    );
    assert_eq!(
        harness.tree().find("volume_label").unwrap().prop_str("text"),
        Some("Volume: 80")
    );
}

#[test]
fn progress_spacer_divider_props_and_style() {
    let harness = Harness::new(|_| {
        screen([
            progress(40.0)
                .background(Color::rgb(0xe2, 0xe8, 0xf0))
                .foreground(Color::rgb(0x3b, 0x82, 0xf6))
                .width(240.0)
                .height(18.0)
                .radius(9.0),
            spacer(6.0),
            divider().foreground(Color::rgb(0xcc, 0xcc, 0xcc)),
        ])
    });
    let tree = harness.tree();
    let progress = &tree.children[0];
    assert_eq!(progress.kind, "progress");
    assert_eq!(progress.prop_f64("value"), Some(40.0));
    assert_eq!(
        progress.style.background,
        Some(Color::rgb(0xe2, 0xe8, 0xf0))
    );
    assert_eq!(
        progress.style.foreground,
        Some(Color::rgb(0x3b, 0x82, 0xf6))
    );
    assert_eq!(progress.style.width, Some(240.0));
    assert_eq!(progress.style.height, Some(18.0));
    assert_eq!(progress.style.radius, Some(9.0));
    let spacer = &tree.children[1];
    assert_eq!(spacer.kind, "spacer");
    assert_eq!(spacer.prop_f64("size"), Some(6.0));
    let divider = &tree.children[2];
    assert_eq!(divider.kind, "divider");
    assert_eq!(divider.style.foreground, Some(Color::rgb(0xcc, 0xcc, 0xcc)));
}

#[test]
fn style_builders_cover_all_fields() {
    let tree = Harness::new(|_| {
        column([text("x")])
            .width(300.0)
            .height(120.0)
            .grow()
            .padding(4.0)
            .padding_x(8.0)
            .padding_y(6.0)
            .gap(10.0)
            .background(Color::rgb(0xff, 0xff, 0xff))
            .foreground(Color::rgb(0x1f, 0x29, 0x37))
            .border(Color::rgb(0xd0, 0xd5, 0xdd), 2.0)
            .radius(10.0)
            .font_size(15.0)
            .bold(false)
            .align(Align::End)
            .justify(Justify::SpaceBetween)
    })
    .tree()
    .clone();
    let style = tree.style;
    assert_eq!(style.width, Some(300.0));
    assert_eq!(style.height, Some(120.0));
    assert_eq!(style.grow, Some(true));
    assert_eq!(style.padding, Some(4.0));
    assert_eq!(style.padding_x, Some(8.0));
    assert_eq!(style.padding_y, Some(6.0));
    assert_eq!(style.gap, Some(10.0));
    assert_eq!(style.background, Some(Color::rgb(0xff, 0xff, 0xff)));
    assert_eq!(style.foreground, Some(Color::rgb(0x1f, 0x29, 0x37)));
    assert_eq!(style.border, Some(Color::rgb(0xd0, 0xd5, 0xdd)));
    assert_eq!(style.border_width, Some(2.0));
    assert_eq!(style.radius, Some(10.0));
    assert_eq!(style.font_size, Some(15.0));
    assert_eq!(style.bold, Some(false));
    assert_eq!(style.align, Some(Align::End));
    assert_eq!(style.justify, Some(Justify::SpaceBetween));
}

#[test]
fn every_widget_parses_from_json() {
    let json_text = json!({
        "type": "window",
        "style": {"padding": 16, "gap": 8, "justify": "center"},
        "children": [
            {"type": "vstack", "children": [
                {"type": "heading", "props": {"text": "Title"}, "style": {"font_size": 24, "bold": true, "align": "center"}}
            ]},
            {"type": "hstack", "style": {"gap": 4}, "children": [
                {"type": "btn", "id": "ok", "props": {"label": "OK"}}
            ]},
            {"type": "frame", "style": {"padding": 12, "radius": 8, "border": "#d0d5dd", "border_width": 1}, "children": [
                {"type": "textbox", "id": "name", "props": {"value": "Mali", "placeholder": "Name"}},
                {"type": "toggle", "id": "agree", "props": {"label": "Agree", "checked": true}},
                {"type": "range", "id": "vol", "props": {"value": 20, "min": 0, "max": 100}},
                {"type": "ProgressBar", "props": {"value": 40}, "style": {"width": 200, "height": 20, "background": "#e2e8f0", "foreground": "blue"}},
                {"type": "space", "props": {"size": 10}},
                {"type": "hr"}
            ]}
        ]
    })
    .to_string();

    let element = element_from_json(&json_text).expect("tree should parse");
    let tree = element.to_tree();
    assert_eq!(tree.kind, "screen");
    assert_eq!(tree.style.padding, Some(16.0));
    assert_eq!(tree.style.gap, Some(8.0));
    assert_eq!(tree.style.justify, Some(Justify::Center));

    let column = &tree.children[0];
    assert_eq!(column.kind, "column");
    assert_eq!(column.children[0].kind, "text");
    assert_eq!(column.children[0].prop_str("text"), Some("Title"));
    assert_eq!(column.children[0].style.align, Some(Align::Center));

    let row = &tree.children[1];
    assert_eq!(row.kind, "row");
    assert_eq!(row.children[0].kind, "button");
    assert_eq!(row.children[0].id.as_deref(), Some("ok"));
    assert_eq!(row.children[0].prop_str("label"), Some("OK"));

    let panel = &tree.children[2];
    assert_eq!(panel.kind, "panel");
    assert_eq!(panel.style.radius, Some(8.0));
    assert_eq!(panel.style.border_width, Some(1.0));
    assert_eq!(panel.children[0].kind, "text_input");
    assert_eq!(panel.children[0].prop_str("value"), Some("Mali"));
    assert_eq!(panel.children[1].kind, "checkbox");
    assert_eq!(panel.children[1].prop_bool("checked"), Some(true));
    assert_eq!(panel.children[2].kind, "slider");
    assert_eq!(panel.children[2].prop_f64("max"), Some(100.0));
    assert_eq!(panel.children[3].kind, "progress");
    assert_eq!(panel.children[3].prop_f64("value"), Some(40.0));
    assert_eq!(panel.children[3].style.foreground, Some(Color::rgb(30, 136, 229)));
    assert_eq!(panel.children[4].kind, "spacer");
    assert_eq!(panel.children[4].prop_f64("size"), Some(10.0));
    assert_eq!(panel.children[5].kind, "divider");

    // Round-trip back through JSON.
    let roundtrip = UiTree::from_json(&tree.to_json()).expect("serialized tree should parse");
    assert_eq!(roundtrip, tree);
    assert_eq!(roundtrip.to_element().unwrap().to_tree(), tree);
}

#[test]
fn every_widget_renders_headlessly() {
    let ctx = egui::Context::default();
    configure_style(&ctx);
    let mut events = Vec::new();
    // Two frames: the first lays widgets out, the second renders with stored state.
    run_frame(&ctx, Vec::new(), all_widgets_tree, &mut events);
    run_frame(&ctx, Vec::new(), all_widgets_tree, &mut events);
    assert!(events.is_empty(), "no interaction should mean no events: {events:?}");
}

#[test]
fn renderer_emits_click_for_button() {
    let ctx = egui::Context::default();
    configure_style(&ctx);
    let mut events = Vec::new();
    let build = || screen([button("inc", "+1")]).padding(0.0);
    let pos = egui::pos2(30.0, 17.0);
    run_frame(&ctx, vec![egui::Event::PointerMoved(pos)], build, &mut events);
    run_frame(
        &ctx,
        vec![pointer_button(pos, true)],
        build,
        &mut events,
    );
    run_frame(
        &ctx,
        vec![pointer_button(pos, false)],
        build,
        &mut events,
    );
    assert!(
        events.contains(&UiEvent::click("inc")),
        "expected click event, got {events:?}"
    );
}

#[test]
fn renderer_emits_change_for_checkbox() {
    let ctx = egui::Context::default();
    configure_style(&ctx);
    let mut events = Vec::new();
    let build = || screen([checkbox("agree", "I agree", false)]).padding(0.0);
    let pos = egui::pos2(24.0, 18.0);
    run_frame(&ctx, vec![egui::Event::PointerMoved(pos)], build, &mut events);
    run_frame(&ctx, vec![pointer_button(pos, true)], build, &mut events);
    run_frame(&ctx, vec![pointer_button(pos, false)], build, &mut events);
    assert!(
        events.contains(&UiEvent::change("agree", true)),
        "expected change event, got {events:?}"
    );
}

#[test]
fn renderer_emits_change_for_slider_drag() {
    let ctx = egui::Context::default();
    configure_style(&ctx);
    let mut events = Vec::new();
    let build = || screen([slider("volume", 0.0, 0.0, 100.0).width(200.0)]).padding(0.0);
    let start = egui::pos2(40.0, 18.0);
    let end = egui::pos2(180.0, 18.0);
    run_frame(&ctx, vec![egui::Event::PointerMoved(start)], build, &mut events);
    run_frame(&ctx, vec![pointer_button(start, true)], build, &mut events);
    run_frame(
        &ctx,
        vec![egui::Event::PointerMoved(end)],
        build,
        &mut events,
    );
    run_frame(&ctx, vec![pointer_button(end, false)], build, &mut events);
    let changed = events.iter().any(|event| match event {
        UiEvent::Change {
            id,
            value: ChangeValue::Number(number),
        } => id == "volume" && *number > 50.0,
        _ => false,
    });
    assert!(changed, "expected slider change event, got {events:?}");
}

#[test]
fn renderer_emits_change_for_text_input() {
    let ctx = egui::Context::default();
    configure_style(&ctx);
    let mut events = Vec::new();
    let build = || screen([text_input("name", "")]).padding(0.0);
    let pos = egui::pos2(60.0, 18.0);
    run_frame(&ctx, vec![egui::Event::PointerMoved(pos)], build, &mut events);
    run_frame(&ctx, vec![pointer_button(pos, true)], build, &mut events);
    run_frame(&ctx, vec![pointer_button(pos, false)], build, &mut events);
    run_frame(
        &ctx,
        vec![egui::Event::Text("Mali".to_string())],
        build,
        &mut events,
    );
    let changed = events.iter().any(|event| match event {
        UiEvent::Change {
            id,
            value: ChangeValue::Text(text),
        } => id == "name" && text == "Mali",
        _ => false,
    });
    assert!(changed, "expected text input change event, got {events:?}");
}
