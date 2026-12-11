use eframe::egui::{
    self, Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2, epaint::PathShape, pos2, vec2,
};

use crate::theme;

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Back,
    Forward,
    Up,
    Refresh,
    List,
    Grid,
    Preview,
    Search,
    Globe,
    Folder,
    File,
    Pc,
    Drive,
    Network,
    Star,
    Recent,
    Plus,
    Close,
    Home,
    Desktop,
    Download,
    Image,
    Music,
    Video,
    Docs,
    Minimize,
    Maximize,
    Restore,
    Settings,
    Map,
    Rename,
    Archive,
    Split,
    Cloud,
}

pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width().min(rect.height());
    let r = Rect::from_center_size(rect.center(), Vec2::splat(s));
    let p = |x: f32, y: f32| pos2(r.left() + x * s, r.top() + y * s);
    let w = (s / 11.0).clamp(1.2, 2.4);
    let st = Stroke::new(w, color);
    let line = |pts: Vec<Pos2>| {
        painter.add(PathShape::line(pts, st));
    };
    let closed = |pts: Vec<Pos2>| {
        painter.add(PathShape::closed_line(pts, st));
    };
    match icon {
        Icon::Back => {
            line(vec![p(0.78, 0.5), p(0.22, 0.5)]);
            line(vec![p(0.45, 0.27), p(0.22, 0.5), p(0.45, 0.73)]);
        }
        Icon::Forward => {
            line(vec![p(0.22, 0.5), p(0.78, 0.5)]);
            line(vec![p(0.55, 0.27), p(0.78, 0.5), p(0.55, 0.73)]);
        }
        Icon::Up => {
            line(vec![p(0.5, 0.78), p(0.5, 0.22)]);
            line(vec![p(0.27, 0.45), p(0.5, 0.22), p(0.73, 0.45)]);
        }
        Icon::Refresh => {
            let c = p(0.5, 0.5);
            let pts: Vec<Pos2> = (0..=22)
                .map(|i| {
                    let a = -0.9 + i as f32 / 22.0 * 5.0;
                    c + vec2(a.cos(), a.sin()) * s * 0.28
                })
                .collect();
            let end = *pts.last().unwrap_or(&c);
            line(pts);
            line(vec![end + vec2(0.0, -0.17 * s), end, end + vec2(0.16 * s, 0.02 * s)]);
        }
        Icon::List => {
            for y in [0.3, 0.5, 0.7] {
                painter.circle_filled(p(0.24, y), w * 0.8, color);
                line(vec![p(0.38, y), p(0.8, y)]);
            }
        }
        Icon::Grid => {
            for (x, y) in [(0.2, 0.2), (0.55, 0.2), (0.2, 0.55), (0.55, 0.55)] {
                painter.rect_stroke(
                    Rect::from_min_size(p(x, y), Vec2::splat(0.25 * s)),
                    2.0,
                    st,
                    egui::StrokeKind::Middle,
                );
            }
        }
        Icon::Preview => {
            painter.rect_stroke(Rect::from_min_max(p(0.16, 0.22), p(0.84, 0.78)), 3.0, st, egui::StrokeKind::Middle);
            painter.rect_filled(Rect::from_min_max(p(0.56, 0.22), p(0.84, 0.78)), 2.0, color);
        }
        Icon::Search => {
            painter.circle_stroke(p(0.44, 0.44), 0.22 * s, st);
            line(vec![p(0.61, 0.61), p(0.8, 0.8)]);
        }
        Icon::Globe => {
            painter.circle_stroke(p(0.5, 0.5), 0.3 * s, st);
            line(vec![p(0.2, 0.5), p(0.8, 0.5)]);
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0 * std::f32::consts::TAU;
                    p(0.5 + 0.13 * t.cos(), 0.5 + 0.3 * t.sin())
                })
                .collect();
            closed(pts);
        }
        Icon::Folder => {
            let body = vec![p(0.12, 0.3), p(0.4, 0.3), p(0.47, 0.38), p(0.88, 0.38), p(0.88, 0.8), p(0.12, 0.8)];
            painter.add(Shape::convex_polygon(vec![p(0.12, 0.24), p(0.38, 0.24), p(0.45, 0.32), p(0.12, 0.32)], color, Stroke::NONE));
            painter.add(PathShape::closed_line(body, st));
        }
        Icon::File => {
            closed(vec![p(0.24, 0.14), p(0.6, 0.14), p(0.78, 0.32), p(0.78, 0.86), p(0.24, 0.86)]);
            line(vec![p(0.6, 0.14), p(0.6, 0.32), p(0.78, 0.32)]);
        }
        Icon::Pc => {
            painter.rect_stroke(Rect::from_min_max(p(0.14, 0.2), p(0.86, 0.66)), 3.0, st, egui::StrokeKind::Middle);
            line(vec![p(0.5, 0.66), p(0.5, 0.8)]);
            line(vec![p(0.32, 0.82), p(0.68, 0.82)]);
        }
        Icon::Drive => {
            painter.rect_stroke(Rect::from_min_max(p(0.12, 0.34), p(0.88, 0.7)), 4.0, st, egui::StrokeKind::Middle);
            painter.circle_filled(p(0.74, 0.52), w, color);
            line(vec![p(0.24, 0.52), p(0.5, 0.52)]);
        }
        Icon::Cloud => {
            let blobs = [(0.32, 0.58, 0.15), (0.52, 0.46, 0.2), (0.72, 0.58, 0.14)];
            let inside = |x: f32, y: f32| {
                y <= 0.72
                    && (((0.32..=0.72).contains(&x) && y >= 0.58)
                        || blobs.iter().any(|&(cx, cy, rad): &(f32, f32, f32)| (x - cx).powi(2) + (y - cy).powi(2) <= rad * rad))
            };
            let pts: Vec<Pos2> = (0..72)
                .map(|i| {
                    let a = i as f32 * std::f32::consts::TAU / 72.0;
                    let (dx, dy) = (a.cos(), a.sin());
                    let mut d = 0.0;
                    while d < 0.6 && inside(0.52 + dx * (d + 0.005), 0.6 + dy * (d + 0.005)) {
                        d += 0.005;
                    }
                    p(0.52 + dx * d, 0.6 + dy * d)
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
        }
        Icon::Network => {
            painter.rect_stroke(Rect::from_min_max(p(0.36, 0.14), p(0.64, 0.36)), 2.0, st, egui::StrokeKind::Middle);
            painter.rect_stroke(Rect::from_min_max(p(0.1, 0.62), p(0.38, 0.84)), 2.0, st, egui::StrokeKind::Middle);
            painter.rect_stroke(Rect::from_min_max(p(0.62, 0.62), p(0.9, 0.84)), 2.0, st, egui::StrokeKind::Middle);
            line(vec![p(0.5, 0.36), p(0.5, 0.5)]);
            line(vec![p(0.24, 0.62), p(0.24, 0.5), p(0.76, 0.5), p(0.76, 0.62)]);
        }
        Icon::Star => {
            let c = p(0.5, 0.53);
            let pts: Vec<Pos2> = (0..10)
                .map(|i| {
                    let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                    let rad = if i % 2 == 0 { 0.34 } else { 0.15 } * s;
                    c + vec2(a.cos(), a.sin()) * rad
                })
                .collect();
            closed(pts);
        }
        Icon::Recent => {
            painter.circle_stroke(p(0.5, 0.5), 0.3 * s, st);
            line(vec![p(0.5, 0.32), p(0.5, 0.5), p(0.64, 0.6)]);
        }
        Icon::Plus => {
            line(vec![p(0.5, 0.25), p(0.5, 0.75)]);
            line(vec![p(0.25, 0.5), p(0.75, 0.5)]);
        }
        Icon::Close => {
            line(vec![p(0.3, 0.3), p(0.7, 0.7)]);
            line(vec![p(0.7, 0.3), p(0.3, 0.7)]);
        }
        Icon::Home => {
            closed(vec![p(0.5, 0.18), p(0.84, 0.48), p(0.74, 0.48), p(0.74, 0.82), p(0.26, 0.82), p(0.26, 0.48), p(0.16, 0.48)]);
        }
        Icon::Desktop => {
            painter.rect_stroke(Rect::from_min_max(p(0.14, 0.2), p(0.86, 0.66)), 3.0, st, egui::StrokeKind::Middle);
            painter.rect_filled(Rect::from_min_max(p(0.22, 0.28), p(0.34, 0.38)), 1.0, color);
            line(vec![p(0.36, 0.82), p(0.64, 0.82)]);
        }
        Icon::Download => {
            line(vec![p(0.5, 0.16), p(0.5, 0.62)]);
            line(vec![p(0.3, 0.44), p(0.5, 0.64), p(0.7, 0.44)]);
            line(vec![p(0.2, 0.84), p(0.8, 0.84)]);
        }
        Icon::Image => {
            painter.rect_stroke(Rect::from_min_max(p(0.14, 0.2), p(0.86, 0.8)), 3.0, st, egui::StrokeKind::Middle);
            line(vec![p(0.18, 0.74), p(0.42, 0.48), p(0.58, 0.64), p(0.68, 0.54), p(0.84, 0.72)]);
            painter.circle_filled(p(0.66, 0.36), w * 1.3, color);
        }
        Icon::Music => {
            line(vec![p(0.4, 0.7), p(0.4, 0.22), p(0.78, 0.16), p(0.78, 0.64)]);
            painter.circle_filled(p(0.32, 0.72), 0.1 * s, color);
            painter.circle_filled(p(0.7, 0.66), 0.1 * s, color);
        }
        Icon::Video => {
            painter.rect_stroke(Rect::from_min_max(p(0.12, 0.24), p(0.88, 0.76)), 4.0, st, egui::StrokeKind::Middle);
            painter.add(Shape::convex_polygon(vec![p(0.42, 0.37), p(0.64, 0.5), p(0.42, 0.63)], color, Stroke::NONE));
        }
        Icon::Docs => {
            closed(vec![p(0.24, 0.14), p(0.6, 0.14), p(0.78, 0.32), p(0.78, 0.86), p(0.24, 0.86)]);
            for y in [0.46, 0.58, 0.7] {
                line(vec![p(0.34, y), p(0.68, y)]);
            }
        }
        Icon::Minimize => {
            line(vec![p(0.28, 0.5), p(0.72, 0.5)]);
        }
        Icon::Maximize => {
            painter.rect_stroke(Rect::from_min_max(p(0.28, 0.28), p(0.72, 0.72)), 2.0, st, egui::StrokeKind::Middle);
        }
        Icon::Restore => {
            painter.rect_stroke(Rect::from_min_max(p(0.26, 0.36), p(0.64, 0.74)), 2.0, st, egui::StrokeKind::Middle);
            line(vec![p(0.38, 0.26), p(0.74, 0.26), p(0.74, 0.62)]);
        }
        Icon::Settings => {
            let c = p(0.5, 0.5);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let d = vec2(a.cos(), a.sin());
                line(vec![c + d * 0.24 * s, c + d * 0.36 * s]);
            }
            painter.circle_stroke(c, 0.22 * s, st);
            painter.circle_filled(c, 0.07 * s, color);
        }
        Icon::Map => {
            painter.rect_stroke(Rect::from_min_max(p(0.14, 0.18), p(0.86, 0.82)), 2.0, st, egui::StrokeKind::Middle);
            line(vec![p(0.5, 0.18), p(0.5, 0.82)]);
            line(vec![p(0.14, 0.56), p(0.5, 0.56)]);
            line(vec![p(0.5, 0.42), p(0.86, 0.42)]);
            line(vec![p(0.68, 0.42), p(0.68, 0.82)]);
        }
        Icon::Rename => {
            painter.rect_stroke(Rect::from_min_max(p(0.12, 0.34), p(0.7, 0.66)), 2.0, st, egui::StrokeKind::Middle);
            line(vec![p(0.8, 0.22), p(0.8, 0.78)]);
            line(vec![p(0.72, 0.22), p(0.88, 0.22)]);
            line(vec![p(0.72, 0.78), p(0.88, 0.78)]);
            line(vec![p(0.24, 0.5), p(0.46, 0.5)]);
        }
        Icon::Split => {
            painter.rect_stroke(Rect::from_min_max(p(0.14, 0.22), p(0.86, 0.78)), 3.0, st, egui::StrokeKind::Middle);
            line(vec![p(0.5, 0.22), p(0.5, 0.78)]);
        }
        Icon::Archive => {
            painter.rect_stroke(Rect::from_min_max(p(0.14, 0.2), p(0.86, 0.38)), 2.0, st, egui::StrokeKind::Middle);
            closed(vec![p(0.2, 0.38), p(0.8, 0.38), p(0.8, 0.82), p(0.2, 0.82)]);
            line(vec![p(0.42, 0.52), p(0.58, 0.52)]);
        }
    }
}

