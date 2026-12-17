//! C ABI bridge used by the Mellow package (`cancan-ui`).
//!
//! The window runs on a dedicated thread and shares a small state with the
//! caller. Mellow drives it with a polling loop:
//!
//! ```text
//! handle = cancan_open(title, width, height)
//! while cancan_is_open(handle):
//!     events = cancan_poll(handle)          # JSON array string
//!     cancan_render(handle, tree_json)      # JSON object string
//!     sleep 16 ms
//! cancan_close(handle)
//! ```
//!
//! Returned strings point to a thread-local buffer that stays valid until the
//! next FFI call on the same thread, which is safe because Mellow copies the
//! string immediately.

use crate::desktop::{configure_style, PANEL_FILL};
use crate::element::Element;
use crate::event::UiEvent;
use crate::render::render_element;
use eframe::egui;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct BridgeState {
    tree_json: Option<String>,
    events: Vec<UiEvent>,
    closed: bool,
    error: Option<String>,
    last_error: Option<String>,
    egui_ctx: Option<egui::Context>,
    ready: bool,
}

type Shared = Arc<(Mutex<BridgeState>, Condvar)>;

struct AppEntry {
    shared: Shared,
    thread: Option<JoinHandle<()>>,
}

static NEXT_HANDLE: AtomicI64 = AtomicI64::new(1);

fn registry() -> &'static Mutex<HashMap<i64, AppEntry>> {
    static REGISTRY: OnceLock<Mutex<HashMap<i64, AppEntry>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn shared_of(handle: i64) -> Option<Shared> {
    lock(registry()).get(&handle).map(|entry| entry.shared.clone())
}

thread_local! {
    static SCRATCH: RefCell<CString> = RefCell::new(CString::new("").unwrap());
    static OPEN_ERROR: RefCell<CString> = RefCell::new(CString::new("").unwrap());
}

fn sanitize(text: &str) -> CString {
    let cleaned: String = text
        .chars()
        .map(|ch| if ch == '\0' { ' ' } else { ch })
        .collect();
    CString::new(cleaned).unwrap_or_else(|_| CString::new("").unwrap())
}

fn set_scratch(text: &str) -> *const c_char {
    let value = sanitize(text);
    SCRATCH.with(|cell| {
        *cell.borrow_mut() = value;
        cell.borrow().as_ptr()
    })
}

fn set_open_error(text: impl Into<String>) {
    let value = sanitize(&text.into());
    OPEN_ERROR.with(|cell| *cell.borrow_mut() = value);
}

unsafe fn cstr_to_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    CStr::from_ptr(ptr).to_str().ok().map(str::to_string)
}

/// Open a window and return a handle, or `0` on failure.
///
/// On failure `cancan_last_error(0)` returns a description. The call waits
/// until the window is ready (or failed to start) before returning.
///
/// Requires a graphical display (X11/Wayland on Linux). On a headless machine
/// the window cannot start and this returns `0`.
#[no_mangle]
pub extern "C" fn cancan_open(title: *const c_char, width: i64, height: i64) -> i64 {
    let title = unsafe { cstr_to_string(title) }
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "Cancan UI".to_string());
    let width = if width > 0 {
        width.clamp(160, 10_000) as u32
    } else {
        640
    };
    let height = if height > 0 {
        height.clamp(120, 10_000) as u32
    } else {
        480
    };

    let shared: Shared = Arc::new((
        Mutex::new(BridgeState {
            tree_json: None,
            events: Vec::new(),
            closed: false,
            error: None,
            last_error: None,
            egui_ctx: None,
            ready: false,
        }),
        Condvar::new(),
    ));

    let thread_shared = shared.clone();
    let thread_title = title.clone();
    let spawn = thread::Builder::new()
        .name("cancan-ui-window".to_string())
        .spawn(move || {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_window_thread(thread_title, width, height, thread_shared.clone());
            }));
            if outcome.is_err() {
                let (state_lock, cvar) = &*thread_shared;
                {
                    let mut state = lock(state_lock);
                    if state.error.is_none() {
                        state.error = Some("window thread panicked".to_string());
                    }
                    state.closed = true;
                    state.ready = true;
                }
                cvar.notify_all();
            }
        });
    let join = match spawn {
        Ok(join) => join,
        Err(err) => {
            set_open_error(format!("failed to spawn window thread: {err}"));
            return 0;
        }
    };

    let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    lock(registry()).insert(
        handle,
        AppEntry {
            shared: shared.clone(),
            thread: Some(join),
        },
    );

    let (state_lock, cvar) = &*shared;
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut state = lock(state_lock);
    while !state.ready {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let (next, timeout) = cvar
            .wait_timeout(state, deadline - now)
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state = next;
        if timeout.timed_out() {
            break;
        }
    }

    let failure = if let Some(err) = state.error.clone() {
        Some(format!("failed to open window: {err}"))
    } else if !state.ready {
        state.closed = true;
        if let Some(ctx) = state.egui_ctx.clone() {
            ctx.request_repaint();
        }
        Some("timed out waiting for the window to open".to_string())
    } else {
        None
    };
    drop(state);

    if let Some(message) = failure {
        set_open_error(message);
        lock(registry()).remove(&handle);
        return 0;
    }
    handle
}

