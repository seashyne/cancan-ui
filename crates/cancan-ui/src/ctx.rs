use std::any::Any;
use std::collections::HashMap;

/// Component context holding declarative state between renders.
///
/// State is keyed by a string so components can be written as plain functions:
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
/// ```
#[derive(Default)]
pub struct Ctx {
    states: HashMap<String, Box<dyn Any>>,
    dirty: bool,
}

impl Ctx {
    pub fn new() -> Self {
        Self::default()
    }

    /// Read a state value, inserting `init` the first time the key is used.
    ///
    /// Panics if the key already exists with a different Rust type.
    pub fn state<T: Clone + 'static>(&mut self, key: &str, init: T) -> T {
        if !self.states.contains_key(key) {
            self.states.insert(key.to_string(), Box::new(init));
        }
        self.states
            .get(key)
            .and_then(|value| value.downcast_ref::<T>())
            .cloned()
            .unwrap_or_else(|| {
                panic!("cancan-ui: state '{key}' was stored with a different type")
            })
    }

    pub fn get<T: Clone + 'static>(&self, key: &str) -> Option<T> {
        self.states
            .get(key)
            .and_then(|value| value.downcast_ref::<T>())
            .cloned()
    }

    /// Replace a state value and mark the UI as dirty.
    pub fn set<T: 'static>(&mut self, key: &str, value: T) {
        self.states.insert(key.to_string(), Box::new(value));
        self.dirty = true;
    }

    /// Mutate an existing state value in place and mark the UI as dirty.
    ///
    /// Does nothing if the key is missing or has a different type.
    pub fn update<T: 'static>(&mut self, key: &str, f: impl FnOnce(&mut T)) {
        if let Some(value) = self
            .states
            .get_mut(key)
            .and_then(|value| value.downcast_mut::<T>())
        {
            f(value);
            self.dirty = true;
        }
    }

    pub fn contains(&self, key: &str) -> bool {
        self.states.contains_key(key)
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let removed = self.states.remove(key).is_some();
        if removed {
            self.dirty = true;
        }
        removed
    }

    pub fn keys(&self) -> Vec<&str> {
        self.states.keys().map(String::as_str).collect()
    }

    /// `true` when state changed since the last [`Ctx::clear_dirty`].
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }
}
