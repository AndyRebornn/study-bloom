use crate::theme::{BLUE, BORDER, INK, WHITE};
use eframe::egui::{self, Color32, CursorIcon, FontId, Id, Response, Sense, Stroke, Ui, Widget};

const MOTION: &str = "study-bloom-motion";

pub fn configure(ctx: &egui::Context, reduced: bool) {
    ctx.data_mut(|data| data.insert_temp(Id::new(MOTION), !reduced));
    ctx.style_mut(|style| style.animation_time = if reduced { 0.0 } else { 0.22 });
}

pub fn animate(ui: &Ui, id: Id, target: bool) -> f32 {
    let enabled = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(Id::new(MOTION)))
        .unwrap_or(true);
    if enabled {
        ui.ctx().animate_bool_with_time(id, target, 0.18)
    } else if target {
        1.0
    } else {
        0.0
    }
}

pub fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn enter(ui: &mut Ui, progress: f32) {
    ui.multiply_opacity(0.35 + 0.65 * progress);
    ui.add_space(8.0 * (1.0 - progress));
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

#[derive(Clone, Copy)]
pub enum Kind {
    Primary,
    Secondary,
    Hero,
    Danger,
}

pub struct MotionButton<'a> {
    text: &'a str,
    kind: Kind,
}

impl<'a> MotionButton<'a> {
    pub fn new(text: &'a str, kind: Kind) -> Self {
        Self { text, kind }
    }
}

impl Widget for MotionButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (base, hover, pressed, text, border, size) = match self.kind {
            Kind::Primary => (
                BLUE,
                Color32::from_rgb(25, 82, 196),
                Color32::from_rgb(20, 67, 163),
                WHITE,
                BLUE,
                14.0,
            ),
            Kind::Secondary => (
                WHITE,
                Color32::from_rgb(232, 241, 255),
                Color32::from_rgb(215, 231, 255),
                INK,
                BORDER,
                13.0,
            ),
            Kind::Hero => (
                WHITE,
                Color32::from_rgb(228, 242, 255),
                Color32::from_rgb(207, 230, 255),
                INK,
                WHITE,
                14.0,
            ),
            Kind::Danger => (
                Color32::from_rgb(173, 49, 52),
                Color32::from_rgb(150, 36, 40),
                Color32::from_rgb(125, 29, 33),
                WHITE,
                Color32::from_rgb(173, 49, 52),
                14.0,
            ),
        };
        let galley =
            ui.painter()
                .layout_no_wrap(self.text.to_owned(), FontId::proportional(size), text);
        let desired = galley.size() + egui::vec2(26.0, 18.0);
        let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
        let over = animate(ui, response.id.with("hover"), response.hovered());
        let down = animate(
            ui,
            response.id.with("press"),
            response.is_pointer_button_down_on(),
        );
        let fill = mix(mix(base, hover, over), pressed, down);
        let fill = if response.enabled() {
            fill
        } else {
            mix(fill, BORDER, 0.55)
        };
        let painted = rect.shrink(down * 1.5);
        if over > 0.0 && response.enabled() {
            ui.painter().rect_filled(
                painted.translate(egui::vec2(0.0, 2.0 * over)),
                10,
                Color32::from_rgba_unmultiplied(25, 75, 145, (25.0 * over) as u8),
            );
        }
        ui.painter().rect_filled(painted, 10, fill);
        ui.painter().rect_stroke(
            painted,
            10,
            Stroke::new(
                if response.has_focus() {
                    2.0_f32
                } else {
                    1.0_f32
                },
                border,
            ),
            egui::StrokeKind::Inside,
        );
        ui.painter()
            .galley(painted.center() - galley.size() * 0.5, galley, text);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
