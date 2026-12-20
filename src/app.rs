use crate::{
    model::{self, Card, Data, Session, Subject, Tint},
    motion::{self, Kind, MotionButton},
    theme::*,
    updates::{self, State as UpdateState, Updater},
};
use chrono::{Datelike, Local, Utc};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, CursorIcon, FontId, Layout, Rect, RichText, Sense,
    Stroke, Ui,
};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Overview,
    Subjects,
    Cards,
    Focus,
    Settings,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Overview => "Prehľad",
            Self::Subjects => "Predmety",
            Self::Cards => "Kartičky",
            Self::Focus => "Sústredenie",
            Self::Settings => "Nastavenia",
        }
    }
    fn icon(self) -> Icon {
        match self {
            Self::Overview => Icon::Grid,
            Self::Subjects => Icon::Book,
            Self::Cards => Icon::Cards,
            Self::Focus => Icon::Clock,
            Self::Settings => Icon::Settings,
        }
    }
}

enum Confirmation {
    Subject(u64),
    Card(u64),
    Clear,
}

enum Dialog {
    Subject {
        id: Option<u64>,
        name: String,
        description: String,
        tint: Tint,
    },
    Card {
        id: Option<u64>,
        subject_id: Option<u64>,
        front: String,
        back: String,
    },
    Confirm(Confirmation),
}

struct FocusTimer {
    minutes: u32,
    remaining: f64,
    running: bool,
    last_tick: Instant,
    subject_id: Option<u64>,
}

impl Default for FocusTimer {
    fn default() -> Self {
        Self {
            minutes: 25,
            remaining: 1500.0,
            running: false,
            last_tick: Instant::now(),
            subject_id: None,
        }
    }
}

pub struct StudyBloom {
    data: Data,
    page: Page,
    dialog: Option<Dialog>,
    timer: FocusTimer,
    card_filter: Option<u64>,
    reviewing: bool,
    queue: VecDeque<u64>,
    revealed: bool,
    reviewed: usize,
    notice: Option<(String, Instant)>,
    save_blocked: bool,
    updater: Updater,
    restart_attempted: bool,
    brand: egui::TextureHandle,
    last_page: Page,
    page_started: Instant,
    dialog_started: Option<Instant>,
    review_started: Instant,
    motion_setting: Option<bool>,
    #[cfg(feature = "store-art")]
    capture: Option<ArtCapture>,
}

impl StudyBloom {
    pub fn new(ctx: &egui::Context) -> Self {
        let (data, notice, save_blocked) = match model::load() {
            Ok(Some(data)) => (data, None, false),
            Ok(None) => {
                let data = Data::examples();
                let notice = model::save(&data).err().map(|e| (e, Instant::now()));
                (data, notice, false)
            }
            Err(error) => (Data::empty(), Some((error, Instant::now())), true),
        };
        Self::from_data(ctx, data, notice, save_blocked)
    }

    fn from_data(
        ctx: &egui::Context,
        data: Data,
        notice: Option<(String, Instant)>,
        save_blocked: bool,
    ) -> Self {
        let updater = Updater::new(data.auto_check_updates && !cfg!(feature = "store"));
        let logo = image::load_from_memory(include_bytes!("../assets/study-bloom-128.png"))
            .expect("embedded Study Bloom icon")
            .into_rgba8();
        let brand = ctx.load_texture(
            "study-bloom-brand",
            egui::ColorImage::from_rgba_unmultiplied(
                [logo.width() as usize, logo.height() as usize],
                logo.as_raw(),
            ),
            egui::TextureOptions::LINEAR,
        );
        Self {
            data,
            page: Page::Overview,
            dialog: None,
            timer: FocusTimer::default(),
            card_filter: None,
            reviewing: false,
            queue: VecDeque::new(),
            revealed: false,
            reviewed: 0,
            notice,
            save_blocked,
            updater,
            restart_attempted: false,
            brand,
            last_page: Page::Overview,
            page_started: Instant::now() - Duration::from_secs(1),
            dialog_started: None,
            review_started: Instant::now(),
            motion_setting: None,
            #[cfg(feature = "store-art")]
            capture: None,
        }
    }

    fn notify(&mut self, message: impl Into<String>) {
        self.notice = Some((message.into(), Instant::now()));
    }

