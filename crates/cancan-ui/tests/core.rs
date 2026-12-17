use cancan_ui::prelude::*;
use cancan_ui::{element_from_json, UiTree};
use serde_json::json;

fn counter(ctx: &mut Ctx) -> Element {
    let count: i64 = ctx.state("count", 0);
    let name: String = ctx.state("name", String::new());
    let agreed: bool = ctx.state("agreed", false);
    let volume: f64 = ctx.state("volume", 30.0);

    screen([
        text(format!("Count: {count}")).id("label"),
        button("inc", "+1").on_click(|ctx| {
            ctx.update("count", |value: &mut i64| *value += 1);
        }),
        button("dec", "-1").on_click(|ctx| {
            ctx.update("count", |value: &mut i64| *value -= 1);
        }),
        text_input("name", &name).on_change(|ctx, value| {
            if let ChangeValue::Text(text) = value {
                ctx.set("name", text);
            }
        }),
        text(format!("Hello {name}")).id("greeting"),
        checkbox("agree", "Agree", agreed).on_change(|ctx, value| {
            if let ChangeValue::Bool(checked) = value {
                ctx.set("agreed", checked);
            }
        }),
        slider("volume", volume, 0.0, 100.0).on_change(|ctx, value| {
            if let ChangeValue::Number(number) = value {
                ctx.set("volume", number);
            }
        }),
    ])
    .padding(16.0)
}

#[test]
fn harness_renders_normalized_tree() {
    let harness = Harness::new(counter);
    let tree = harness.tree();
    assert_eq!(tree.kind, "screen");
    assert_eq!(tree.style.padding, Some(16.0));
    assert_eq!(tree.children.len(), 7);
    assert_eq!(tree.children[0].kind, "text");
    assert_eq!(tree.children[0].id.as_deref(), Some("label"));
    assert_eq!(tree.children[0].prop_str("text"), Some("Count: 0"));
    assert_eq!(tree.children[1].kind, "button");
    assert_eq!(tree.children[1].prop_str("label"), Some("+1"));
    assert_eq!(tree.children[3].kind, "text_input");
    assert_eq!(tree.children[4].prop_str("text"), Some("Hello "));
    assert_eq!(tree.children[5].prop_bool("checked"), Some(false));
    assert_eq!(tree.children[6].prop_f64("value"), Some(30.0));
    assert_eq!(tree.find("inc").unwrap().prop_str("label"), Some("+1"));
}

#[test]
fn click_updates_state_and_rerenders() {
    let mut harness = Harness::new(counter);
    assert!(harness.click("inc"));
    assert_eq!(
        harness.tree().find("label").unwrap().prop_str("text"),
        Some("Count: 1")
    );
    assert!(harness.click("inc"));
    assert_eq!(
        harness.tree().find("label").unwrap().prop_str("text"),
        Some("Count: 2")
    );
    assert!(harness.click("dec"));
    assert_eq!(
        harness.tree().find("label").unwrap().prop_str("text"),
        Some("Count: 1")
    );
    assert!(!harness.click("does-not-exist"));
    assert_eq!(harness.ctx().get::<i64>("count"), Some(1));
}

#[test]
fn change_events_update_state() {
    let mut harness = Harness::new(counter);
    assert!(harness.change("name", "Mali"));
    assert_eq!(
        harness.tree().find("greeting").unwrap().prop_str("text"),
        Some("Hello Mali")
    );
    assert!(harness.change("agree", true));
    assert_eq!(
        harness.tree().find("agree").unwrap().prop_bool("checked"),
        Some(true)
    );
    assert!(harness.change("volume", 80.0f64));
    assert_eq!(
        harness.tree().find("volume").unwrap().prop_f64("value"),
        Some(80.0)
    );
}

#[test]
fn events_serialize_for_mellow() {
    assert_eq!(
        serde_json::to_value(UiEvent::click("inc")).unwrap(),
        json!({"type": "click", "id": "inc"})
    );
    assert_eq!(
        serde_json::to_value(UiEvent::change("name", "Mali")).unwrap(),
        json!({"type": "change", "id": "name", "value": "Mali"})
    );
    assert_eq!(
        serde_json::to_value(UiEvent::change("agree", true)).unwrap(),
        json!({"type": "change", "id": "agree", "value": true})
    );
    assert_eq!(
        serde_json::to_value(UiEvent::change("volume", 42.5f64)).unwrap(),
        json!({"type": "change", "id": "volume", "value": 42.5})
    );
    assert_eq!(
        serde_json::to_value(UiEvent::Close).unwrap(),
        json!({"type": "close"})
    );

    let parsed: UiEvent =
        serde_json::from_value(json!({"type": "change", "id": "volume", "value": 42}))
            .unwrap();
    assert_eq!(parsed, UiEvent::change("volume", 42.0f64));
}

