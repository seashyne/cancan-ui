use crate::ctx::Ctx;
use crate::element::Element;
use crate::event::{ChangeValue, UiEvent};
use crate::json::UiTree;

/// Headless test harness that renders an app function to a [`UiTree`] and
/// dispatches synthetic events without opening a window.
///
/// ```no_run
/// use cancan_ui::prelude::*;
///
/// fn counter(ctx: &mut Ctx) -> Element {
///     let count: i64 = ctx.state("count", 0);
///     column([
///         text(format!("Count: {count}")),
///         button("inc", "+1").on_click(|ctx| {
///             ctx.update("count", |value: &mut i64| *value += 1);
///         }),
///     ])
/// }
///
/// let mut harness = Harness::new(counter);
/// assert!(harness.click("inc"));
/// assert_eq!(harness.tree().children[0].prop_str("text"), Some("Count: 1"));
/// ```
pub struct Harness<F> {
    build: F,
    ctx: Ctx,
    tree: Option<Element>,
    rendered: UiTree,
}

impl<F> Harness<F>
where
    F: FnMut(&mut Ctx) -> Element,
{
    pub fn new(build: F) -> Self {
        let mut harness = Self {
            build,
            ctx: Ctx::new(),
            tree: None,
            rendered: empty_tree(),
        };
        harness.render();
        harness
    }

    /// Rebuild the element tree from the current state.
    pub fn render(&mut self) -> UiTree {
        let tree = (self.build)(&mut self.ctx);
        self.rendered = tree.to_tree();
        self.tree = Some(tree);
        self.rendered.clone()
    }

    /// Normalized tree from the most recent render.
    pub fn tree(&self) -> &UiTree {
        &self.rendered
    }

    pub fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    pub fn ctx_mut(&mut self) -> &mut Ctx {
        &mut self.ctx
    }

    /// Dispatch an event to the current tree without re-rendering.
    pub fn dispatch(&mut self, event: &UiEvent) -> bool {
        if self.tree.is_none() {
            self.render();
        }
        let Self { tree, ctx, .. } = self;
        tree.as_mut()
            .map(|tree| tree.dispatch(ctx, event))
            .unwrap_or(false)
    }

    /// Simulate a click on the widget with `id` and re-render if handled.
    pub fn click(&mut self, id: &str) -> bool {
        let handled = self.dispatch(&UiEvent::click(id));
        if handled {
            self.render();
        }
        handled
    }

    /// Simulate a value change on the widget with `id` and re-render if handled.
    pub fn change(&mut self, id: &str, value: impl Into<ChangeValue>) -> bool {
        let handled = self.dispatch(&UiEvent::change(id, value));
        if handled {
            self.render();
        }
        handled
    }
}

fn empty_tree() -> UiTree {
    UiTree {
        kind: "screen".to_string(),
        id: None,
        props: Default::default(),
        style: Default::default(),
        children: Vec::new(),
    }
}