    fn persist(&mut self) -> bool {
        if self.save_blocked {
            self.notify("Ukladanie je pozastavené. Skontroluj údaje v nastaveniach.");
            false
        } else if let Err(error) = model::save(&self.data) {
            self.notify(error);
            false
        } else {
            true
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        if let Some((_, at)) = &self.notice {
            if at.elapsed() > Duration::from_secs(5) {
                self.notice = None;
            } else {
                ctx.request_repaint_after(Duration::from_secs(5));
            }
        }
        if !self.timer.running {
            return;
        }
        let now = Instant::now();
        self.timer.remaining = (self.timer.remaining
            - now.duration_since(self.timer.last_tick).as_secs_f64())
        .max(0.0);
        self.timer.last_tick = now;
        if self.timer.remaining <= 0.0 {
            self.timer.running = false;
            self.data.sessions.push(Session {
                at: Utc::now(),
                seconds: u64::from(self.timer.minutes) * 60,
                subject_id: self.timer.subject_id,
            });
            self.timer.remaining = f64::from(self.timer.minutes) * 60.0;
            if self.persist() {
                self.notify("Študijná relácia je dokončená.");
            }
        } else {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn start_timer(&mut self) {
        self.timer.last_tick = Instant::now();
        self.timer.running = true;
    }

    fn start_review(&mut self) {
        self.review_started = Instant::now();
        let now = Utc::now();
        self.queue = self
            .data
            .cards
            .iter()
            .filter(|c| c.due <= now && self.card_filter.map_or(true, |id| c.subject_id == id))
            .map(|c| c.id)
            .collect();
        self.revealed = false;
        self.reviewed = 0;
        if self.queue.is_empty() {
            self.notify("V tomto výbere nie sú kartičky na opakovanie.");
        } else {
            self.reviewing = true;
            self.page = Page::Cards;
        }
    }

    fn new_subject(&mut self) {
        self.dialog = Some(Dialog::Subject {
            id: None,
            name: String::new(),
            description: String::new(),
            tint: Tint::ALL[self.data.subjects.len() % Tint::ALL.len()],
        });
    }

    fn new_card(&mut self) {
        if self.data.subjects.is_empty() {
            self.notify("Najprv pridaj predmet.");
            self.new_subject();
        } else {
            self.dialog = Some(Dialog::Card {
                id: None,
                subject_id: self
                    .card_filter
                    .or_else(|| self.data.subjects.first().map(|s| s.id)),
                front: String::new(),
                back: String::new(),
            });
        }
    }

    fn confirm(&mut self, kind: Confirmation) {
        match kind {
            Confirmation::Subject(id) => {
                self.data.subjects.retain(|s| s.id != id);
                self.data.cards.retain(|c| c.subject_id != id);
                for session in &mut self.data.sessions {
                    if session.subject_id == Some(id) {
                        session.subject_id = None;
                    }
                }
                if self.card_filter == Some(id) {
                    self.card_filter = None;
                }
                if self.timer.subject_id == Some(id) {
                    self.timer.subject_id = None;
                }
                self.reviewing = false;
            }
            Confirmation::Card(id) => {
                self.data.cards.retain(|c| c.id != id);
                self.queue.retain(|c| *c != id);
            }
            Confirmation::Clear => {
                self.data = Data::empty();
                self.timer = FocusTimer::default();
                self.card_filter = None;
                self.reviewing = false;
                self.queue.clear();
                self.save_blocked = false;
            }
        }
        self.persist();
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("sidebar")
            .exact_width(232.0)
            .frame(
                egui::Frame::new()
                    .fill(DARK)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                    ui.painter().image(
                        self.brand.id(),
                        rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        WHITE,
                    );
                    ui.vertical(|ui| {
                        ui.add_space(1.0);
                        ui.label(
                            RichText::new("Study Bloom")
                                .size(20.0)
                                .strong()
                                .color(WHITE),
                        );
                        ui.label(
                            RichText::new("Študijný priestor")
                                .size(11.0)
                                .color(SIDE_TEXT),
                        );
                    });
                });
                ui.add_space(27.0);
                ui.label(
                    RichText::new("PRACOVNÝ PRIESTOR")
                        .size(10.0)
                        .strong()
                        .color(SIDE_TEXT),
                );
                ui.add_space(4.0);
                for page in [Page::Overview, Page::Subjects, Page::Cards, Page::Focus] {
                    if nav_item(
                        ui,
                        page,
                        self.page == page,
                        page == Page::Focus && self.timer.running,
                    ) {
                        self.page = page;
                    }
                }
                ui.add_space(14.0);
                if nav_item(ui, Page::Settings, self.page == Page::Settings, false) {
                    self.page = Page::Settings;
                }
                let bottom_space = (ui.available_height() - 154.0).max(16.0);
                ui.add_space(bottom_space);
                let today = self.data.minutes_on(Local::now().date_naive());
                let goal = u64::from(self.data.goal_minutes).max(1);
                egui::Frame::new()
                    .fill(Color32::from_rgb(27, 52, 94))
                    .corner_radius(14)
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Denný cieľ").size(13.0).strong().color(WHITE));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{today}/{goal} min"))
                                        .size(11.0)
                                        .color(SIDE_TEXT),
                                );
                            });
                        });
                        ui.add_space(5.0);
                        progress(
                            ui,
                            (today as f32 / goal as f32).min(1.0),
                            Color32::from_rgb(110, 190, 255),
                            Color32::from_rgb(48, 77, 120),
                        );
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                            icon(
                                ui.painter(),
                                r,
                                Icon::Flame,
                                Color32::from_rgb(110, 190, 255),
                            );
                            ui.label(
                                RichText::new(format!("Séria dní: {}", self.data.streak()))
                                    .size(11.0)
                                    .color(SIDE_TEXT),
                            );
                        });
                    });
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(9.0, 14.0), Sense::hover());
                    ui.painter()
                        .circle_filled(r.center(), 3.5, Color32::from_rgb(111, 219, 194));
                    ui.label(
                        RichText::new("Lokálny priestor")
                            .size(11.0)
                            .color(SIDE_TEXT),
                    );
                });
            });
    }
}

fn nav_item(ui: &mut Ui, page: Page, selected: bool, running: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let active = motion::animate(ui, response.id.with("selected"), selected);
    let hover = motion::animate(ui, response.id.with("hover"), response.hovered());
    let fill = motion::mix(
        motion::mix(DARK, Color32::from_rgb(28, 54, 96), hover),
        Color32::from_rgb(43, 82, 149),
        active,
    );
    ui.painter().rect_filled(rect, 10, fill);
    if active > 0.01 {
        ui.painter().rect_filled(
            Rect::from_center_size(
                pos2(rect.left() + 2.5, rect.center().y),
                vec2(3.0, 20.0 * active),
            ),
            2,
            Color32::from_rgb(115, 193, 255),
        );
    }
    let color = motion::mix(SIDE_TEXT, WHITE, active);
    icon(
        ui.painter(),
        Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), vec2(20.0, 20.0)),
        page.icon(),
        color,
    );
    ui.painter().text(
        pos2(rect.left() + 42.0, rect.center().y),
        Align2::LEFT_CENTER,
        page.title(),
        FontId::proportional(14.0),
        color,
    );
    if running {
        ui.painter().circle_filled(
            pos2(rect.right() - 14.0, rect.center().y),
            4.0,
            Color32::from_rgb(111, 219, 194),
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn progress(ui: &mut Ui, fraction: f32, foreground: Color32, background: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
    ui.painter().rect_filled(rect, 4, background);
    if fraction > 0.0 {
        let fill = Rect::from_min_size(
            rect.min,
            vec2(rect.width() * fraction.clamp(0.0, 1.0), rect.height()),
        );
        ui.painter().rect_filled(fill, 4, foreground);
    }
}

fn tile_icon(ui: &mut Ui, icon_kind: Icon, foreground: Color32, background: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui.painter().rect_filled(rect, 11, background);
    icon(
        ui.painter(),
        Rect::from_center_size(rect.center(), vec2(size * 0.52, size * 0.52)),
        icon_kind,
        foreground,
    );
}

fn primary(text: &str) -> MotionButton<'_> {
    MotionButton::new(text, Kind::Primary)
}

fn secondary(text: &str) -> MotionButton<'_> {
    MotionButton::new(text, Kind::Secondary)
}

