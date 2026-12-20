use crate::model::Tint;
use eframe::egui::{
    self, pos2, vec2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Mesh,
    Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2,
};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(244, 248, 255);
pub const WHITE: Color32 = Color32::from_rgb(255, 255, 255);
pub const INK: Color32 = Color32::from_rgb(24, 43, 76);
pub const MUTED: Color32 = Color32::from_rgb(90, 110, 142);
pub const BORDER: Color32 = Color32::from_rgb(216, 228, 245);
pub const BLUE: Color32 = Color32::from_rgb(39, 101, 218);
pub const DARK: Color32 = Color32::from_rgb(15, 35, 70);
pub const SIDE_TEXT: Color32 = Color32::from_rgb(190, 208, 235);
pub const PALE_BLUE: Color32 = Color32::from_rgb(225, 237, 255);

pub fn serif(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Fraunces".into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/inter.ttf"))),
    );
    fonts.font_data.insert(
        "Fraunces".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fraunces.ttf"
        ))),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".into());
    fonts
        .families
        .insert(FontFamily::Name("Fraunces".into()), vec!["Fraunces".into()]);
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.override_text_color = Some(INK);
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = WHITE;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.inactive.bg_fill = PALE_BLUE;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, INK);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(208, 226, 255);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(187, 214, 255);
    style.visuals.selection.bg_fill = BLUE;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, WHITE);
    style.spacing.item_spacing = vec2(10.0, 10.0);
    style.spacing.button_padding = vec2(13.0, 8.0);
    ctx.set_style(style);
}

pub fn tint_colors(tint: Tint) -> (Color32, Color32) {
    match tint {
        Tint::Blue => (
            Color32::from_rgb(39, 101, 218),
            Color32::from_rgb(225, 237, 255),
        ),
        Tint::Cyan => (
            Color32::from_rgb(0, 126, 171),
            Color32::from_rgb(218, 243, 252),
        ),
        Tint::Teal => (
            Color32::from_rgb(0, 124, 132),
            Color32::from_rgb(216, 244, 241),
        ),
        Tint::Indigo => (
            Color32::from_rgb(76, 80, 182),
            Color32::from_rgb(232, 234, 255),
        ),
        Tint::Amber => (
            Color32::from_rgb(164, 100, 19),
            Color32::from_rgb(255, 241, 211),
        ),
    }
}

pub fn surface() -> egui::Frame {
    egui::Frame::new()
        .fill(WHITE)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(16)
        .inner_margin(egui::Margin::same(18))
}

#[derive(Clone, Copy)]
pub enum Icon {
    Grid,
    Book,
    Cards,
    Clock,
    Settings,
    Arrow,
    Check,
    Calendar,
    Flame,
    Rotate,
    Edit,
    Trash,
    Leaf,
}

fn point(rect: Rect, x: f32, y: f32) -> Pos2 {
    pos2(
        rect.left() + rect.width() * x / 24.0,
        rect.top() + rect.height() * y / 24.0,
    )
}

