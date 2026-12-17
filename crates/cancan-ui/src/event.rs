use serde::{Deserialize, Serialize};

/// Payload carried by a `UiEvent::Change` event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChangeValue {
    Text(String),
    Bool(bool),
    Number(f64),
}

impl ChangeValue {
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }
}

impl From<&str> for ChangeValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<String> for ChangeValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<bool> for ChangeValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f64> for ChangeValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<i64> for ChangeValue {
    fn from(value: i64) -> Self {
        Self::Number(value as f64)
    }
}

/// Interaction event emitted by a widget.
///
/// JSON form (shared with the Mellow bridge):
/// `{"type":"click","id":"inc"}`,
/// `{"type":"change","id":"name","value":"Mali"}`,
/// `{"type":"close"}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UiEvent {
    Click { id: String },
    Change { id: String, value: ChangeValue },
    Close,
}

impl UiEvent {
    pub fn click(id: impl Into<String>) -> Self {
        Self::Click { id: id.into() }
    }

    pub fn change(id: impl Into<String>, value: impl Into<ChangeValue>) -> Self {
        Self::Change {
            id: id.into(),
            value: value.into(),
        }
    }

    pub fn is_close(&self) -> bool {
        matches!(self, Self::Close)
    }
}