fn icon_button(ui: &mut Ui, kind: Icon, label: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    let hover = motion::animate(ui, response.id.with("hover"), response.hovered());
    let down = motion::animate(
        ui,
        response.id.with("press"),
        response.is_pointer_button_down_on(),
    );
    ui.painter()
        .rect_filled(rect.shrink(down), 9, motion::mix(WHITE, PALE_BLUE, hover));
    ui.painter().rect_stroke(
        rect,
        9,
        Stroke::new(1.0_f32, BORDER),
        egui::StrokeKind::Inside,
    );
    icon(
        ui.painter(),
        Rect::from_center_size(rect.center(), vec2(16.0, 16.0)),
        kind,
        motion::mix(MUTED, BLUE, hover),
    );
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(label)
        .clicked()
}

fn date_label() -> String {
    let now = Local::now();
    let days = [
        "Pondelok", "Utorok", "Streda", "Štvrtok", "Piatok", "Sobota", "Nedeľa",
    ];
    let months = [
        "januára",
        "februára",
        "marca",
        "apríla",
        "mája",
        "júna",
        "júla",
        "augusta",
        "septembra",
        "októbra",
        "novembra",
        "decembra",
    ];
    format!(
        "{}, {}. {}",
        days[now.weekday().num_days_from_monday() as usize],
        now.day(),
        months[now.month0() as usize]
    )
}

