#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod model;
mod theme;
mod updates;

use eframe::egui;
use std::sync::Arc;

fn app_icon() -> egui::IconData {
    let size = 64_u32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - 31.5;
            let dy = y as f32 - 31.5;
            let mut petal = false;
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0 - std::f32::consts::FRAC_PI_2;
                let along = dx * a.cos() + dy * a.sin() - 13.0;
                let across = -dx * a.sin() + dy * a.cos();
                petal |= (along / 10.0).powi(2) + (across / 5.5).powi(2) < 1.0;
            }
            let pixel = if dx * dx + dy * dy < 16.0 {
                [255, 255, 255, 255]
            } else if petal {
                [157, 211, 255, 255]
            } else {
                [15, 35, 70, 255]
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 800.0])
            .with_min_inner_size([900.0, 620.0])
            .with_icon(Arc::new(app_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "Study Bloom",
        options,
        Box::new(|cc| {
            theme::install(&cc.egui_ctx);
            Ok(Box::new(app::StudyBloom::new()))
        }),
    )
}
