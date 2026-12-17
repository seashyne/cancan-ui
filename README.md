# cancan-ui

Declarative desktop UI framework for **Rust** with a **Mellow** binding over a C ABI.

- Build UIs as plain functions returning an `Element` tree.
- Keep state in `Ctx` — no macros, no `unsafe` in user code.
- Render natively with a real desktop window (egui/eframe).
- Test headlessly with `Harness` and normalized JSON `UiTree`s.
- Use the same core from Mellow through the shared library (`libcancan_ui.so`).

## Repository layout

```
crates/cancan-ui         Rust core library (rlib + cdylib)
crates/cancan-ui-demo    Native counter demo
crates/cancan-ui/tests   Headless tests
packages/cancan-ui       Mellow package (ffi bindings + widget builders)
mellow_packages/         Local Mellow registry (created by `mellow pkg publish`)
```

## Rust

```rust
use cancan_ui::prelude::*;

fn app(ctx: &mut Ctx) -> Element {
    let count: i64 = ctx.state("count", 0);
    screen([
        text(format!("Count: {count}")).font_size(20.0),
        row([
            button("dec", "-1").on_click(|ctx| {
                ctx.update("count", |value: &mut i64| *value -= 1);
            }),
            button("inc", "+1").on_click(|ctx| {
                ctx.update("count", |value: &mut i64| *value += 1);
            }),
        ])
        .gap(8.0),
        progress((count.clamp(0, 10) * 10) as f64),
    ])
    .padding(20.0)
    .gap(12.0)
}

fn main() {
    run_desktop(DesktopOptions::new("Counter", 480, 320), app).unwrap();
}
```

Build and run the demo:

```sh
cargo build --release
./target/release/cancan-ui-demo
```

### Elements

`screen`, `column`, `row`, `panel`, `text`, `button`, `text_input`,
`checkbox`, `slider`, `progress`, `spacer`, `divider`.

Interactive widgets take an `id` and expose `.on_click(|ctx| ...)` or
`.on_change(|ctx, value| ...)`. Style methods: `.width()`, `.height()`,
`.size()`, `.grow()`, `.padding()`, `.padding_x()`, `.padding_y()`, `.gap()`,
`.background()`, `.foreground()`, `.border()`, `.radius()`, `.font_size()`,
`.bold()`, `.align()`, `.justify()`, `.center()`, `.placeholder()`.

### Headless testing

```rust
let mut harness = Harness::new(app);
assert!(harness.click("inc"));
assert_eq!(harness.tree().find("label").unwrap().prop_str("text"), Some("Count: 1"));
assert!(harness.change("name", "Mali"));
```

Run tests with `cargo test --workspace`.

## Mellow

The Mellow package loads `target/release/libcancan_ui.so` (override with the
`CANCAN_UI_LIB` environment variable). The Rust core owns the window; Mellow
owns the state and rebuilds a JSON tree whenever an event arrives.

```sh
cargo build --release
mellow pkg publish packages/cancan-ui
mellow run packages/cancan-ui/examples/counter.mellow
```

```mellow
use cancan-ui as ui

let app = ui.app_open("Demo", 560, 640, "target/release/libcancan_ui.so")
if app["handle"] == 0:
    print("failed:", ui.app_error(app))
else:
    let count = 0
    while ui.app_is_open(app):
        for event in ui.app_poll(app):
            if event["type"] == "click" and event["id"] == "inc":
                count += 1
        ui.app_render(app, ui.screen([
            ui.text("Counter: " + str(count), {"font_size": 18}),
            ui.row([ui.button("inc", "+1")], {"gap": 8}),
            ui.progress(count * 10)
        ], {"padding": 20, "gap": 12}))
        sleep_ms(16)
    ui.app_close(app)
```

### Lifecycle API

| Function | Description |
| --- | --- |
| `app_open(title, width, height, lib_path)` | Open a window, returns an app handle map (`handle == 0` on failure). |
| `app_is_open(app)` | `true` while the window is alive. |
| `app_poll(app)` | Drain interaction events as a list of maps. |
| `app_render(app, tree)` | Send a widget tree (`ui.screen(...)`) to the window. |
| `app_error(app)` | Last error message. |
| `app_version(app)` | Version of the loaded Rust library. |
| `app_close(app)` | Close the window and release the library handle. |

### Widget builders

`screen(children, style?)`, `column(children, style?)`, `row(children, style?)`,
`panel(children, style?)`, `text(content, style?)`, `button(id, label, style?)`,
`input(id, value, placeholder?, style?)`, `checkbox(id, label, checked, style?)`,
`slider(id, value, min, max, style?)`, `progress(value, style?)`,
`spacer(size?, style?)`, `divider(style?)`.

Style is a map with the same fields as the JSON `style` object (snake_case):
`width`, `height`, `grow`, `padding`, `padding_x`, `padding_y`, `gap`,
`background`, `foreground`, `border`, `border_width`, `radius`, `font_size`,
`bold`, `align`, `justify`. Colors accept hex (`#3b82f6`, `#fff`, `#rrggbbaa`)
or names (`white`, `black`, `red`, `blue`, `gray`, ...).

