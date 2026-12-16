#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod archive;
mod bulk;
mod clipboard;
mod explorer;
mod fsops;
mod git;
mod hash;
mod icons;
mod index;
mod settings;
mod shell;
mod sizes;
mod theme;
mod tools;
mod treemap;
mod ui;
mod update;
mod window;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result {
    let start = std::env::args_os().nth(1).map(PathBuf::from);
    let shot = app::Shot::from_env();
    if shot.is_none()
        && let Ok(exe) = std::env::current_exe()
    {
        explorer::migrate(&exe);
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Kexplorer")
        .with_icon(theme::icon())
        .with_decorations(false)
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([720.0, 420.0]);
    if shot.is_some() {
        viewport = viewport
            .with_position([-20000.0, -20000.0])
            .with_active(false)
            .with_taskbar(false);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Kexplorer",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, start, shot)))),
    )
}
