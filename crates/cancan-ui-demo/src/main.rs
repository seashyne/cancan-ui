use cancan_ui::prelude::*;

fn app(ctx: &mut Ctx) -> Element {
    let count: i64 = ctx.state("count", 0);
    let name: String = ctx.state("name", String::new());
    let agreed: bool = ctx.state("agreed", false);
    let volume: i64 = ctx.state("volume", 30);

    let greeting = if name.trim().is_empty() {
        "Hello!".to_string()
    } else {
        format!("Hello, {}!", name.trim())
    };

    screen([
        text("Cancan UI")
            .font_size(28.0)
            .bold(true)
            .foreground(Color::rgb(0x1f, 0x29, 0x37)),
        text(format!("Counter: {count}")).font_size(18.0),
        row([
            button("dec", "-1").on_click(|ctx| {
                ctx.update("count", |value: &mut i64| *value -= 1);
            }),
            button("inc", "+1").on_click(|ctx| {
                ctx.update("count", |value: &mut i64| *value += 1);
            }),
            button("reset", "Reset").on_click(|ctx| ctx.set("count", 0i64)),
        ])
        .gap(8.0),
        progress(count.clamp(0, 100) as f64),
        divider(),
        panel([
            text("Profile").bold(true),
            text_input("name", &name)
                .placeholder("Your name")
                .on_change(|ctx, value| {
                    if let ChangeValue::Text(text) = value {
                        ctx.set("name", text);
                    }
                }),
            text(greeting),
            checkbox("agree", "I agree", agreed).on_change(|ctx, value| {
                if let ChangeValue::Bool(checked) = value {
                    ctx.set("agreed", checked);
                }
            }),
            text(if agreed { "Agreed" } else { "Not agreed yet" }),
            slider("volume", volume as f64, 0.0, 100.0).on_change(|ctx, value| {
                if let ChangeValue::Number(number) = value {
                    ctx.set("volume", number.round() as i64);
                }
            }),
            text(format!("Volume: {volume}")),
        ])
        .gap(8.0),
    ])
    .padding(20.0)
    .gap(12.0)
}

fn main() {
    let options = DesktopOptions::new("Cancan UI — Counter Demo", 560, 640);
    if let Err(err) = run_desktop(options, app) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
