use eframe::egui::{self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Sense, Stroke, pos2, vec2};
use std::sync::Arc;

pub const GOLD: Color32 = Color32::from_rgb(0xd4, 0xaf, 0x37);
pub const GOLD_DIM: Color32 = Color32::from_rgb(0x5c, 0x4a, 0x16);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xe2, 0xd0);
pub const MUTED: Color32 = Color32::from_rgb(0x8a, 0x84, 0x74);
pub const BG: Color32 = Color32::from_rgb(0x0c, 0x0c, 0x0c);
pub const PANEL: Color32 = Color32::from_rgb(0x13, 0x13, 0x13);
pub const ROW_HOVER: Color32 = Color32::from_rgb(0x1f, 0x1b, 0x10);
pub const ROW_SELECTED: Color32 = Color32::from_rgb(0x3a, 0x2f, 0x10);

pub fn apply(ctx: &egui::Context) {
    load_font(ctx);

    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = BG;
    v.faint_bg_color = Color32::from_rgb(0x17, 0x17, 0x17);
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = GOLD;
    v.selection.bg_fill = GOLD_DIM;
    v.selection.stroke = Stroke::new(1.0, GOLD);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);

    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x26, 0x26, 0x26));
    w.inactive.weak_bg_fill = Color32::from_rgb(0x1c, 0x1c, 0x1c);
    w.inactive.bg_fill = Color32::from_rgb(0x1c, 0x1c, 0x1c);
    w.hovered.weak_bg_fill = ROW_HOVER;
    w.hovered.bg_fill = ROW_HOVER;
    w.hovered.bg_stroke = Stroke::new(1.0, GOLD_DIM);
    w.active.weak_bg_fill = ROW_SELECTED;
    w.active.bg_fill = ROW_SELECTED;
    w.active.bg_stroke = Stroke::new(1.0, GOLD);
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

pub const GOLD_BRIGHT: Color32 = Color32::from_rgb(0xf3, 0xd2, 0x6b);
pub const CARD: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);
pub const LINE: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
pub const DANGER: Color32 = Color32::from_rgb(0xe0, 0x70, 0x60);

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
    let fill = Color32::from_rgb(0x2a, 0x2a, 0x2a).lerp_to_gamma(GOLD, t);
    ui.painter().rect_filled(track, 10.0, fill);
    let knob_x = track.left() + 10.0 + t * 18.0;
    ui.painter().circle_filled(pos2(knob_x, track.center().y), 7.5, if *on { BG } else { MUTED });
    let color = if resp.hovered() { GOLD_BRIGHT } else { TEXT };
    ui.painter().text(pos2(track.right() + 12.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(14.0), color);
    resp.clicked()
}