impl StudyBloom {
    fn header(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.page.title())
                    .font(serif(35.0))
                    .color(INK),
            );
            if ui.available_width() > 205.0 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::Frame::new()
                        .fill(WHITE)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .corner_radius(11)
                        .inner_margin(egui::Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                icon(ui.painter(), r, Icon::Calendar, BLUE);
                                ui.label(RichText::new(date_label()).size(12.0).color(MUTED));
                            });
                        });
                });
            }
        });
        ui.add_space(13.0);
    }

    fn overview(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let (hero, _) = ui.allocate_exact_size(vec2(width, 196.0), Sense::hover());
        blue_gradient(ui.painter(), hero, 18.0);
        let p = ui.painter();
        p.text(
            pos2(hero.left() + 24.0, hero.top() + 24.0),
            Align2::LEFT_CENTER,
            "TVOJ ŠTUDIJNÝ PRIESTOR",
            FontId::proportional(10.5),
            Color32::from_rgb(194, 221, 255),
        );
        p.text(
            pos2(hero.left() + 24.0, hero.top() + 56.0),
            Align2::LEFT_CENTER,
            "Vitaj v Study Bloom",
            serif(30.0),
            WHITE,
        );
        p.text(
            pos2(hero.left() + 24.0, hero.top() + 94.0),
            Align2::LEFT_CENTER,
            "Usporiadaj si predmety a precvičuj",
            FontId::proportional(14.0),
            Color32::from_rgb(226, 239, 255),
        );
        p.text(
            pos2(hero.left() + 24.0, hero.top() + 114.0),
            Align2::LEFT_CENTER,
            "ich vlastným tempom.",
            FontId::proportional(14.0),
            Color32::from_rgb(226, 239, 255),
        );
        if width >= 540.0 {
            let art_width = (width * 0.38).min(330.0);
            let art = Rect::from_min_size(
                pos2(hero.right() - art_width - 8.0, hero.top() + 5.0),
                vec2(art_width, 186.0),
            );
            hero_art(p, art);
        }
        let button = MotionButton::new("Začať učenie  →", Kind::Hero);
        let button_rect = Rect::from_min_size(
            pos2(hero.left() + 24.0, hero.top() + 143.0),
            vec2(153.0, 36.0),
        );
        if ui.put(button_rect, button).clicked() {
            self.page = Page::Focus;
            if !self.timer.running {
                self.start_timer();
            }
        }
        ui.add_space(18.0);
        let today = self.data.minutes_on(Local::now().date_naive());
        let stats = [
            (
                Icon::Book,
                self.data.subjects.len().to_string(),
                "Predmety",
                Tint::Blue,
            ),
            (
                Icon::Cards,
                self.data.due_count().to_string(),
                "Na opakovanie",
                Tint::Cyan,
            ),
            (Icon::Clock, format!("{today} min"), "Čas dnes", Tint::Teal),
        ];
        ui.columns(3, |columns| {
            for (ui, (kind, value, caption, tint)) in columns.iter_mut().zip(stats) {
                let (fg, bg) = tint_colors(tint);
                surface()
                    .inner_margin(egui::Margin::same(13))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            tile_icon(ui, kind, fg, bg, 38.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(value).size(23.0).strong().color(INK));
                                ui.label(RichText::new(caption).size(12.0).color(MUTED));
                            });
                        });
                    });
            }
        });
        ui.add_space(22.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Tvoje predmety").font(serif(24.0)).color(INK));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(secondary("Všetky predmety  →")).clicked() {
                    self.page = Page::Subjects;
                }
            });
        });
        ui.add_space(3.0);
        let subjects = self.data.subjects.clone();
        if subjects.is_empty() {
            surface().show(ui, |ui| {
                ui.label(RichText::new("Zatiaľ nemáš žiadny predmet.").color(MUTED));
                if ui.add(primary("Pridať predmet")).clicked() {
                    self.new_subject();
                }
            });
        } else {
            let count = subjects.len().min(3);
            ui.columns(count, |columns| {
                for (ui, subject) in columns.iter_mut().zip(subjects.iter().take(count)) {
                    let (fg, bg) = tint_colors(subject.tint);
                    let card_count = self.data.card_count(subject.id);
                    let response = surface()
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            tile_icon(ui, Icon::Book, fg, bg, 38.0);
                            ui.add_space(5.0);
                            ui.label(RichText::new(&subject.name).size(17.0).strong().color(INK));
                            ui.label(RichText::new(&subject.description).size(12.0).color(MUTED));
                            ui.add_space(3.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{card_count} kartičky"))
                                        .size(11.0)
                                        .color(fg),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let (r, _) =
                                        ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
                                    icon(ui.painter(), r, Icon::Arrow, fg);
                                });
                            });
                        })
                        .response
                        .interact(Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    let hover =
                        motion::animate(ui, response.id.with("card-hover"), response.hovered());
                    if hover > 0.0 {
                        ui.painter().rect_stroke(
                            response.rect,
                            16,
                            Stroke::new(1.0 + hover, motion::mix(BORDER, BLUE, hover * 0.65)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    if response.clicked() {
                        self.card_filter = Some(subject.id);
                        self.reviewing = false;
                        self.page = Page::Cards;
                    }
                }
            });
        }
        ui.add_space(20.0);
        egui::Frame::new()
            .fill(Color32::from_rgb(229, 240, 255))
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(16)
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    tile_icon(ui, Icon::Cards, BLUE, WHITE, 40.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Rýchle opakovanie")
                                .size(16.0)
                                .strong()
                                .color(INK),
                        );
                        ui.label(
                            RichText::new("Precvič si kartičky, ktoré sú pripravené.")
                                .size(12.0)
                                .color(MUTED),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(primary("Precvičiť")).clicked() {
                            self.card_filter = None;
                            self.start_review();
                        }
                    });
                });
            });
    }

    fn subjects(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Spravuj svoje predmety a ich kartičky.").color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(primary("＋  Pridať predmet")).clicked() {
                    self.new_subject();
                }
            });
        });
        ui.add_space(12.0);
        let subjects = self.data.subjects.clone();
        if subjects.is_empty() {
            empty_state(
                ui,
                "Žiadne predmety",
                "Pridaj prvý predmet a začni tvoriť kartičky.",
            );
        }
        for subject in subjects {
            let (fg, bg) = tint_colors(subject.tint);
            let count = self.data.card_count(subject.id);
            surface().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    tile_icon(ui, Icon::Book, fg, bg, 46.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&subject.name).size(19.0).strong().color(INK));
                        ui.label(RichText::new(&subject.description).size(13.0).color(MUTED));
                        ui.label(
                            RichText::new(format!("{count} kartičiek"))
                                .size(11.0)
                                .color(fg),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, Icon::Trash, "Vymazať predmet") {
                            self.dialog = Some(Dialog::Confirm(Confirmation::Subject(subject.id)));
                        }
                        if icon_button(ui, Icon::Edit, "Upraviť predmet") {
                            self.dialog = Some(Dialog::Subject {
                                id: Some(subject.id),
                                name: subject.name.clone(),
                                description: subject.description.clone(),
                                tint: subject.tint,
                            });
                        }
                        if ui.add(secondary("Kartičky  →")).clicked() {
                            self.card_filter = Some(subject.id);
                            self.reviewing = false;
                            self.page = Page::Cards;
                        }
                    });
                });
            });
            ui.add_space(9.0);
        }
    }

    fn cards(&mut self, ui: &mut Ui) {
        if self.reviewing {
            self.review_view(ui);
            return;
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Tvoje kartičky")
                    .size(15.0)
                    .strong()
                    .color(INK),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(primary("＋  Pridať kartičku")).clicked() {
                    self.new_card();
                }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let selected = self
                .card_filter
                .and_then(|id| self.data.subjects.iter().find(|s| s.id == id))
                .map(|s| s.name.as_str())
                .unwrap_or("Všetky predmety");
            let selected = selected.to_owned();
            egui::ComboBox::from_id_salt("card-filter")
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(self.card_filter.is_none(), "Všetky predmety")
                        .clicked()
                    {
                        self.card_filter = None;
                    }
                    for subject in &self.data.subjects {
                        if ui
                            .selectable_label(self.card_filter == Some(subject.id), &subject.name)
                            .clicked()
                        {
                            self.card_filter = Some(subject.id);
                        }
                    }
                });
            if ui.add(secondary("Precvičiť výber  →")).clicked() {
                self.start_review();
            }
        });
        ui.add_space(12.0);
        let cards: Vec<Card> = self
            .data
            .cards
            .iter()
            .filter(|c| self.card_filter.map_or(true, |id| c.subject_id == id))
            .cloned()
            .collect();
        if cards.is_empty() {
            empty_state(
                ui,
                "Žiadne kartičky",
                "Pridaj otázku a odpoveď pre svoj predmet.",
            );
        }
        for card in cards {
            let subject = self.data.subjects.iter().find(|s| s.id == card.subject_id);
            let name = subject.map(|s| s.name.as_str()).unwrap_or("Predmet");
            let (fg, bg) = tint_colors(subject.map(|s| s.tint).unwrap_or(Tint::Blue));
            surface()
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        tile_icon(ui, Icon::Cards, fg, bg, 34.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(name).size(11.0).color(fg));
                            ui.label(RichText::new(&card.front).size(16.0).strong().color(INK));
                            ui.label(RichText::new(&card.back).size(13.0).color(MUTED));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(ui, Icon::Trash, "Vymazať kartičku") {
                                self.dialog = Some(Dialog::Confirm(Confirmation::Card(card.id)));
                            }
                            if icon_button(ui, Icon::Edit, "Upraviť kartičku") {
                                self.dialog = Some(Dialog::Card {
                                    id: Some(card.id),
                                    subject_id: Some(card.subject_id),
                                    front: card.front.clone(),
                                    back: card.back.clone(),
                                });
                            }
                        });
                    });
                });
            ui.add_space(7.0);
        }
    }

    fn review_view(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Opakovanie kartičiek")
                    .size(16.0)
                    .strong()
                    .color(INK),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(secondary("Ukončiť opakovanie")).clicked() {
                    self.reviewing = false;
                    self.queue.clear();
                }
            });
        });
        ui.add_space(12.0);
        if self.queue.is_empty() {
            surface().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    tile_icon(ui, Icon::Check, BLUE, PALE_BLUE, 48.0);
                    ui.label(
                        RichText::new("Opakovanie je hotové")
                            .font(serif(25.0))
                            .color(INK),
                    );
                    ui.label(
                        RichText::new(format!("Zopakované kartičky: {}", self.reviewed))
                            .color(MUTED),
                    );
                    if ui.add(primary("Späť na kartičky")).clicked() {
                        self.reviewing = false;
                    }
                });
                ui.add_space(20.0);
            });
            return;
        }
        let Some(card) = self
            .data
            .cards
            .iter()
            .find(|c| Some(c.id) == self.queue.front().copied())
            .cloned()
        else {
            self.queue.pop_front();
            return;
        };
        let total = self.reviewed + self.queue.len();
        ui.label(
            RichText::new(format!("Kartička {} z {total}", self.reviewed + 1))
                .size(12.0)
                .color(MUTED),
        );
        progress(ui, self.reviewed as f32 / total.max(1) as f32, BLUE, BORDER);
        ui.add_space(12.0);
        let appearance = entrance(ui.ctx(), self.review_started, self.data.reduce_motion);
        surface().show(ui, |ui| {
            motion::enter(ui, appearance);
            ui.set_min_width(ui.available_width());
            ui.add_space(25.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(if self.revealed { "ODPOVEĎ" } else { "OTÁZKA" })
                        .size(11.0)
                        .strong()
                        .color(BLUE),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(if self.revealed {
                        &card.back
                    } else {
                        &card.front
                    })
                    .font(serif(25.0))
                    .color(INK),
                );
                ui.add_space(16.0);
                if !self.revealed && ui.add(primary("Odhaliť odpoveď")).clicked() {
                    self.revealed = true;
                    self.review_started = Instant::now();
                }
            });
            ui.add_space(25.0);
        });
        if self.revealed {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let again = ui.add(secondary("Zopakovať o 10 min")).clicked();
                let good = ui.add(primary("Pamätám si")).clicked();
                if again || good {
                    self.data.review(card.id, good);
                    self.queue.pop_front();
                    self.reviewed += 1;
                    self.revealed = false;
                    self.review_started = Instant::now();
                    self.persist();
                }
            });
        }
    }
}

