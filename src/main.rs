mod config;
mod engine;
mod input;
mod shared;
mod ui;

use eframe::egui;
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// Window icon (used by X11 window managers; Wayland uses the .desktop file's icon).
fn load_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../assets/icons/256x256.png"))
        .ok()?
        .into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let cfg = config::load();
    let shared = Arc::new(shared::Shared::new(cfg));

    engine::spawn(shared.clone());
    input::spawn_hotkey_listeners(shared.clone());

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([460.0, 700.0])
        .with_min_inner_size([420.0, 520.0])
        .with_app_id("apex-clicker-ultimate")
        .with_title("Apex Clicker Ultimate");
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let sh = shared.clone();
    let result = eframe::run_native(
        "Apex Clicker Ultimate",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(ui::ApexApp::new(sh)))
        }),
    );

    // Make sure the engine stops and the button is released on exit.
    shared.stop();
    shared.quit.store(true, Ordering::SeqCst);
    result
}
