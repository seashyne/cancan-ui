use crate::ctx::Ctx;
use crate::event::{ChangeValue, UiEvent};
use crate::style::{Align, Color, Justify, Style};

pub type ClickHandler = Box<dyn FnMut(&mut Ctx)>;
pub type ChangeHandler = Box<dyn FnMut(&mut Ctx, ChangeValue)>;

/// The kind of an element and its type-specific data.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    Screen {
        title: Option<String>,
        width: Option<f32>,
        height: Option<f32>,
    },
    Column,
    Row,
    Panel,
    Text {
        text: String,
    },
    Button {
        label: String,
    },
    TextInput {
        value: String,
        placeholder: String,
    },
    Checkbox {
        label: String,
        checked: bool,
    },
    Slider {
        value: f64,
        min: f64,
        max: f64,
    },
    /// Progress in the `0..=100` range.
    ProgressBar {
        value: f64,
    },
    Spacer {
        size: f32,
    },
    Divider,
}

impl NodeKind {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Screen { .. } => "screen",
            Self::Column => "column",
            Self::Row => "row",
            Self::Panel => "panel",
            Self::Text { .. } => "text",
            Self::Button { .. } => "button",
            Self::TextInput { .. } => "text_input",
            Self::Checkbox { .. } => "checkbox",
            Self::Slider { .. } => "slider",
            Self::ProgressBar { .. } => "progress",
            Self::Spacer { .. } => "spacer",
            Self::Divider => "divider",
        }
    }
}

/// Declarative description of one UI node.
///
/// Interactive widgets carry an `id` so events can be routed to the matching
/// handler (or, from Mellow, back to the script as JSON).
pub struct Element {
    pub kind: NodeKind,
    pub id: Option<String>,
    pub style: Style,
    pub children: Vec<Element>,
    pub(crate) on_click: Option<ClickHandler>,
    pub(crate) on_change: Option<ChangeHandler>,
}

impl Element {
    pub fn new(kind: NodeKind) -> Self {
        Self {
            kind,
            id: None,
            style: Style::default(),
            children: Vec::new(),
            on_click: None,
            on_change: None,
        }
    }

    fn style_with(mut self, f: impl FnOnce(&mut Style)) -> Self {
        f(&mut self.style);
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = Element>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn child(mut self, child: Element) -> Self {
        self.children.push(child);
        self
    }

    pub fn width(self, value: f32) -> Self {
        self.style_with(|s| s.width = Some(value))
    }

    pub fn height(self, value: f32) -> Self {
        self.style_with(|s| s.height = Some(value))
    }

    pub fn size(self, width: f32, height: f32) -> Self {
        self.style_with(|s| {
            s.width = Some(width);
            s.height = Some(height);
        })
    }

    pub fn grow(self) -> Self {
        self.style_with(|s| s.grow = Some(true))
    }

    pub fn padding(self, value: f32) -> Self {
        self.style_with(|s| s.padding = Some(value))
    }

    pub fn padding_x(self, value: f32) -> Self {
        self.style_with(|s| s.padding_x = Some(value))
    }

    pub fn padding_y(self, value: f32) -> Self {
        self.style_with(|s| s.padding_y = Some(value))
    }

    pub fn gap(self, value: f32) -> Self {
        self.style_with(|s| s.gap = Some(value))
    }

    pub fn background(self, color: Color) -> Self {
        self.style_with(|s| s.background = Some(color))
    }

    pub fn foreground(self, color: Color) -> Self {
        self.style_with(|s| s.foreground = Some(color))
    }

    pub fn border(self, color: Color, width: f32) -> Self {
        self.style_with(|s| {
            s.border = Some(color);
            s.border_width = Some(width);
        })
    }

    pub fn radius(self, value: f32) -> Self {
        self.style_with(|s| s.radius = Some(value))
    }

    pub fn font_size(self, value: f32) -> Self {
        self.style_with(|s| s.font_size = Some(value))
    }

    pub fn bold(self, value: bool) -> Self {
        self.style_with(|s| s.bold = Some(value))
    }

    pub fn align(self, value: Align) -> Self {
        self.style_with(|s| s.align = Some(value))
    }

    pub fn justify(self, value: Justify) -> Self {
        self.style_with(|s| s.justify = Some(value))
    }

    pub fn center(self) -> Self {
        self.align(Align::Center)
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        if let NodeKind::TextInput { placeholder, .. } = &mut self.kind {
            *placeholder = text.into();
        }
        self
    }

    pub fn on_click(mut self, handler: impl FnMut(&mut Ctx) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn on_change(mut self, handler: impl FnMut(&mut Ctx, ChangeValue) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// Depth-first search for the first element with the given id.
    pub fn find_mut(&mut self, id: &str) -> Option<&mut Element> {
        if self.id.as_deref() == Some(id) {
            return Some(self);
        }
        for child in &mut self.children {
            if let Some(found) = child.find_mut(id) {
                return Some(found);
            }
        }
        None
    }

    /// Route an event to the matching handler. Returns `true` if handled.
    pub fn dispatch(&mut self, ctx: &mut Ctx, event: &UiEvent) -> bool {
        match event {
            UiEvent::Close => false,
            UiEvent::Click { id } => {
                let Some(element) = self.find_mut(id) else {
                    return false;
                };
                let Some(mut handler) = element.on_click.take() else {
                    return false;
                };
                handler(ctx);
                element.on_click = Some(handler);
                true
            }
            UiEvent::Change { id, value } => {
                let Some(element) = self.find_mut(id) else {
                    return false;
                };
                let Some(mut handler) = element.on_change.take() else {
                    return false;
                };
                handler(ctx, value.clone());
                element.on_change = Some(handler);
                true
            }
        }
    }
}

pub fn screen(children: impl IntoIterator<Item = Element>) -> Element {
    Element::new(NodeKind::Screen {
        title: None,
        width: None,
        height: None,
    })
    .children(children)
}

pub fn column(children: impl IntoIterator<Item = Element>) -> Element {
    Element::new(NodeKind::Column).children(children)
}

pub fn row(children: impl IntoIterator<Item = Element>) -> Element {
    Element::new(NodeKind::Row).children(children)
}

pub fn panel(children: impl IntoIterator<Item = Element>) -> Element {
    Element::new(NodeKind::Panel).children(children)
}

pub fn text(text: impl Into<String>) -> Element {
    Element::new(NodeKind::Text { text: text.into() })
}

pub fn button(id: impl Into<String>, label: impl Into<String>) -> Element {
    Element::new(NodeKind::Button {
        label: label.into(),
    })
    .id(id)
}

pub fn text_input(id: impl Into<String>, value: impl Into<String>) -> Element {
    Element::new(NodeKind::TextInput {
        value: value.into(),
        placeholder: String::new(),
    })
    .id(id)
}

pub fn checkbox(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Element {
    Element::new(NodeKind::Checkbox {
        label: label.into(),
        checked,
    })
    .id(id)
}

pub fn slider(id: impl Into<String>, value: f64, min: f64, max: f64) -> Element {
    Element::new(NodeKind::Slider { value, min, max }).id(id)
}

pub fn progress(value: f64) -> Element {
    Element::new(NodeKind::ProgressBar { value })
}

pub fn spacer(size: f32) -> Element {
    Element::new(NodeKind::Spacer { size })
}

pub fn divider() -> Element {
    Element::new(NodeKind::Divider)
}