fn empty_state(ui: &mut Ui, title: &str, description: &str) {
    surface().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            tile_icon(ui, Icon::Leaf, BLUE, PALE_BLUE, 42.0);
            ui.label(RichText::new(title).size(18.0).strong().color(INK));
            ui.label(RichText::new(description).size(13.0).color(MUTED));
        });
        ui.add_space(8.0);
    });
}

impl StudyBloom {
    fn focus(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Nastav si čas a venuj sa jednej úlohe.").color(MUTED));
        ui.add_space(12.0);
        surface().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add_space(8.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Dĺžka relácie").size(13.0).color(MUTED));
                let pristine =
                    (self.timer.remaining - f64::from(self.timer.minutes) * 60.0).abs() < 0.1;
                ui.horizontal(|ui| {
                    for minutes in [15, 25, 45] {
                        let label = format!("{minutes} min");
                        let button = if self.timer.minutes == minutes {
                            primary(&label)
                        } else {
                            secondary(&label)
                        };
                        if ui
                            .add_enabled(!self.timer.running && pristine, button)
                            .clicked()
                        {
                            self.timer.minutes = minutes;
                            self.timer.remaining = f64::from(minutes) * 60.0;
                        }
                    }
                });
                ui.add_space(8.0);
                let (ring, _) = ui.allocate_exact_size(vec2(190.0, 190.0), Sense::hover());
                let center = ring.center();
                ui.painter()
                    .circle_stroke(center, 83.0, Stroke::new(9.0_f32, PALE_BLUE));
                let fraction = 1.0 - self.timer.remaining / (f64::from(self.timer.minutes) * 60.0);
                if fraction > 0.0 {
                    let points = (0..=80)
                        .map(|i| {
                            let a = -std::f32::consts::FRAC_PI_2
                                + i as f32 / 80.0 * fraction as f32 * std::f32::consts::TAU;
                            center + vec2(a.cos(), a.sin()) * 83.0
                        })
                        .collect();
                    ui.painter()
                        .add(egui::Shape::line(points, Stroke::new(9.0_f32, BLUE)));
                }
                let seconds = self.timer.remaining.ceil() as u64;
                ui.painter().text(
                    center - vec2(0.0, 5.0),
                    Align2::CENTER_CENTER,
                    format!("{:02}:{:02}", seconds / 60, seconds % 60),
                    FontId::proportional(37.0),
                    INK,
                );
                ui.painter().text(
                    center + vec2(0.0, 25.0),
                    Align2::CENTER_CENTER,
                    if self.timer.running {
                        "Prebieha"
                    } else if pristine {
                        "Pripravené"
                    } else {
                        "Pozastavené"
                    },
                    FontId::proportional(12.0),
                    MUTED,
                );
                ui.add_space(8.0);
                ui.add_enabled_ui(!self.timer.running && pristine, |ui| {
                    subject_selector(ui, &self.data.subjects, &mut self.timer.subject_id, true);
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if self.timer.running {
                        if ui.add(primary("Pozastaviť")).clicked() {
                            self.timer.running = false;
                        }
                    } else if ui.add(primary("Spustiť časovač")).clicked() {
                        self.start_timer();
                    }
                    if ui.add(secondary("Vynulovať")).clicked() {
                        self.timer.running = false;
                        self.timer.remaining = f64::from(self.timer.minutes) * 60.0;
                    }
                });
                if !pristine && ui.add(secondary("Uložiť a ukončiť reláciu")).clicked() {
                    self.finish_partial();
                }
            });
            ui.add_space(8.0);
        });
        ui.add_space(18.0);
        ui.label(
            RichText::new("Nedávne relácie")
                .font(serif(24.0))
                .color(INK),
        );
        ui.add_space(5.0);
        if self.data.sessions.is_empty() {
            empty_state(
                ui,
                "Žiadne relácie",
                "Po uložení relácie sa tu zobrazí jej čas.",
            );
        }
        for session in self.data.sessions.iter().rev().take(8) {
            let subject = session
                .subject_id
                .and_then(|id| self.data.subjects.iter().find(|s| s.id == id))
                .map(|s| s.name.as_str())
                .unwrap_or("Všeobecné učenie");
            let at = session.at.with_timezone(&Local);
            surface()
                .inner_margin(egui::Margin::same(13))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        tile_icon(ui, Icon::Clock, BLUE, PALE_BLUE, 34.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(subject).strong().color(INK));
                            ui.label(
                                RichText::new(at.format("%d.%m.%Y  %H:%M").to_string())
                                    .size(12.0)
                                    .color(MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{} min", (session.seconds + 59) / 60))
                                    .color(BLUE)
                                    .strong(),
                            );
                        });
                    });
                });
            ui.add_space(6.0);
        }
    }

    fn finish_partial(&mut self) {
        self.timer.running = false;
        let total = f64::from(self.timer.minutes) * 60.0;
        let elapsed = (total - self.timer.remaining).max(0.0) as u64;
        if elapsed > 0 {
            self.data.sessions.push(Session {
                at: Utc::now(),
                seconds: elapsed,
                subject_id: self.timer.subject_id,
            });
            if self.persist() {
                self.notify("Relácia bola uložená.");
            }
        }
        self.timer.remaining = total;
    }

    fn settings(&mut self, ui: &mut Ui) {
        surface().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new("Vzhľad a pohyb")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            if ui
                .checkbox(&mut self.data.reduce_motion, "Obmedziť animácie")
                .changed()
            {
                self.persist();
            }
        });
        ui.add_space(12.0);
        surface().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Denný cieľ").size(18.0).strong().color(INK));
            ui.label(
                RichText::new("Koľko času chceš denne venovať učeniu.")
                    .size(13.0)
                    .color(MUTED),
            );
            if ui
                .add(
                    egui::Slider::new(&mut self.data.goal_minutes, 5..=240)
                        .suffix(" min")
                        .step_by(5.0),
                )
                .changed()
            {
                self.persist();
            }
        });
        ui.add_space(12.0);
        surface().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Aktualizácie").size(18.0).strong().color(INK));
            ui.label(
                RichText::new(format!("Nainštalovaná verzia {}", updates::VERSION))
                    .size(13.0)
                    .color(MUTED),
            );
            if cfg!(feature = "store") {
                ui.label(
                    RichText::new("Aktualizácie tejto verzie spravuje Microsoft Store.")
                        .color(MUTED),
                );
                ui.hyperlink_to("Otvoriť Microsoft Store ↗", updates::STORE_URL);
                return;
            }
            if ui
                .checkbox(
                    &mut self.data.auto_check_updates,
                    "Kontrolovať aktualizácie pri spustení",
                )
                .changed()
            {
                self.persist();
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!self.updater.busy(), secondary("Skontrolovať aktualizácie"))
                    .clicked()
                {
                    self.updater.check();
                }
                ui.hyperlink_to("Vydania na GitHube ↗", updates::RELEASES);
            });
            match self.updater.state.clone() {
                UpdateState::Idle => {}
                UpdateState::Checking => {
                    ui.label(RichText::new("Kontrolujem dostupné vydanie…").color(MUTED));
                }
                UpdateState::Current => {
                    ui.label(
                        RichText::new("Máš najnovšiu verziu.")
                            .color(Color32::from_rgb(0, 115, 105)),
                    );
                }
                UpdateState::Available(version) => {
                    ui.label(
                        RichText::new(format!("Dostupná verzia {version}"))
                            .strong()
                            .color(BLUE),
                    );
                    if updates::can_install() {
                        if ui.add(primary("Aktualizovať a reštartovať")).clicked() {
                            self.begin_update(version);
                        }
                    } else {
                        ui.hyperlink_to("Stiahnuť vydanie ↗", updates::RELEASES);
                        ui.label(
                            RichText::new("Táto vývojová verzia sa neprepisuje aktualizáciou.")
                                .size(12.0)
                                .color(MUTED),
                        );
                    }
                }
                UpdateState::Installing => {
                    ui.label(RichText::new("Sťahujem a inštalujem aktualizáciu…").color(BLUE));
                }
                UpdateState::Installed(version) => {
                    ui.label(
                        RichText::new(format!("Verzia {version} je pripravená na reštart."))
                            .color(BLUE),
                    );
                }
                UpdateState::Failed(error) => {
                    ui.label(
                        RichText::new(format!("Kontrola alebo aktualizácia zlyhala. {error}"))
                            .size(12.0)
                            .color(MUTED),
                    );
                }
            }
        });
        ui.add_space(12.0);
        surface().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new("Lokálne údaje")
                    .size(18.0)
                    .strong()
                    .color(INK),
            );
            ui.label(
                RichText::new("Predmety, kartičky a relácie sa ukladajú do tohto zariadenia.")
                    .size(13.0)
                    .color(MUTED),
            );
            if let Ok(path) = model::data_path() {
                ui.label(
                    RichText::new(path.display().to_string())
                        .monospace()
                        .size(11.0)
                        .color(MUTED),
                );
            }
            if self.data.contains_examples {
                ui.label(
                    RichText::new("Pracovný priestor obsahuje ukážkové údaje.")
                        .size(12.0)
                        .color(MUTED),
                );
            }
            if self.save_blocked {
                ui.label(
                    RichText::new(
                        "Existujúce údaje sa nepodarilo načítať. Ukladanie je pozastavené.",
                    )
                    .color(Color32::from_rgb(160, 74, 25)),
                );
            }
            if ui.add(secondary("Vymazať všetky údaje")).clicked() {
                self.dialog = Some(Dialog::Confirm(Confirmation::Clear));
            }
        });
        ui.add_space(12.0);
        ui.hyperlink_to("Web Study Bloom ↗", updates::WEBSITE);
        ui.hyperlink_to("Ochrana súkromia ↗", updates::PRIVACY);
    }

    fn begin_update(&mut self, version: String) {
        if !updates::can_install() {
            return;
        }
        if self.save_blocked {
            self.notify("Najprv vyrieš problém s uloženými údajmi.");
            return;
        }
        self.timer.running = false;
        let elapsed = (f64::from(self.timer.minutes) * 60.0 - self.timer.remaining).max(0.0) as u64;
        if elapsed > 0 {
            self.data.sessions.push(Session {
                at: Utc::now(),
                seconds: elapsed,
                subject_id: self.timer.subject_id,
            });
            self.timer.remaining = f64::from(self.timer.minutes) * 60.0;
        }
        if let Err(error) = model::save(&self.data) {
            self.notify(error);
            return;
        }
        self.updater.install(version);
        self.restart_attempted = false;
    }
}

