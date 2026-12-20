#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
#[cfg(all(
    feature = "distribution",
    any(target_os = "macos", target_os = "windows")
))]
mod branding;
mod model;
mod motion;
mod theme;
mod updates;

use eframe::egui;
use std::sync::Arc;

// An empty icon tells eframe to leave the macOS bundle icon in place.
// Omitting the icon entirely would make eframe use its own default icon.
#[cfg(target_os = "macos")]
fn app_icon() -> egui::IconData {
    egui::IconData::default()
}

#[cfg(not(target_os = "macos"))]
fn app_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../assets/study-bloom-128.png"))
        .expect("embedded Study Bloom icon")
        .into_rgba8();
    egui::IconData {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    }
}

fn main() -> eframe::Result {
    #[cfg(all(
        feature = "distribution",
        any(target_os = "macos", target_os = "windows")
    ))]
    branding::refresh_installed_icon();
    #[cfg(feature = "store-art")]
    let capture = std::env::args_os()
        .skip(1)
        .collect::<Vec<_>>()
        .windows(2)
        .find(|args| args[0] == "--store-art")
        .map(|args| std::path::PathBuf::from(&args[1]));
    #[cfg(not(feature = "store-art"))]
    let capture: Option<std::path::PathBuf> = None;
    let size = if capture.is_some() {
        [1440.0, 810.0]
    } else {
        [1180.0, 800.0]
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size([900.0, 620.0])
            .with_icon(Arc::new(app_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "Study Bloom",
        options,
        Box::new(|cc| {
            theme::install(&cc.egui_ctx);
            #[cfg(feature = "store-art")]
            if let Some(path) = capture {
                return Ok(Box::new(app::StudyBloom::for_store_art(&cc.egui_ctx, path)));
            }
            Ok(Box::new(app::StudyBloom::new(&cc.egui_ctx)))
        }),
    )
}
