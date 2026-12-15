mod app;
mod board;

use std::fs;

use gpui::{prelude::*, px, size, App, Bounds, Focusable, WindowBounds, WindowOptions};
use gpui_platform::application;

use crate::app::ChessApp;

fn load_initial_pgn() -> Option<Result<String, String>> {
    let path = std::env::args().nth(1)?;
    Some(fs::read_to_string(&path).map_err(|error| format!("Could not read {path}: {error}")))
}

fn main() {
    application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(1120.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("Chess Thing");
                let view = cx.new(|cx| ChessApp::new(cx, load_initial_pgn()));
                view.focus_handle(cx).focus(window, cx);
                view
            },
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
