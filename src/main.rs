#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod export;
mod i18n;
mod khmer;
mod model;
mod preferences;
mod theme;
mod status_update;
mod store;
mod vault;
mod views;

fn main() -> eframe::Result {
    eframe::run_native(
        "Daily Work Tracker",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1160.0, 750.0])
                .with_min_inner_size([640.0, 480.0]),
            ..Default::default()
        },
        Box::new(|context| Ok(Box::new(app::Tracker::new(context)))),
    )
}
