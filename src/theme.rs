use eframe::egui::{self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Sense, Stroke, pos2, vec2};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Palette {
    pub name: &'static str,
    light: bool,
    accent: Color32,
    dim: Color32,
    bright: Color32,
    text: Color32,
    muted: Color32,
    bg: Color32,
    panel: Color32,
    card: Color32,
    line: Color32,
    hover: Color32,
    selected: Color32,
    danger: Color32,
    widget: Color32,
}

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

#[rustfmt::skip]
pub const THEMES: [Palette; 5] = [
    Palette { name: "Gold", light: false, accent: rgb(0xd4af37), dim: rgb(0x5c4a16), bright: rgb(0xf3d26b), text: rgb(0xe8e2d0), muted: rgb(0x8a8474), bg: rgb(0x0c0c0c), panel: rgb(0x131313), card: rgb(0x181818), line: rgb(0x262626), hover: rgb(0x1f1b10), selected: rgb(0x3a2f10), danger: rgb(0xe07060), widget: rgb(0x1c1c1c) },
    Palette { name: "Lila", light: false, accent: rgb(0xb48cf0), dim: rgb(0x4a3670), bright: rgb(0xd6bcff), text: rgb(0xe6e1f0), muted: rgb(0x8a8398), bg: rgb(0x0d0b12), panel: rgb(0x14111b), card: rgb(0x1a1622), line: rgb(0x2a2436), hover: rgb(0x1e1829), selected: rgb(0x34264f), danger: rgb(0xe07070), widget: rgb(0x1f1a29) },
    Palette { name: "Ozean", light: false, accent: rgb(0x4fb3ff), dim: rgb(0x1d4a6e), bright: rgb(0x9fd6ff), text: rgb(0xdde8f0), muted: rgb(0x7d8b98), bg: rgb(0x0a0d11), panel: rgb(0x10151b), card: rgb(0x151b23), line: rgb(0x232d38), hover: rgb(0x142030), selected: rgb(0x1a3550), danger: rgb(0xe07070), widget: rgb(0x18202a) },
    Palette { name: "Smaragd", light: false, accent: rgb(0x3ecf8e), dim: rgb(0x18573b), bright: rgb(0x8ef0bf), text: rgb(0xdfeee6), muted: rgb(0x7f9488), bg: rgb(0x0a0e0c), panel: rgb(0x101613), card: rgb(0x151c18), line: rgb(0x23302a), hover: rgb(0x13211a), selected: rgb(0x1a3d2c), danger: rgb(0xe07070), widget: rgb(0x18221d) },
    Palette { name: "Hell", light: true, accent: rgb(0xa87d14), dim: rgb(0xd9c48c), bright: rgb(0x7a5a0a), text: rgb(0x1e1c18), muted: rgb(0x6e6a60), bg: rgb(0xeeebe5), panel: rgb(0xf7f5f1), card: rgb(0xffffff), line: rgb(0xdcd7cc), hover: rgb(0xf1e7cc), selected: rgb(0xe8d6a2), danger: rgb(0xc0392b), widget: rgb(0xe8e4dc) },
];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn set(index: usize) {
    CURRENT.store(index.min(THEMES.len() - 1), Ordering::Relaxed);
}

pub fn current() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

fn p() -> &'static Palette {
    &THEMES[current()]
}

pub fn gold() -> Color32 { p().accent }
pub fn gold_dim() -> Color32 { p().dim }
pub fn gold_bright() -> Color32 { p().bright }
pub fn text() -> Color32 { p().text }
pub fn muted() -> Color32 { p().muted }
pub fn bg() -> Color32 { p().bg }
pub fn panel() -> Color32 { p().panel }
pub fn card() -> Color32 { p().card }
pub fn line() -> Color32 { p().line }
pub fn row_hover() -> Color32 { p().hover }
pub fn row_selected() -> Color32 { p().selected }
pub fn danger() -> Color32 { p().danger }
pub fn widget() -> Color32 { p().widget }
pub fn is_light() -> bool { p().light }

pub fn swatch(i: usize) -> (Color32, Color32, Color32) {
    let t = &THEMES[i.min(THEMES.len() - 1)];
    (t.panel, t.accent, t.text)
}

pub fn apply(ctx: &egui::Context) {
    load_font(ctx);
    apply_colors(ctx);
}

pub fn apply_colors(ctx: &egui::Context) {

    let mut v = if is_light() { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = panel();
    v.window_fill = panel();
    v.extreme_bg_color = bg();
    v.faint_bg_color = card();
    v.override_text_color = Some(text());
    v.hyperlink_color = gold();
    v.selection.bg_fill = gold_dim();
    v.selection.stroke = Stroke::new(1.0, gold());
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);

    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, line());
    w.inactive.weak_bg_fill = widget();
    w.inactive.bg_fill = widget();
    w.hovered.weak_bg_fill = row_hover();
    w.hovered.bg_fill = row_hover();
    w.hovered.bg_stroke = Stroke::new(1.0, gold_dim());
    w.active.weak_bg_fill = row_selected();
    w.active.bg_fill = row_selected();
    w.active.bg_stroke = Stroke::new(1.0, gold());
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        s.corner_radius = CornerRadius::same(5);
    }
    ctx.set_visuals(v);
}

fn load_font(ctx: &egui::Context) {
    let candidates = [
        std::env::var("WINDIR").map(|w| format!("{w}\\Fonts\\JetBrainsMono.ttf")),
        std::env::var("LOCALAPPDATA").map(|l| format!("{l}\\Microsoft\\Windows\\Fonts\\JetBrainsMono.ttf")),
    ];
    let Some(bytes) = candidates
        .into_iter()
        .flatten()
        .find_map(|p| std::fs::read(p).ok())
    else {
        return;
    };
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert("jetbrains".into(), Arc::new(FontData::from_owned(bytes)));
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "jetbrains".into());
    }
    ctx.set_fonts(fonts);
}

pub const ICON_RGBA: &[u8] = include_bytes!("../assets/icon64.rgba");

pub fn icon() -> egui::IconData {
    egui::IconData {
        rgba: ICON_RGBA.to_vec(),
        width: 64,
        height: 64,
    }
}

pub fn icon_image() -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([64, 64], ICON_RGBA)
}

pub fn toggle(ui: &mut egui::Ui, on: &mut bool, label: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let track = egui::Rect::from_min_size(pos2(rect.left(), rect.center().y - 10.0), vec2(38.0, 20.0));
    let fill = widget().lerp_to_gamma(gold(), t);
    ui.painter().rect_filled(track, 10.0, fill);
    let knob_x = track.left() + 10.0 + t * 18.0;
    ui.painter().circle_filled(pos2(knob_x, track.center().y), 7.5, if *on { bg() } else { muted() });
    let color = if resp.hovered() { gold_bright() } else { text() };
    ui.painter().text(pos2(track.right() + 12.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(14.0), color);
    resp.clicked()
}
