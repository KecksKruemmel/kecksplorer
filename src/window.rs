use eframe::egui::{self, CursorIcon, ResizeDirection, Sense, Stroke, ViewportCommand, vec2};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};

use crate::icons::{self, Icon};
use crate::theme;

const EDGE: f32 = 5.0;

pub fn round_corners(frame: &eframe::Frame) {
    let Ok(handle) = frame.window_handle() else { return };
    let RawWindowHandle::Win32(h) = handle.as_raw() else { return };
    let pref = DWMWCP_ROUND;
    unsafe {
        DwmSetWindowAttribute(
            h.hwnd.get() as _,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &pref as *const _ as *const _,
            std::mem::size_of_val(&pref) as u32,
        );
    }
}

pub fn maximized(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

pub fn resize_edges(ctx: &egui::Context) {
    if maximized(ctx) {
        return;
    }
    let (pos, pressed, rect) = ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed(), i.content_rect()));
    let Some(p) = pos else { return };
    let (l, r) = (p.x - rect.left() < EDGE, rect.right() - p.x < EDGE);
    let (t, b) = (p.y - rect.top() < EDGE, rect.bottom() - p.y < EDGE);
    let dir = match (l, r, t, b) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (_, true, true, _) => ResizeDirection::NorthEast,
        (true, _, _, true) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::West,
        (_, true, ..) => ResizeDirection::East,
        (_, _, true, _) => ResizeDirection::North,
        (_, _, _, true) => ResizeDirection::South,
        _ => return,
    };
    let cursor = match dir {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    };
    ctx.set_cursor_icon(cursor);
    if pressed {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

pub fn drag_area(ui: &mut egui::Ui, width: f32) {
    let ctx = ui.ctx().clone();
    let (_, resp) = ui.allocate_exact_size(vec2(width.max(0.0), ui.available_height()), Sense::click_and_drag());
    if resp.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized(&ctx)));
    } else if resp.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

pub fn caption_buttons(ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let max = maximized(&ctx);
    let buttons = [
        (Icon::Minimize, "Minimieren", ViewportCommand::Minimized(true)),
        (if max { Icon::Restore } else { Icon::Maximize }, if max { "Wiederherstellen" } else { "Maximieren" }, ViewportCommand::Maximized(!max)),
        (Icon::Close, "Schließen", ViewportCommand::Close),
    ];
    for (icon, tip, cmd) in buttons {
        let (rect, resp) = ui.allocate_exact_size(vec2(44.0, ui.available_height()), Sense::click());
        let close = icon == Icon::Close;
        if resp.hovered() {
            let fill = if close { theme::danger() } else { theme::row_hover() };
            ui.painter().rect(rect.shrink2(vec2(2.0, 5.0)), 6.0, fill, Stroke::NONE, egui::StrokeKind::Inside);
        }
        let color = if resp.hovered() && close { theme::bg() } else if resp.hovered() { theme::gold() } else { theme::muted() };
        let size = if close { 26.0 } else { 22.0 };
        icons::paint(ui.painter(), egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(size)), icon, color);
        if resp.on_hover_text(tip).clicked() {
            ctx.send_viewport_cmd(cmd);
        }
    }
}
