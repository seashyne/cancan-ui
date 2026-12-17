use crate::element::{Element, NodeKind};
use crate::style::Style;
use crate::UiError;
use serde::{Deserialize, Serialize};
use serde_json::{Map as JsonMap, Value as JsonValue};

/// Normalized, serializable UI tree (used for headless tests and tooling).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiTree {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "JsonMap::is_empty")]
    pub props: JsonMap<String, JsonValue>,
    #[serde(default, skip_serializing_if = "Style::is_empty")]
    pub style: Style,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<UiTree>,
}

impl UiTree {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(text: &str) -> Result<Self, UiError> {
        serde_json::from_str(text)
            .map_err(|err| UiError::new(format!("invalid UI tree JSON: {err}")))
    }

    /// Convert back into a renderable element tree (handlers are not restored).
    pub fn to_element(&self) -> Result<Element, UiError> {
        let value = serde_json::to_value(self).map_err(|err| UiError::new(err.to_string()))?;
        element_from_value(&value)
    }

    /// Find the first node with the given id.
    pub fn find(&self, id: &str) -> Option<&UiTree> {
        if self.id.as_deref() == Some(id) {
            return Some(self);
        }
        self.children.iter().find_map(|child| child.find(id))
    }

    pub fn prop_str(&self, key: &str) -> Option<&str> {
        self.props.get(key).and_then(JsonValue::as_str)
    }

    pub fn prop_f64(&self, key: &str) -> Option<f64> {
        self.props.get(key).and_then(JsonValue::as_f64)
    }

    pub fn prop_bool(&self, key: &str) -> Option<bool> {
        self.props.get(key).and_then(JsonValue::as_bool)
    }
}

impl Element {
    /// Convert the declarative element tree into a serializable [`UiTree`].
    pub fn to_tree(&self) -> UiTree {
        UiTree {
            kind: self.kind.type_name().to_string(),
            id: self.id.clone(),
            props: props_for(&self.kind),
            style: self.style.clone(),
            children: self.children.iter().map(Element::to_tree).collect(),
        }
    }

    /// Parse an element tree from the JSON shape shared with Mellow.
    pub fn from_json(text: &str) -> Result<Self, UiError> {
        element_from_json(text)
    }
}

fn props_for(kind: &NodeKind) -> JsonMap<String, JsonValue> {
    let mut props = JsonMap::new();
    match kind {
        NodeKind::Screen {
            title,
            width,
            height,
        } => {
            if let Some(title) = title {
                props.insert("title".into(), title.clone().into());
            }
            if let Some(width) = width {
                props.insert("width".into(), (*width as f64).into());
            }
            if let Some(height) = height {
                props.insert("height".into(), (*height as f64).into());
            }
        }
        NodeKind::Text { text } => {
            props.insert("text".into(), text.clone().into());
        }
        NodeKind::Button { label } => {
            props.insert("label".into(), label.clone().into());
        }
        NodeKind::TextInput { value, placeholder } => {
            props.insert("value".into(), value.clone().into());
            props.insert("placeholder".into(), placeholder.clone().into());
        }
        NodeKind::Checkbox { label, checked } => {
            props.insert("label".into(), label.clone().into());
            props.insert("checked".into(), (*checked).into());
        }
        NodeKind::Slider { value, min, max } => {
            props.insert("value".into(), (*value).into());
            props.insert("min".into(), (*min).into());
            props.insert("max".into(), (*max).into());
        }
        NodeKind::ProgressBar { value } => {
            props.insert("value".into(), (*value).into());
        }
        NodeKind::Spacer { size } => {
            props.insert("size".into(), (*size as f64).into());
        }
        NodeKind::Column | NodeKind::Row | NodeKind::Panel | NodeKind::Divider => {}
    }
    props
}

pub fn element_from_json(text: &str) -> Result<Element, UiError> {
    let value: JsonValue = serde_json::from_str(text)
        .map_err(|err| UiError::new(format!("invalid UI tree JSON: {err}")))?;
    element_from_value(&value)
}