pub fn icon(p: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let scale = rect.width().min(rect.height()) / 24.0;
    let stroke = Stroke::new(1.7 * scale, color);
    let line = |coords: &[(f32, f32)]| {
        p.add(Shape::line(
            coords.iter().map(|&(x, y)| point(rect, x, y)).collect(),
            stroke,
        ));
    };
    let circle = |x, y, r| {
        p.circle_stroke(point(rect, x, y), r * scale, stroke);
    };
    let box_at = |x1, y1, x2, y2, radius: u8| {
        p.rect_stroke(
            Rect::from_min_max(point(rect, x1, y1), point(rect, x2, y2)),
            CornerRadius::same(radius),
            stroke,
            StrokeKind::Inside,
        );
    };
    match icon {
        Icon::Grid => {
            for (x, y) in [(3.0, 3.0), (13.0, 3.0), (3.0, 13.0), (13.0, 13.0)] {
                box_at(x, y, x + 8.0, y + 8.0, 2);
            }
        }
        Icon::Book => {
            line(&[
                (12., 6.),
                (8., 4.),
                (3., 4.),
                (3., 18.),
                (8., 18.),
                (12., 20.),
                (16., 18.),
                (21., 18.),
                (21., 4.),
                (16., 4.),
                (12., 6.),
                (12., 20.),
            ]);
        }
        Icon::Cards => {
            box_at(6., 6., 21., 21., 3);
            line(&[(17., 3.), (5., 3.), (3., 5.), (3., 17.)]);
            line(&[(10., 11.), (17., 11.)]);
            line(&[(10., 15.), (15., 15.)]);
        }
        Icon::Clock => {
            circle(12., 12., 9.);
            line(&[(12., 6.), (12., 12.), (16., 15.)]);
        }
        Icon::Settings => {
            circle(12., 12., 7.);
            circle(12., 12., 2.5);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                line(&[
                    (12. + a.cos() * 7., 12. + a.sin() * 7.),
                    (12. + a.cos() * 10., 12. + a.sin() * 10.),
                ]);
            }
        }
        Icon::Arrow => {
            line(&[(4., 12.), (19., 12.), (13., 6.)]);
            line(&[(19., 12.), (13., 18.)]);
        }
        Icon::Check => line(&[(4., 12.), (9., 17.), (20., 6.)]),
        Icon::Calendar => {
            box_at(3., 5., 21., 21., 3);
            line(&[(3., 10.), (21., 10.)]);
            line(&[(8., 3.), (8., 7.)]);
            line(&[(16., 3.), (16., 7.)]);
        }
        Icon::Flame => line(&[
            (12., 21.),
            (6., 19.),
            (4., 14.),
            (6., 9.),
            (10., 12.),
            (11., 4.),
            (16., 8.),
            (20., 14.),
            (18., 19.),
            (12., 21.),
        ]),
        Icon::Rotate => {
            line(&[(4., 9.), (4., 3.)]);
            line(&[(4., 9.), (10., 9.)]);
            line(&[
                (5., 8.),
                (8., 5.),
                (14., 4.),
                (19., 7.),
                (21., 12.),
                (19., 17.),
                (15., 20.),
                (9., 20.),
                (5., 17.),
            ]);
        }
        Icon::Edit => {
            line(&[
                (4., 20.),
                (5., 15.),
                (16., 4.),
                (20., 8.),
                (9., 19.),
                (4., 20.),
            ]);
            line(&[(13., 7.), (17., 11.)]);
        }
        Icon::Trash => {
            line(&[(4., 7.), (20., 7.)]);
            line(&[(9., 4.), (15., 4.)]);
            line(&[(6., 7.), (7., 20.), (17., 20.), (18., 7.)]);
            line(&[(10., 10.), (10., 17.)]);
            line(&[(14., 10.), (14., 17.)]);
        }
        Icon::Leaf => {
            line(&[
                (5., 19.),
                (4., 13.),
                (7., 7.),
                (19., 4.),
                (20., 12.),
                (16., 18.),
                (9., 20.),
                (5., 19.),
            ]);
            line(&[(4., 21.), (15., 10.)]);
        }
    }
}

fn ellipse(p: &Painter, center: Pos2, rx: f32, ry: f32, angle: f32, fill: Color32, stroke: Stroke) {
    let (sin, cos) = angle.sin_cos();
    let points = (0..32)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 32.0;
            let (x, y) = (rx * a.cos(), ry * a.sin());
            center + vec2(x * cos - y * sin, x * sin + y * cos)
        })
        .collect();
    p.add(Shape::convex_polygon(points, fill, stroke));
}

pub fn bloom_mark(p: &Painter, rect: Rect, light: bool) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let petal = if light {
        Color32::from_rgb(157, 211, 255)
    } else {
        BLUE
    };
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0 - std::f32::consts::FRAC_PI_2;
        ellipse(
            p,
            c + vec2(a.cos(), a.sin()) * r * 0.52,
            r * 0.44,
            r * 0.24,
            a,
            petal,
            Stroke::NONE,
        );
    }
    p.circle_filled(c, r * 0.17, if light { WHITE } else { DARK });
}