pub fn folder_solid(painter: &egui::Painter, rect: Rect) {
    let s = rect.width().min(rect.height());
    let r = Rect::from_center_size(rect.center(), Vec2::splat(s));
    let p = |x: f32, y: f32| pos2(r.left() + x * s, r.top() + y * s);
    let back = theme::gold().lerp_to_gamma(Color32::BLACK, 0.3);
    let front = theme::gold().lerp_to_gamma(Color32::WHITE, 0.08);
    painter.rect_filled(Rect::from_min_max(p(0.06, 0.16), p(0.46, 0.4)), 0.12 * s, back);
    painter.rect_filled(Rect::from_min_max(p(0.06, 0.26), p(0.94, 0.86)), 0.12 * s, back);
    painter.rect_filled(Rect::from_min_max(p(0.06, 0.36), p(0.94, 0.86)), 0.12 * s, front);
    painter.rect_filled(Rect::from_min_max(p(0.1, 0.38), p(0.9, 0.44)), 0.04 * s, theme::gold().lerp_to_gamma(Color32::WHITE, 0.35));
}

pub fn for_place(label: &str) -> Icon {
    match label {
        "Desktop" => Icon::Desktop,
        "Dokumente" => Icon::Docs,
        "Downloads" => Icon::Download,
        "Bilder" => Icon::Image,
        "Musik" => Icon::Music,
        "Videos" => Icon::Video,
        "Benutzerordner" => Icon::Home,
        l if l.starts_with("OneDrive") => Icon::Cloud,
        _ => Icon::Folder,
    }
}

pub fn button(ui: &mut egui::Ui, icon: Icon, on: bool, enabled: bool, tip: &str) -> bool {
    let size = vec2(32.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let hovered = enabled && resp.hovered();
    let fill = if on {
        theme::row_selected()
    } else if hovered {
        theme::row_hover()
    } else {
        theme::widget()
    };
    let stroke = if on || hovered { Stroke::new(1.0, theme::gold_dim()) } else { Stroke::new(1.0, theme::line()) };
    ui.painter().rect(rect, 8.0, fill, stroke, egui::StrokeKind::Inside);
    let color = if !enabled {
        theme::line()
    } else if on || hovered {
        theme::gold()
    } else {
        theme::text()
    };
    paint(ui.painter(), rect.shrink(7.0), icon, color);
    let resp = resp.on_hover_text(tip);
    enabled && resp.clicked()
}

pub fn small(ui: &mut egui::Ui, icon: Icon, color: Color32, tip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
    let c = if resp.hovered() { theme::gold_bright() } else { color };
    paint(ui.painter(), rect.shrink(3.0), icon, c);
    resp.on_hover_text(tip).clicked()
}
