mod app;
mod ssh;
mod terminal;
mod theme;
mod ui;

use gpui::{AppContext, Application, Bounds, WindowBounds, WindowOptions, px, size};
use log::info;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    info!("Starting Starship SSH v{}", env!("CARGO_PKG_VERSION"));

    Application::new().run(|cx: &mut gpui::App| {
        let bounds = Bounds::centered(None, size(px(1200.), px(800.)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(app::StarshipApp::new),
        )
        .expect("Failed to open window");
    });
}