fn subject_selector(
    ui: &mut Ui,
    subjects: &[Subject],
    selected: &mut Option<u64>,
    allow_none: bool,
) {
    let label = selected
        .and_then(|id| subjects.iter().find(|s| s.id == id))
        .map(|s| s.name.as_str())
        .unwrap_or("Bez predmetu");
    egui::ComboBox::from_id_salt(if allow_none {
        "focus-subject"
    } else {
        "editor-subject"
    })
    .selected_text(label)
    .show_ui(ui, |ui| {
        if allow_none
            && ui
                .selectable_label(selected.is_none(), "Bez predmetu")
                .clicked()
        {
            *selected = None;
        }
        for subject in subjects {
            if ui
                .selectable_label(*selected == Some(subject.id), &subject.name)
                .clicked()
            {
                *selected = Some(subject.id);
            }
        }
    });
}

impl StudyBloom {
    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else {
            self.dialog_started = None;
            return;
        };
        let started = *self.dialog_started.get_or_insert_with(Instant::now);
        let appearance = entrance(ctx, started, self.data.reduce_motion);
        let title = match &dialog {
            Dialog::Subject { id, .. } => {
                if id.is_some() {
                    "Upraviť predmet"
                } else {
                    "Nový predmet"
                }
            }
            Dialog::Card { id, .. } => {
                if id.is_some() {
                    "Upraviť kartičku"
                } else {
                    "Nová kartička"
                }
            }
            Dialog::Confirm(_) => "Potvrdiť vymazanie",
        };
        let mut open = true;
        let mut submit = false;
        let mut cancel = false;
        egui::Window::new(title)
            .id(egui::Id::new("editor-dialog"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                motion::enter(ui, appearance);
                ui.set_width(350.0);
                match &mut dialog {
                    Dialog::Subject {
                        name,
                        description,
                        tint,
                        ..
                    } => {
                        ui.label("Názov predmetu");
                        ui.text_edit_singleline(name);
                        ui.label("Popis");
                        ui.text_edit_singleline(description);
                        ui.label("Farba");
                        ui.horizontal(|ui| {
                            for choice in Tint::ALL {
                                let (fg, _) = tint_colors(choice);
                                let (rect, response) =
                                    ui.allocate_exact_size(vec2(29.0, 29.0), Sense::click());
                                ui.painter().circle_filled(rect.center(), 11.0, fg);
                                if *tint == choice {
                                    icon(ui.painter(), rect.shrink(8.0), Icon::Check, WHITE);
                                }
                                if response.clicked() {
                                    *tint = choice;
                                }
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            submit = ui
                                .add_enabled(!name.trim().is_empty(), primary("Uložiť"))
                                .clicked();
                            cancel = ui.add(secondary("Zrušiť")).clicked();
                        });
                    }
                    Dialog::Card {
                        subject_id,
                        front,
                        back,
                        ..
                    } => {
                        ui.label("Predmet");
                        subject_selector(ui, &self.data.subjects, subject_id, false);
                        ui.label("Otázka");
                        ui.text_edit_multiline(front);
                        ui.label("Odpoveď");
                        ui.text_edit_multiline(back);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let valid = subject_id.is_some()
                                && !front.trim().is_empty()
                                && !back.trim().is_empty();
                            submit = ui.add_enabled(valid, primary("Uložiť")).clicked();
                            cancel = ui.add(secondary("Zrušiť")).clicked();
                        });
                    }
                    Dialog::Confirm(kind) => {
                        let message = match kind {
                            Confirmation::Subject(_) => "Predmet a všetky jeho kartičky sa vymažú.",
                            Confirmation::Card(_) => "Táto kartička sa vymaže.",
                            Confirmation::Clear => {
                                "Všetky predmety, kartičky a relácie sa vymažú z tohto zariadenia."
                            }
                        };
                        ui.label(message);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            submit = ui.add(MotionButton::new("Vymazať", Kind::Danger)).clicked();
                            cancel = ui.add(secondary("Zrušiť")).clicked();
                        });
                    }
                }
            });
        if submit {
            self.dialog_started = None;
            match dialog {
                Dialog::Subject {
                    id,
                    name,
                    description,
                    tint,
                } => {
                    if let Some(subject) =
                        id.and_then(|id| self.data.subjects.iter_mut().find(|s| s.id == id))
                    {
                        subject.name = name.trim().into();
                        subject.description = description.trim().into();
                        subject.tint = tint;
                    } else {
                        let id = self.data.id();
                        self.data.subjects.push(Subject {
                            id,
                            name: name.trim().into(),
                            description: description.trim().into(),
                            tint,
                        });
                    }
                    self.persist();
                }
                Dialog::Card {
                    id,
                    subject_id,
                    front,
                    back,
                } => {
                    if let Some(subject_id) = subject_id {
                        if let Some(card) =
                            id.and_then(|id| self.data.cards.iter_mut().find(|c| c.id == id))
                        {
                            card.subject_id = subject_id;
                            card.front = front.trim().into();
                            card.back = back.trim().into();
                        } else {
                            let id = self.data.id();
                            self.data.cards.push(Card {
                                id,
                                subject_id,
                                front: front.trim().into(),
                                back: back.trim().into(),
                                due: Utc::now(),
                                interval_days: 0,
                                reviews: 0,
                            });
                        }
                        self.persist();
                    }
                }
                Dialog::Confirm(kind) => self.confirm(kind),
            }
        } else if open && !cancel && !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.dialog = Some(dialog);
        } else {
            self.dialog_started = None;
        }
    }

    fn update_status(&mut self, ctx: &egui::Context) {
        let was_installing = matches!(self.updater.state, UpdateState::Installing);
        self.updater.poll();
        if was_installing {
            if let UpdateState::Failed(error) = &self.updater.state {
                self.notify(format!("Aktualizácia zlyhala. {error}"));
            }
        }
        if self.updater.busy() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if let UpdateState::Installed(version) = &self.updater.state {
            if !self.restart_attempted {
                self.restart_attempted = true;
                let launched = std::env::current_exe()
                    .and_then(|path| std::process::Command::new(path).spawn());
                if launched.is_ok() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    self.notify(format!(
                        "Verzia {version} je nainštalovaná. Spusti aplikáciu znova."
                    ));
                }
            }
        }
    }

    fn update_banner(&mut self, ui: &mut Ui) {
        let state = self.updater.state.clone();
        if let UpdateState::Available(version) = state {
            egui::Frame::new()
                .fill(PALE_BLUE)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .corner_radius(12)
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        tile_icon(ui, Icon::Rotate, BLUE, WHITE, 32.0);
                        ui.label(
                            RichText::new(format!("Dostupná verzia {version}"))
                                .strong()
                                .color(INK),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if updates::can_install() {
                                if ui.add(primary("Aktualizovať a reštartovať")).clicked() {
                                    self.begin_update(version);
                                }
                            } else if ui.add(secondary("Zobraziť vydanie")).clicked() {
                                self.page = Page::Settings;
                            }
                        });
                    });
                });
            ui.add_space(12.0);
        } else if matches!(state, UpdateState::Installing) {
            ui.label(RichText::new("Prebieha aktualizácia aplikácie…").color(BLUE));
            ui.add_space(12.0);
        }
    }
}

