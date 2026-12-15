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

fn has_window_environment() -> bool {
    ["WAYLAND_DISPLAY", "DISPLAY"]
        .into_iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

fn main() {
    env_logger::init();

    if std::env::var_os("GPUI_HEADLESS").is_some() {
        eprintln!("Chess Thing is a desktop application and cannot run with GPUI_HEADLESS set.");
        eprintln!("Unset GPUI_HEADLESS and run it from a graphical session.");
        std::process::exit(1);
    }

    if !has_window_environment() {
        eprintln!("Chess Thing did not find a display server in this shell.");
        eprintln!("GPUI starts headless when both DISPLAY and WAYLAND_DISPLAY are missing,");
        eprintln!("so the process can run without ever showing a window.");
        eprintln!("Run this from a terminal inside your desktop session, or set DISPLAY");
        eprintln!("(X11) / WAYLAND_DISPLAY and XDG_RUNTIME_DIR (Wayland), then retry.");
        std::process::exit(1);
    }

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