/// Send a JSON UI tree to the window. Returns `0` on success, `-1` for an
/// unknown handle and `-2` when the JSON is invalid.
#[no_mangle]
pub extern "C" fn cancan_render(handle: i64, tree_json: *const c_char) -> i64 {
    let Some(json) = (unsafe { cstr_to_string(tree_json) }) else {
        return -2;
    };
    let parse_error = match Element::from_json(&json) {
        Ok(_) => None,
        Err(err) => Some(err.to_string()),
    };
    let Some(shared) = shared_of(handle) else {
        return -1;
    };
    let (state_lock, _) = &*shared;
    let ctx = {
        let mut state = lock(state_lock);
        if let Some(err) = parse_error {
            state.last_error = Some(err);
            return -2;
        }
        state.tree_json = Some(json);
        state.last_error = None;
        state.egui_ctx.clone()
    };
    if let Some(ctx) = ctx {
        ctx.request_repaint();
    }
    0
}

/// Drain pending interaction events as a JSON array string (`[]` if none).
#[no_mangle]
pub extern "C" fn cancan_poll(handle: i64) -> *const c_char {
    let Some(shared) = shared_of(handle) else {
        return set_scratch("[]");
    };
    let (state_lock, _) = &*shared;
    let events = {
        let mut state = lock(state_lock);
        std::mem::take(&mut state.events)
    };
    let json = serde_json::to_string(&events).unwrap_or_else(|_| "[]".to_string());
    set_scratch(&json)
}

/// Returns `1` while the window is alive, `0` otherwise.
#[no_mangle]
pub extern "C" fn cancan_is_open(handle: i64) -> i64 {
    let Some(shared) = shared_of(handle) else {
        return 0;
    };
    let (state_lock, _) = &*shared;
    let state = lock(state_lock);
    i64::from(!state.closed && state.error.is_none())
}

/// Request the window to close, wait for its thread and release the handle.
#[no_mangle]
pub extern "C" fn cancan_close(handle: i64) -> i64 {
    let entry = lock(registry()).remove(&handle);
    let Some(mut entry) = entry else {
        return 0;
    };
    let ctx = {
        let (state_lock, _) = &*entry.shared;
        let mut state = lock(state_lock);
        state.closed = true;
        state.egui_ctx.clone()
    };
    if let Some(ctx) = ctx {
        ctx.request_repaint();
    }
    if let Some(thread) = entry.thread.take() {
        let _ = thread.join();
    }
    1
}

/// Last error message for a handle (or for `cancan_open` when `handle == 0`).
#[no_mangle]
pub extern "C" fn cancan_last_error(handle: i64) -> *const c_char {
    if handle == 0 {
        return OPEN_ERROR.with(|cell| cell.borrow().as_ptr());
    }
    let Some(shared) = shared_of(handle) else {
        return set_scratch("");
    };
    let (state_lock, _) = &*shared;
    let state = lock(state_lock);
    let message = state
        .last_error
        .clone()
        .or_else(|| state.error.clone())
        .unwrap_or_default();
    drop(state);
    set_scratch(&message)
}

/// Version string of the loaded cancan-ui library.
#[no_mangle]
pub extern "C" fn cancan_version() -> *const c_char {
    set_scratch(VERSION)
}

fn run_window_thread(title: String, width: u32, height: u32, shared: Shared) {
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([width as f32, height as f32])
        .with_min_inner_size([320.0, 240.0])
        .with_title(title.clone());
    let mut native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    // Mellow calls cancan_open from its main thread, so the window thread is a
    // background thread. winit requires an explicit opt-in for that on Linux.
    #[cfg(target_os = "linux")]
    {
        native_options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::wayland::EventLoopBuilderExtWayland;
            use winit::platform::x11::EventLoopBuilderExtX11;
            EventLoopBuilderExtX11::with_any_thread(builder, true);
            EventLoopBuilderExtWayland::with_any_thread(builder, true);
        }));
    }
    let creator_shared = shared.clone();
    let result = eframe::run_native(
        &title,
        native_options,
        Box::new(move |cc| {
            configure_style(&cc.egui_ctx);
            let (state_lock, cvar) = &*creator_shared;
            {
                let mut state = lock(state_lock);
                state.egui_ctx = Some(cc.egui_ctx.clone());
                state.ready = true;
            }
            cvar.notify_all();
            Ok(Box::new(BridgeApp {
                shared: creator_shared.clone(),
            }))
        }),
    );

    let (state_lock, cvar) = &*shared;
    {
        let mut state = lock(state_lock);
        if let Err(err) = result {
            if state.error.is_none() {
                state.error = Some(err.to_string());
            }
        }
        state.closed = true;
        state.ready = true;
    }
    cvar.notify_all();
}

struct BridgeApp {
    shared: Shared,
}

impl eframe::App for BridgeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (json, closed) = {
            let (state_lock, _) = &*self.shared;
            let state = lock(state_lock);
            (state.tree_json.clone(), state.closed)
        };
        if closed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if ctx.input(|input| input.viewport().close_requested()) {
            let (state_lock, _) = &*self.shared;
            let mut state = lock(state_lock);
            if !state.closed {
                state.closed = true;
                state.events.push(UiEvent::Close);
            }
        }

        let mut events = Vec::new();
        match json {
            Some(text) => match Element::from_json(&text) {
                Ok(mut tree) => {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().fill(PANEL_FILL))
                        .show(ui, |ui| {
                            render_element(ui, &mut tree, &mut events);
                        });
                }
                Err(err) => {
                    egui::CentralPanel::default().show(ui, |ui| {
                        ui.colored_label(
                            egui::Color32::from_rgb(0xb0, 0x30, 0x30),
                            format!("cancan-ui: invalid tree JSON: {err}"),
                        );
                    });
                }
            },
            None => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(PANEL_FILL))
                    .show(ui, |_ui| {});
            }
        }

        if !events.is_empty() {
            let (state_lock, _) = &*self.shared;
            let mut state = lock(state_lock);
            state.events.extend(events);
        }
    }
}