pub fn element_from_value(value: &JsonValue) -> Result<Element, UiError> {
    let object = value
        .as_object()
        .ok_or_else(|| UiError::new("UI node must be a JSON object"))?;
    let raw_type = object
        .get("type")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| UiError::new("UI node is missing string field 'type'"))?;
    let props = object.get("props").and_then(JsonValue::as_object);

    let lookup = |key: &str| -> Option<&JsonValue> {
        object
            .get(key)
            .or_else(|| props.and_then(|props| props.get(key)))
    };
    let get_str = |key: &str| -> Option<String> {
        lookup(key).and_then(|value| match value {
            JsonValue::String(text) => Some(text.clone()),
            JsonValue::Number(number) => Some(number.to_string()),
            JsonValue::Bool(flag) => Some(flag.to_string()),
            _ => None,
        })
    };
    let get_f64 = |key: &str| -> Option<f64> {
        lookup(key).and_then(|value| match value {
            JsonValue::Number(number) => number.as_f64(),
            JsonValue::String(text) => text.trim().parse::<f64>().ok(),
            _ => None,
        })
    };
    let get_bool = |key: &str| -> Option<bool> {
        lookup(key).and_then(|value| match value {
            JsonValue::Bool(flag) => Some(*flag),
            JsonValue::Number(number) => number.as_f64().map(|n| n != 0.0),
            JsonValue::String(text) => match text.trim().to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Some(true),
                "false" | "0" | "no" | "off" => Some(false),
                _ => None,
            },
            _ => None,
        })
    };

    let style = match object.get("style") {
        Some(JsonValue::Null) | None => Style::default(),
        Some(style_value) => serde_json::from_value::<Style>(style_value.clone())
            .map_err(|err| UiError::new(format!("invalid style on '{raw_type}': {err}")))?,
    };

    let id = get_str("id");
    let kind_key = raw_type.trim().to_ascii_lowercase();
    let kind = match kind_key.as_str() {
        "screen" | "window" | "app" => NodeKind::Screen {
            title: get_str("title"),
            width: get_f64("width").map(|value| value as f32),
            height: get_f64("height").map(|value| value as f32),
        },
        "column" | "col" | "vstack" | "vertical" => NodeKind::Column,
        "row" | "hstack" | "horizontal" => NodeKind::Row,
        "panel" | "frame" | "box" | "card" => NodeKind::Panel,
        "text" | "label" | "textlabel" | "heading" => NodeKind::Text {
            text: get_str("text")
                .or_else(|| get_str("label"))
                .or_else(|| get_str("value"))
                .unwrap_or_default(),
        },
        "button" | "btn" => NodeKind::Button {
            label: get_str("label")
                .or_else(|| get_str("text"))
                .unwrap_or_default(),
        },
        "input" | "text_input" | "textinput" | "textbox" | "text_edit" => NodeKind::TextInput {
            value: get_str("value").unwrap_or_default(),
            placeholder: get_str("placeholder").unwrap_or_default(),
        },
        "checkbox" | "check" | "toggle" => NodeKind::Checkbox {
            label: get_str("label")
                .or_else(|| get_str("text"))
                .unwrap_or_default(),
            checked: get_bool("checked")
                .or_else(|| get_bool("value"))
                .unwrap_or(false),
        },
        "slider" | "range" => NodeKind::Slider {
            value: get_f64("value").unwrap_or(0.0),
            min: get_f64("min").unwrap_or(0.0),
            max: get_f64("max").unwrap_or(100.0),
        },
        "progress" | "progressbar" | "progress_bar" | "bar" => NodeKind::ProgressBar {
            value: get_f64("value").unwrap_or(0.0),
        },
        "spacer" | "space" => NodeKind::Spacer {
            size: get_f64("size").unwrap_or(8.0) as f32,
        },
        "divider" | "separator" | "hr" => NodeKind::Divider,
        other => {
            return Err(UiError::new(format!(
                "unknown element type '{other}'"
            )))
        }
    };

    let children = match object.get("children") {
        Some(JsonValue::Array(items)) => items
            .iter()
            .map(element_from_value)
            .collect::<Result<Vec<_>, _>>()?,
        Some(JsonValue::Null) | None => Vec::new(),
        Some(_) => {
            return Err(UiError::new(format!(
                "'children' on '{raw_type}' must be an array"
            )))
        }
    };

    Ok(Element {
        kind,
        id,
        style,
        children,
        on_click: None,
        on_change: None,
    })
}
