#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod game;
mod platform;
mod story;
mod ui;

use macroquad::prelude::*;
use ui::App;

fn application_icon() -> Option<macroquad::miniquad::conf::Icon> {
    // Cocoa receives the full multi-resolution ICNS on the UI thread after startup.
    #[cfg(target_os = "macos")]
    {
        None
    }
    #[cfg(not(target_os = "macos"))]
    Some(macroquad::miniquad::conf::Icon {
        small: *include_bytes!("../assets/branding/app-icon-16.rgba"),
        medium: *include_bytes!("../assets/branding/app-icon-32.rgba"),
        big: *include_bytes!("../assets/branding/app-icon-64.rgba"),
    })
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Cardfight!! Vanguard — Limit Break / Break Ride".into(),
        window_width: 1440,
        window_height: 960,
        window_resizable: true,
        high_dpi: true,
        icon: application_icon(),
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    platform::install_application_icon();
    let mut app = App::load().await;
    loop {
        app.draw();
        next_frame().await;
    }
}