#[test]
fn parses_mellow_style_tree_json() {
    let json_text = json!({
        "type": "screen",
        "style": {"padding": 20, "gap": 12},
        "children": [
            {"type": "TextLabel", "props": {"text": "Hello"}, "style": {"font_size": 24, "bold": true}},
            {"type": "hstack", "style": {"gap": 8}, "children": [
                {"type": "button", "id": "inc", "props": {"label": "+1"}},
                {"type": "button", "id": "reset", "props": {"label": "Reset"}, "style": {"background": "#3b82f6", "foreground": "white"}}
            ]},
            {"type": "frame", "children": [
                {"type": "text_input", "id": "name", "props": {"value": "Mali", "placeholder": "Your name"}},
                {"type": "checkbox", "id": "agree", "props": {"label": "I agree", "checked": true}},
                {"type": "slider", "id": "volume", "props": {"value": 30, "min": 0, "max": 100}},
                {"type": "ProgressBar", "props": {"value": 40}},
                {"type": "spacer", "props": {"size": 6}},
                {"type": "divider"}
            ]}
        ]
    })
    .to_string();

    let element = element_from_json(&json_text).expect("tree should parse");
    let tree = element.to_tree();
    assert_eq!(tree.kind, "screen");
    assert_eq!(tree.style.padding, Some(20.0));
    assert_eq!(tree.children[0].kind, "text");
    assert_eq!(tree.children[0].prop_str("text"), Some("Hello"));
    assert_eq!(tree.children[0].style.font_size, Some(24.0));
    assert_eq!(tree.children[1].kind, "row");
    let reset = tree.find("reset").unwrap();
    assert_eq!(reset.kind, "button");
    assert_eq!(reset.style.background, Some(Color::rgb(0x3b, 0x82, 0xf6)));
    assert_eq!(reset.style.foreground, Some(Color::rgb(255, 255, 255)));
    assert_eq!(tree.children[2].kind, "panel");
    assert_eq!(tree.find("name").unwrap().prop_str("placeholder"), Some("Your name"));
    assert_eq!(tree.find("agree").unwrap().prop_bool("checked"), Some(true));
    assert_eq!(tree.find("volume").unwrap().prop_f64("max"), Some(100.0));
}

#[test]
fn tree_json_roundtrip() {
    let harness = Harness::new(counter);
    let json_text = harness.tree().to_json();
    let parsed = UiTree::from_json(&json_text).expect("serialized tree should parse");
    assert_eq!(&parsed, harness.tree());

    let element = parsed.to_element().expect("tree should convert to element");
    assert_eq!(&element.to_tree(), harness.tree());
}

#[test]
fn invalid_tree_json_reports_errors() {
    assert!(element_from_json("not json").is_err());
    assert!(element_from_json(r#"{"type": "mystery"}"#).is_err());
    assert!(element_from_json(r#"{"id": "x"}"#).is_err());
    assert!(element_from_json(r#"{"type": "text", "children": 5}"#).is_err());
    let style_err = element_from_json(r#"{"type": "text", "style": {"background": "not-a-color"}}"#);
    assert!(style_err.is_err());
}

#[test]
fn color_parsing_and_serialization() {
    assert_eq!(Color::parse("#3b82f6").unwrap(), Color::rgb(0x3b, 0x82, 0xf6));
    assert_eq!(Color::parse("#fff").unwrap(), Color::rgb(255, 255, 255));
    assert_eq!(Color::parse("white").unwrap(), Color::rgb(255, 255, 255));
    assert_eq!(Color::parse("transparent").unwrap(), Color::rgba(0, 0, 0, 0));
    assert_eq!(Color::rgb(0x3b, 0x82, 0xf6).to_hex(), "#3b82f6");
    assert!(Color::parse("#12").is_err());
    assert!(Color::parse("nope").is_err());
}

#[test]
fn ffi_handles_invalid_requests_safely() {
    use std::ffi::CString;

    assert_eq!(cancan_ui::ffi::cancan_is_open(4242), 0);
    assert_eq!(cancan_ui::ffi::cancan_close(4242), 0);
    let empty = cancan_ui::ffi::cancan_poll(4242);
    let polled = unsafe { std::ffi::CStr::from_ptr(empty) }.to_str().unwrap();
    assert_eq!(polled, "[]");

    let tree = CString::new(r#"{"type":"text","props":{"text":"hi"}}"#).unwrap();
    assert_eq!(cancan_ui::ffi::cancan_render(4242, tree.as_ptr()), -1);

    let version = cancan_ui::ffi::cancan_version();
    let version = unsafe { std::ffi::CStr::from_ptr(version) }.to_str().unwrap();
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
}
