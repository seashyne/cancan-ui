//! # cancan-ui
//!
//! A small declarative desktop UI framework for Rust with a Mellow FFI bridge.
//!
//! - Build UIs as plain functions returning [`Element`] trees.
//! - Keep state in [`Ctx`] (no macros, no `unsafe` in user code).
//! - Render natively with a real desktop window via [`run_desktop`] (egui/eframe).
//! - Test headlessly with [`Harness`] and normalized JSON [`UiTree`]s.
//! - Call the same core from Mellow through the C ABI in [`ffi`].
//!
//! ```no_run
//! use cancan_ui::prelude::*;
//!
//! fn app(ctx: &mut Ctx) -> Element {
//!     let count: i64 = ctx.state("count", 0);
//!     screen([
//!         text(format!("Count: {count}")),
//!         row([
//!             button("inc", "+1").on_click(|ctx| {
//!                 ctx.update("count", |value: &mut i64| *value += 1);
//!             }),
//!         ]),
//!     ])
//! }
//!
//! fn main() {
//!     run_desktop(DesktopOptions::new("Counter", 480, 320), app).unwrap();
//! }
//! ```

pub mod ctx;
pub mod desktop;
pub mod element;
pub mod event;
pub mod ffi;
pub mod harness;
pub mod json;
pub mod render;
pub mod style;

pub use ctx::Ctx;
pub use desktop::{run_desktop, DesktopOptions};
pub use element::*;
pub use event::{ChangeValue, UiEvent};
pub use harness::Harness;
pub use json::{element_from_json, element_from_value, UiTree};
pub use style::{Align, Color, Justify, Style};

use std::fmt;

/// Error returned when a UI tree cannot be parsed or serialized.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiError {
    pub message: String,
}

impl UiError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for UiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for UiError {}

/// Commonly used types, builders and helpers.
pub mod prelude {
    pub use crate::ctx::Ctx;
    pub use crate::desktop::{run_desktop, DesktopOptions};
    pub use crate::element::{
        button, checkbox, column, divider, panel, progress, row, screen, slider, spacer, text,
        text_input, Element, NodeKind,
    };
    pub use crate::event::{ChangeValue, UiEvent};
    pub use crate::harness::Harness;
    pub use crate::json::UiTree;
    pub use crate::style::{Align, Color, Justify, Style};
}
