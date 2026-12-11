use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke};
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

pub fn icon() -> egui::IconData {
    const N: usize = 64;
    let mut rgba = vec![0u8; N * N * 4];
    let chips = [(-8.0, -7.0), (7.0, -9.0), (9.0, 6.0), (-6.0, 9.0), (0.5, 0.5)];
    for y in 0..N {
        for x in 0..N {
            let (fx, fy) = (x as f32 - 31.5, y as f32 - 31.5);
            let q = (fx.abs() - 18.0).max(0.0).hypot((fy.abs() - 18.0).max(0.0)) - 13.0;
            let bg = (0.5 - q).clamp(0.0, 1.0);
            let d = fx.hypot(fy);
            let cookie = (23.5 - d).clamp(0.0, 1.0);
            let chip = chips
                .iter()
                .map(|(cx, cy)| (3.6 - (fx - cx).hypot(fy - cy)).clamp(0.0, 1.0))
                .fold(0.0f32, f32::max);
            let shade = 1.0 - (fx + fy).max(0.0) / 70.0;
            let gold = [0xd4 as f32 * shade, 0xaf as f32 * shade, 0x37 as f32 * shade];
            let dark = [0x14 as f32, 0x12 as f32, 0x0c as f32];
            let mut c = [0x10 as f32, 0x10 as f32, 0x10 as f32];
            for k in 0..3 {
                let top = gold[k] * (1.0 - chip) + dark[k] * chip;
                c[k] = c[k] * (1.0 - cookie) + top * cookie;
            }
            let i = (y * N + x) * 4;
            rgba[i] = c[0] as u8;
            rgba[i + 1] = c[1] as u8;
            rgba[i + 2] = c[2] as u8;
            rgba[i + 3] = (bg * 255.0) as u8;
        }
    }
    egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}