fn entrance(ctx: &egui::Context, started: Instant, reduced: bool) -> f32 {
    if reduced {
        return 1.0;
    }
    let t = (started.elapsed().as_secs_f32() / 0.24).clamp(0.0, 1.0);
    if t < 1.0 {
        ctx.request_repaint();
    }
    motion::ease(t)
}

#[cfg(feature = "store-art")]
struct ArtCapture {
    directory: std::path::PathBuf,
    index: usize,
    frames: u32,
    requested: bool,
}

#[cfg(feature = "store-art")]
impl StudyBloom {
    pub fn for_store_art(ctx: &egui::Context, directory: std::path::PathBuf) -> Self {
        let mut data = Data::examples();
        data.auto_check_updates = false;
        data.reduce_motion = true;
        let mut app = Self::from_data(ctx, data, None, false);
        app.capture = Some(ArtCapture {
            directory,
            index: 0,
            frames: 0,
            requested: false,
        });
        app
    }

    fn capture_art(&mut self, ctx: &egui::Context) {
        let Some(mut capture) = self.capture.take() else {
            return;
        };
        let screenshot = ctx.input(|input| {
            input.events.iter().find_map(|event| {
                if let egui::Event::Screenshot { image, .. } = event {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(image) = screenshot {
            let names = ["01-overview.png", "02-subjects.png", "03-focus.png"];
            let bytes: Vec<u8> = image
                .pixels
                .iter()
                .flat_map(|pixel| pixel.to_array())
                .collect();
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                std::fs::create_dir_all(&capture.directory)?;
                let png =
                    image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, bytes)
                        .ok_or("Invalid screenshot dimensions")?;
                png.save(capture.directory.join(names[capture.index]))?;
                Ok(())
            })();
            if let Err(error) = result {
                eprintln!("Store image could not be saved: {error}");
            }
            capture.index += 1;
            if capture.index == names.len() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            self.page = [Page::Overview, Page::Subjects, Page::Focus][capture.index];
            capture.frames = 0;
            capture.requested = false;
        }
        capture.frames += 1;
        if capture.frames >= 8 && !capture.requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            capture.requested = true;
        }
        ctx.request_repaint();
        self.capture = Some(capture);
    }
}

impl eframe::App for StudyBloom {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.motion_setting != Some(self.data.reduce_motion) {
            motion::configure(ctx, self.data.reduce_motion);
            self.motion_setting = Some(self.data.reduce_motion);
        }
        self.tick(ctx);
        self.update_status(ctx);
        self.sidebar(ctx);
        if self.last_page != self.page {
            self.last_page = self.page;
            self.page_started = Instant::now();
        }
        let page_appearance = entrance(ctx, self.page_started, self.data.reduce_motion);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::same(30)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("main-page", self.page as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        motion::enter(ui, page_appearance);
                        self.header(ui);
                        if self.save_blocked {
                            ui.label(
                                RichText::new(
                                    "Ukladanie je pozastavené. Podrobnosti nájdeš v nastaveniach.",
                                )
                                .color(Color32::from_rgb(160, 74, 25)),
                            );
                            ui.add_space(8.0);
                        }
                        self.update_banner(ui);
                        ui.add_enabled_ui(
                            !matches!(self.updater.state, UpdateState::Installing),
                            |ui| match self.page {
                                Page::Overview => self.overview(ui),
                                Page::Subjects => self.subjects(ui),
                                Page::Cards => self.cards(ui),
                                Page::Focus => self.focus(ui),
                                Page::Settings => self.settings(ui),
                            },
                        );
                        ui.add_space(8.0);
                    });
            });
        self.dialogs(ctx);
        #[cfg(feature = "store-art")]
        self.capture_art(ctx);
        if let Some((message, _)) = &self.notice {
            egui::Area::new(egui::Id::new("notice"))
                .anchor(Align2::RIGHT_BOTTOM, vec2(-22.0, -22.0))
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(DARK)
                        .corner_radius(12)
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.label(RichText::new(message).color(WHITE));
                        });
                });
        }
    }
}