### Events

```json
{"type": "click", "id": "inc"}
{"type": "change", "id": "name", "value": "Mali"}
{"type": "change", "id": "agree", "value": true}
{"type": "change", "id": "volume", "value": 42.5}
{"type": "close"}
```

## Headless environments (no display)

Opening a window requires a graphical display:

- **Linux**: a reachable X11 or Wayland session (`DISPLAY` or `WAYLAND_DISPLAY`).
- **macOS / Windows**: a normal desktop session.

Without one (CI runners, SSH sessions, containers) the windowed path fails:

- `run_desktop(...)` returns `Err(...)`.
- `cancan_open(...)` returns `0`; `cancan_last_error(0)` describes the failure.
- From Mellow, `app_open(...)` returns a handle map with `handle == 0`. Always
  check `handle == 0` and read `ui.app_error(app)` before entering the loop.

Everything except the native window is display-independent: `Harness`,
`element_from_json` / `UiTree`, event serialization, and the headless renderer
tests all run without a display — this is what `cargo test --workspace` (and
CI) exercises.

> **Note:** `xvfb` is not needed for `cargo test --workspace`; the test suite
> runs headlessly without any display server. Xvfb is only for exercising the
> real windowed path on a machine without a display.

To run the windowed path on a headless Linux machine, use a virtual display
(`Xvfb`, package `xvfb`) and make sure a software Vulkan driver is installed
for eframe's wgpu renderer (Mesa lavapipe, package `mesa-vulkan-drivers`).
On Debian/Ubuntu:

```sh
sudo apt-get install -y xvfb mesa-vulkan-drivers
```

Then either use the `xvfb-run` wrapper or manage the display manually:

```sh
# Simplest: let xvfb-run pick a display and clean it up
xvfb-run -a ./target/release/cancan-ui-demo

# Or manage the virtual display manually
Xvfb :99 -screen 0 1280x800x24 &
XVFB_PID=$!
DISPLAY=:99 ./target/release/cancan-ui-demo
kill "$XVFB_PID"
```

If `WAYLAND_DISPLAY` is set (for example inside an existing Wayland session),
unset it so winit connects to the virtual X server instead of the real
compositor:

```sh
env -u WAYLAND_DISPLAY DISPLAY=:99 ./target/release/cancan-ui-demo
env -u WAYLAND_DISPLAY DISPLAY=:99 mellow run packages/cancan-ui/examples/counter.mellow
```

Under Xvfb, Mesa may print `DRI3 error` / `No DRI3 support detected` warnings;
these are harmless and rendering still works through software Vulkan (lavapipe).

## C ABI

Exported from `libcancan_ui.so` / `cancan_ui.dll`:

| Symbol | Signature | Notes |
| --- | --- | --- |
| `cancan_version` | `() -> const char*` | Version string. |
| `cancan_open` | `(title, width, height) -> i64` | Returns handle or `0` on failure. |
| `cancan_render` | `(handle, tree_json) -> i64` | `0` ok, `-1` bad handle, `-2` invalid JSON. |
| `cancan_poll` | `(handle) -> const char*` | JSON array of events. |
| `cancan_is_open` | `(handle) -> i64` | `1` while alive. |
| `cancan_close` | `(handle) -> i64` | Closes window and joins its thread. |
| `cancan_last_error` | `(handle) -> const char*` | Empty string if none; pass `0` for open errors. |

Returned strings are thread-local and valid until the next FFI call on the
same thread.

## Tree JSON

```json
{
  "type": "screen",
  "style": {"padding": 20, "gap": 12},
  "children": [
    {"type": "text", "props": {"text": "Hello"}, "style": {"font_size": 24, "bold": true}},
    {"type": "row", "style": {"gap": 8}, "children": [
      {"type": "button", "id": "inc", "props": {"label": "+1"}}
    ]},
    {"type": "panel", "children": [
      {"type": "text_input", "id": "name", "props": {"value": "", "placeholder": "Your name"}},
      {"type": "checkbox", "id": "agree", "props": {"label": "I agree", "checked": false}},
      {"type": "slider", "id": "volume", "props": {"value": 30, "min": 0, "max": 100}},
      {"type": "progress", "props": {"value": 40}}
    ]}
  ]
}
```

Type aliases accepted by the parser: `screen`/`window`/`app`,
`column`/`col`/`vstack`/`vertical`, `row`/`hstack`/`horizontal`,
`panel`/`frame`/`box`/`card`, `text`/`label`/`heading`,
`button`/`btn`, `input`/`text_input`/`textbox`, `checkbox`/`check`/`toggle`,
`slider`/`range`, `progress`/`progress_bar`/`bar`, `spacer`/`space`,
`divider`/`separator`/`hr`.