pub fn blue_gradient(p: &Painter, rect: Rect, radius: f32) {
    let left = Color32::from_rgb(27, 68, 166);
    let right = Color32::from_rgb(42, 133, 234);
    let color_at = |x: f32| {
        let t = ((x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        Color32::from_rgb(
            (left.r() as f32 * (1.0 - t) + right.r() as f32 * t) as u8,
            (left.g() as f32 * (1.0 - t) + right.g() as f32 * t) as u8,
            (left.b() as f32 * (1.0 - t) + right.b() as f32 * t) as u8,
        )
    };
    let centers = [
        pos2(rect.right() - radius, rect.top() + radius),
        pos2(rect.right() - radius, rect.bottom() - radius),
        pos2(rect.left() + radius, rect.bottom() - radius),
        pos2(rect.left() + radius, rect.top() + radius),
    ];
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.center(), color_at(rect.center().x));
    for (corner, c) in centers.iter().enumerate() {
        for step in 0..=8 {
            let a = (corner as f32 * 0.5 - 0.5 + step as f32 / 16.0) * std::f32::consts::PI;
            let v = *c + vec2(a.cos(), a.sin()) * radius;
            mesh.colored_vertex(v, color_at(v.x));
        }
    }
    let n = mesh.vertices.len() as u32;
    for i in 1..n {
        mesh.add_triangle(0, i, if i + 1 == n { 1 } else { i + 1 });
    }
    p.add(Shape::mesh(mesh));
}

pub fn hero_art(p: &Painter, rect: Rect) {
    let scale = (rect.width() / 320.0).min(rect.height() / 190.0);
    let origin = rect.center() - Vec2::new(160.0, 95.0) * scale;
    let at = |x, y| origin + vec2(x, y) * scale;
    let ink = Color32::from_rgb(17, 58, 140);
    let pale = Color32::from_rgb(209, 235, 255);
    let sky = Color32::from_rgb(117, 200, 255);
    let soft = Color32::from_rgba_unmultiplied(201, 231, 255, 72);
    let outline = Stroke::new(1.5 * scale, ink);
    p.circle_stroke(at(181., 91.), 72. * scale, Stroke::new(1.2 * scale, soft));
    p.circle_stroke(at(181., 91.), 86. * scale, Stroke::new(0.8 * scale, soft));
    for (x, y, r) in [
        (32., 39., 2.),
        (50., 74., 1.6),
        (276., 37., 2.5),
        (293., 100., 1.8),
        (260., 13., 1.8),
        (36., 133., 1.8),
    ] {
        p.circle_filled(at(x, y), r * scale, pale);
    }
    let poly = |coords: &[(f32, f32)], fill: Color32| {
        p.add(Shape::convex_polygon(
            coords.iter().map(|&(x, y)| at(x, y)).collect(),
            fill,
            outline,
        ));
    };
    poly(
        &[
            (44., 134.),
            (111., 128.),
            (164., 144.),
            (218., 128.),
            (280., 136.),
            (280., 153.),
            (217., 147.),
            (164., 165.),
            (109., 148.),
            (44., 151.),
        ],
        ink,
    );
    poly(
        &[
            (50., 128.),
            (108., 123.),
            (164., 140.),
            (219., 122.),
            (273., 130.),
            (273., 143.),
            (217., 138.),
            (164., 156.),
            (109., 139.),
            (50., 142.),
        ],
        pale,
    );
    poly(
        &[
            (50., 127.),
            (105., 115.),
            (164., 137.),
            (164., 150.),
            (109., 133.),
            (50., 138.),
        ],
        Color32::from_rgb(158, 214, 255),
    );
    poly(
        &[
            (164., 137.),
            (218., 115.),
            (273., 129.),
            (273., 139.),
            (219., 133.),
            (164., 150.),
        ],
        sky,
    );
    p.line_segment([at(164., 137.), at(164., 149.)], outline);
    let stem = Stroke::new(3.0 * scale, pale);
    p.add(Shape::line(
        vec![at(164., 136.), at(166., 115.), at(173., 91.), at(183., 64.)],
        stem,
    ));
    for (x, y, rx, ry, angle) in [
        (153., 109., 17., 6., 0.55),
        (187., 99., 17., 6., -0.55),
        (164., 91., 14., 5., 0.7),
    ] {
        ellipse(p, at(x, y), rx * scale, ry * scale, angle, sky, outline);
    }
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0 - 0.4;
        let c = at(184., 57.) + vec2(a.cos(), a.sin()) * 17. * scale;
        ellipse(p, c, 15. * scale, 8. * scale, a, pale, outline);
    }
    p.circle_filled(at(184., 57.), 7. * scale, Color32::from_rgb(255, 205, 103));
    p.circle_stroke(at(184., 57.), 7. * scale, outline);
}
