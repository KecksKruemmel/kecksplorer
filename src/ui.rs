use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Key, Margin, Rect, RichText, Sense, Stroke,
    TextureHandle, Vec2, pos2, vec2,
};

use crate::app::{Action, App, Dialog, SortKey, display_name, file_name, resolve_address, thousands};
use crate::fsops::{self, Item};
use crate::icons::{self, Icon};
use crate::settings::ViewMode;
use crate::theme;

const ROW_H: f32 = 26.0;
const TILE_W: f32 = 128.0;
const TILE_H: f32 = 150.0;
const THUMB: f32 = 96.0;

impl App {
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::Panel::top("title")
            .frame(egui::Frame::new().fill(theme::bg()).inner_margin(Margin { left: 10, right: 0, top: 0, bottom: 0 }))
            .show(ui, |ui| self.title_bar(ui));
        egui::Panel::top("tools")
            .frame(egui::Frame::new().fill(theme::card()).inner_margin(Margin::symmetric(10, 7)).stroke(Stroke::new(1.0, theme::line())))
            .show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status")
            .frame(egui::Frame::new().fill(theme::bg()).inner_margin(Margin::symmetric(12, 5)))
            .show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("side")
            .resizable(true)
            .default_size(210.0)
            .frame(egui::Frame::new().fill(theme::bg()).inner_margin(Margin::symmetric(10, 10)))
            .show(ui, |ui| self.sidebar(ui));
        if self.settings.preview && self.preview.is_some() {
            egui::Panel::right("preview")
                .resizable(true)
                .default_size(300.0)
                .frame(egui::Frame::new().fill(theme::bg()).inner_margin(Margin::same(12)))
                .show(ui, |ui| self.preview_panel(ui));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::panel()).inner_margin(Margin::symmetric(8, 6)))
            .show(ui, |ui| {
                if self.searching() {
                    self.results_list(ui);
                } else if self.other.is_some() {
                    self.split_view(ui);
                } else {
                    self.pane_content(ui, true);
                }
                self.drop_hint(ui);
            });
        self.palette_window(&ctx);
        self.dialogs(&ctx);
        self.tool_windows(&ctx);
    }

    fn pane_content(&mut self, ui: &mut egui::Ui, active: bool) {
        if self.cur().path.is_none() {
            self.this_pc(ui);
        } else if self.settings.view == ViewMode::Map && active {
            self.map_view(ui);
        } else if self.settings.view == ViewMode::Grid {
            self.grid(ui);
        } else {
            self.file_list(ui);
        }
    }

    fn split_view(&mut self, ui: &mut egui::Ui) {
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        let mid = full.center().x;
        let sides = [
            Rect::from_min_max(full.min, pos2(mid - 4.0, full.max.y)),
            Rect::from_min_max(pos2(mid + 4.0, full.min.y), full.max),
        ];
        ui.painter().line_segment([pos2(mid, full.top()), pos2(mid, full.bottom())], Stroke::new(1.0, theme::line()));
        let mut activate = false;
        for (k, rect) in sides.into_iter().enumerate() {
            let active = (k == 1) == self.right_active;
            if !active {
                self.swap_panes();
            }
            let pressed = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p)));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt(("pane", k)));
            let head = Rect::from_min_size(rect.min, vec2(rect.width(), 26.0));
            let title = self.cur().path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "Dieser PC".into());
            child.painter().rect_filled(head, 6.0, if active { theme::row_selected() } else { theme::card() });
            icons::folder_solid(child.painter(), Rect::from_min_size(head.min + vec2(8.0, 5.0), vec2(16.0, 16.0)));
            child.painter().with_clip_rect(head.shrink(4.0)).text(head.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, title, FontId::proportional(12.5), if active { theme::gold_bright() } else { theme::muted() });
            child.add_space(32.0);
            self.pane_content(&mut child, active);
            if !active {
                self.swap_panes();
                activate |= pressed;
            }
        }
        if activate {
            self.swap_panes();
            self.right_active = !self.right_active;
        }
    }

    fn title_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.set_height(38.0);
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(20.0, 20.0)));
            ui.add_space(6.0);
            let mut close = None;
            for i in 0..self.tabs.len() {
                let active = i == self.current;
                let title = truncate(&self.tabs[i].title(), 22);
                let (fill, stroke) = if active { (theme::card(), Stroke::new(1.0, theme::line())) } else { (theme::bg(), Stroke::NONE) };
                let inner = egui::Frame::new()
                    .fill(fill)
                    .stroke(stroke)
                    .corner_radius(CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 })
                    .inner_margin(Margin { left: 12, right: 6, top: 7, bottom: 7 })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let color = if active { theme::gold() } else { theme::muted() };
                            let label = ui.add(egui::Label::new(RichText::new(title).color(color)).sense(Sense::click()));
                            if label.clicked() {
                                self.current = i;
                            }
                            if label.middle_clicked() {
                                close = Some(i);
                            }
                            if self.tabs.len() > 1 && icons::small(ui, Icon::Close, theme::muted(), "Tab schließen (Strg+W)") {
                                close = Some(i);
                            }
                        });
                    });
                let resp = inner.response.interact(Sense::click());
                if active {
                    let r = inner.response.rect;
                    ui.painter().line_segment([pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 10.0, r.top() + 1.0)], Stroke::new(2.0, theme::gold()));
                } else if resp.hovered() {
                    ui.painter().rect_filled(inner.response.rect.shrink(2.0), 6.0, theme::row_hover());
                }
                if resp.clicked() {
                    self.current = i;
                }
                if resp.middle_clicked() {
                    close = Some(i);
                }
            }
            ui.add_space(2.0);
            if icons::small(ui, Icon::Plus, theme::gold(), "Neuer Tab (Strg+T)") {
                let p = self.cur().path.clone();
                self.new_tab(&ctx, p);
            }
            if let Some(i) = close {
                self.close_tab(i);
            }
            let pill = if self.update.is_some() { 120.0 } else { 0.0 };
            let rest = ui.available_width() - 3.0 * 44.0 - 44.0 - pill;
            crate::window::drag_area(ui, rest);
            if let Some(v) = &self.update {
                let b = egui::Button::new(RichText::new(format!("Update {v}")).size(12.0).strong().color(theme::bg())).fill(theme::gold()).corner_radius(12);
                if ui.add_sized([112.0, 24.0], b).on_hover_text("Neue Version auf GitHub ansehen").clicked() {
                    fsops::open(Path::new(crate::update::RELEASES));
                }
            }
            let (r, resp) = ui.allocate_exact_size(vec2(40.0, 38.0), Sense::click());
            let c = if resp.hovered() || self.settings_open { theme::gold() } else { theme::muted() };
            icons::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(20.0)), Icon::Settings, c);
            if resp.on_hover_text("Einstellungen").clicked() {
                self.settings_open = !self.settings_open;
            }
            crate::window::caption_buttons(ui);
        });
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (can_back, can_fwd, has_parent) = {
                let t = self.cur();
                (!t.back.is_empty(), !t.forward.is_empty(), t.path.is_some())
            };
            if icons::button(ui, Icon::Back, false, can_back, "Zurück (Alt+←)") {
                self.go_back(&ctx);
            }
            if icons::button(ui, Icon::Forward, false, can_fwd, "Vor (Alt+→)") {
                self.go_forward(&ctx);
            }
            if icons::button(ui, Icon::Up, false, has_parent, "Hoch (Alt+↑)") {
                self.go_up(&ctx);
            }
            if icons::button(ui, Icon::Refresh, false, true, "Neu laden (F5)") {
                self.refresh(&ctx);
            }
            ui.add_space(4.0);

            let right_w = 300.0 + 5.0 * 34.0;
            let addr_w = (ui.available_width() - right_w).max(160.0);
            self.address_bar(ui, addr_w);
            ui.add_space(6.0);
            self.search_box(ui);

            for (mode, icon, tip) in [(ViewMode::List, Icon::List, "Liste (Strg+1)"), (ViewMode::Grid, Icon::Grid, "Kacheln (Strg+2)"), (ViewMode::Map, Icon::Map, "Speicher-Karte (Strg+3)")] {
                let on = self.settings.view == mode;
                if icons::button(ui, icon, on, true, tip) {
                    self.settings.view = mode;
                    self.settings.save();
                }
            }
            if icons::button(ui, Icon::Split, self.other.is_some(), true, "Zwei Ordner nebeneinander (Strg+D)") {
                self.toggle_split(&ctx);
            }
            if icons::button(ui, Icon::Preview, self.settings.preview, true, "Vorschau (Alt+P)") {
                self.settings.preview = !self.settings.preview;
                self.settings.save();
            }
        });
    }

    fn address_bar(&mut self, ui: &mut egui::Ui, width: f32) {
        let ctx = ui.ctx().clone();
        let editing = self.cur().editing_address;
        if editing {
            let tab = &mut self.tabs[self.current];
            let r = ui.add(
                egui::TextEdit::singleline(&mut tab.address)
                    .desired_width(width)
                    .margin(Margin::symmetric(8, 5))
                    .hint_text("Pfad oder \\\\server\\freigabe"),
            );
            if !r.has_focus() && !r.lost_focus() {
                r.request_focus();
            }
            if r.lost_focus() {
                tab.editing_address = false;
                if ui.input(|i| i.key_pressed(Key::Enter)) {
                    let text = tab.address.trim().trim_matches('"').to_string();
                    if text.is_empty() || text.eq_ignore_ascii_case("Dieser PC") {
                        self.navigate(&ctx, None);
                    } else if let Some(p) = resolve_address(&text) {
                        let p = PathBuf::from(p);
                        if p.is_file() {
                            fsops::open(&p);
                        } else {
                            self.navigate(&ctx, Some(p));
                        }
                    }
                } else {
                    tab.address = crate::app::address_of(&tab.path);
                }
            }
            return;
        }

        let path = self.cur().path.clone();
        let mut go: Option<Option<PathBuf>> = None;
        let frame = egui::Frame::new()
            .fill(theme::bg())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(6, 3));
        let resp = frame
            .show(ui, |ui| {
                ui.set_width(width - 12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let (pc_rect, pc) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                    icons::paint(ui.painter(), pc_rect.shrink(3.0), Icon::Pc, if pc.hovered() || path.is_none() { theme::gold() } else { theme::muted() });
                    if pc.on_hover_text("Dieser PC").clicked() {
                        go = Some(None);
                    }
                    if let Some(p) = &path {
                        let chain: Vec<&Path> = p.ancestors().collect::<Vec<_>>().into_iter().rev().collect();
                        let skip = chain.len().saturating_sub(6);
                        if skip > 0 {
                            ui.label(RichText::new("›  …").color(theme::muted()));
                        }
                        for (k, a) in chain.iter().enumerate().skip(skip) {
                            ui.label(RichText::new("›").color(theme::muted()));
                            let name = a
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| a.display().to_string().trim_end_matches('\\').to_string());
                            if crumb(ui, &name, k == chain.len() - 1) {
                                go = Some(Some(a.to_path_buf()));
                            }
                        }
                    }
                    let rest = ui.allocate_response(vec2(ui.available_width(), 22.0), Sense::click());
                    if rest.clicked() {
                        self.tabs[self.current].editing_address = true;
                    }
                    rest.on_hover_cursor(egui::CursorIcon::Text);
                });
            })
            .response;
        let _ = resp;
        if let Some(target) = go {
            self.navigate(&ctx, target);
        }
    }

    fn search_box(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let here = self.search_here;
        let hint = if here { "In diesem Ordner suchen" } else { "Überall suchen  (Strg+F)" };
        let (glass, _) = ui.allocate_exact_size(vec2(20.0, 28.0), Sense::hover());
        icons::paint(ui.painter(), glass.shrink2(vec2(0.0, 4.0)), Icon::Search, if self.searching() { theme::gold() } else { theme::muted() });
        let search = ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .desired_width(230.0)
                .margin(Margin::symmetric(8, 5))
                .hint_text(hint),
        );
        if std::mem::take(&mut self.focus_search) {
            search.request_focus();
        }
        if search.changed() {
            self.run_search(&ctx);
        }
        if search.has_focus() && !self.results.is_empty() {
            if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
                self.result_selected = Some(0);
                search.surrender_focus();
            }
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                let h = &self.results[self.result_selected.unwrap_or(0)];
                let (p, d) = (h.path.clone(), h.is_dir);
                self.open_item(&ctx, p, d);
            }
        }
        let scope_icon = if here { Icon::Folder } else { Icon::Globe };
        let tip = if here { "Sucht nur im aktuellen Ordner" } else { "Sucht auf allen Laufwerken" };
        if icons::button(ui, scope_icon, here, true, tip) {
            self.search_here = !self.search_here;
            if self.searching() {
                self.run_search(&ctx);
            }
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(26.0, 26.0)));
            ui.label(RichText::new("Kecksplorer").size(17.0).strong().color(theme::gold()));
        });
        ui.add_space(10.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let current = self.cur().path.clone();
            let mut go: Option<Option<PathBuf>> = None;
            let mut unpin = None;

            section(ui, "ORTE");
            if side_item(ui, Icon::Pc, "Dieser PC", current.is_none()) {
                go = Some(None);
            }
            for (label, path) in &self.places {
                if side_item(ui, icons::for_place(label), label, current.as_deref() == Some(path.as_path())) {
                    go = Some(Some(path.clone()));
                }
            }

            section(ui, "LAUFWERKE");
            for (root, kind) in fsops::drives() {
                let icon = if kind == fsops::DRIVE_REMOTE { Icon::Network } else { Icon::Drive };
                let label = root.display().to_string();
                if side_item(ui, icon, &label, current.as_deref() == Some(root.as_path())) {
                    go = Some(Some(root));
                }
            }

            section(ui, "FAVORITEN");
            if self.settings.favorites.is_empty() {
                ui.label(RichText::new("Rechtsklick auf Ordner\n→ Zu Favoriten").small().color(theme::muted()));
            }
            for fav in &self.settings.favorites {
                let sel = current.as_deref() == Some(fav.as_path());
                let r = side_item_resp(ui, Icon::Star, &display_name(fav), sel).on_hover_text(fav.display().to_string());
                if r.clicked() {
                    go = Some(Some(fav.clone()));
                }
                r.context_menu(|ui| {
                    if ui.button("Aus Favoriten entfernen").clicked() {
                        unpin = Some(fav.clone());
                        ui.close();
                    }
                });
            }

            if !self.settings.recent.is_empty() {
                section(ui, "ZULETZT");
                for p in self.settings.recent.iter().take(6) {
                    if side_item_resp(ui, Icon::Recent, &display_name(p), false)
                        .on_hover_text(p.display().to_string())
                        .clicked()
                    {
                        go = Some(Some(p.clone()));
                    }
                }
            }

            if let Some(p) = unpin {
                self.toggle_favorite(&p);
            }
            if let Some(target) = go {
                self.navigate(&ctx, target);
            }
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            if self.searching() {
                if self.searching_now {
                    ui.spinner();
                }
                ui.label(format!("{} Treffer", thousands(self.result_total)));
                ui.label(RichText::new(format!("{} ms", self.result_ms)).color(theme::gold()));
                if self.result_total > self.results.len() {
                    ui.label(RichText::new(format!("beste {} angezeigt", self.results.len())).color(theme::muted()));
                }
            } else {
                let t = self.cur();
                ui.label(plural(t.view.len(), "Element", "Elemente"));
                let sel: Vec<&Item> = t.view.iter().map(|&i| &t.items[i]).filter(|i| t.selection.contains(&i.path)).collect();
                if !sel.is_empty() {
                    let bytes: u64 = sel.iter().map(|i| i.size).sum();
                    let mut text = format!("{} ausgewählt", sel.len());
                    if bytes > 0 {
                        text.push_str(&format!(" · {}", fsops::format_size(bytes)));
                    }
                    ui.label(RichText::new(text).color(theme::gold()));
                }
                if let Some((_, Some(g))) = &self.git {
                    ui.add_space(10.0);
                    let changes = if g.count == 0 { "sauber".to_string() } else { plural(g.count, "Änderung", "Änderungen") };
                    ui.label(RichText::new(format!("Git  {}  ·  {changes}", g.branch)).color(theme::gold_dim().lerp_to_gamma(theme::gold(), 0.6)));
                }
            }
            if let Some((msg, at)) = &self.status
                && at.elapsed().as_secs() < 4
            {
                ui.label(RichText::new(format!("  {msg}")).color(theme::gold_bright()));
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let (building, count) = {
                    let st = self.index.lock().unwrap_or_else(|e| e.into_inner());
                    (st.building, st.index.as_ref().map_or(0, |i| i.entries.len()))
                };
                if building {
                    ui.spinner();
                    ctx.request_repaint_after(Duration::from_millis(300));
                    let n = self.progress.load(Ordering::Relaxed);
                    let text = if count > 0 && n == 0 {
                        format!("{} im Index · wird aktualisiert", thousands(count))
                    } else {
                        format!("Index wird aufgebaut · {}", thousands(n))
                    };
                    ui.label(RichText::new(text).color(theme::muted()));
                } else {
                    if ui
                        .add(egui::Button::new(RichText::new("Index neu").small().color(theme::muted())).frame(false))
                        .on_hover_text("Alle festen Laufwerke neu einlesen")
                        .clicked()
                    {
                        self.start_index(&ctx, true);
                    }
                    ui.label(RichText::new(format!("{} im Index", thousands(count))).color(theme::muted()));
                }
                let mut hidden = self.settings.show_hidden;
                if ui.checkbox(&mut hidden, "Versteckte").on_hover_text("Strg+H").changed() {
                    self.settings.show_hidden = hidden;
                    self.settings.save();
                    self.tab().resort(hidden);
                }
            });
        });
    }

    fn header(&mut self, ui: &mut egui::Ui, cols: &[f32; 4]) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        let labels = [
            ("Name", SortKey::Name),
            ("Geändert", SortKey::Modified),
            ("Typ", SortKey::Kind),
            ("Größe", SortKey::Size),
        ];
        let mut x = rect.left();
        let mut changed = false;
        let painter = ui.painter_at(rect);
        let tab = &mut self.tabs[self.current];
        for (k, (label, key)) in labels.iter().enumerate() {
            if cols[k] == 0.0 {
                continue;
            }
            let cell = Rect::from_min_size(pos2(x, rect.top()), vec2(cols[k], ROW_H));
            let r = ui.interact(cell, ui.scope_id().with(("hdr", k)), Sense::click());
            let arrow = match (tab.sort == *key, tab.ascending) {
                (true, true) => " ▲",
                (true, false) => " ▼",
                _ => "",
            };
            let color = if r.hovered() || tab.sort == *key { theme::gold() } else { theme::muted() };
            let (anchor, px) = if k == 3 { (Align2::RIGHT_CENTER, cell.right() - 10.0) } else { (Align2::LEFT_CENTER, x + 10.0) };
            painter.text(pos2(px, rect.center().y), anchor, format!("{label}{arrow}"), FontId::proportional(12.5), color);
            if r.clicked() {
                if tab.sort == *key {
                    tab.ascending = !tab.ascending;
                } else {
                    tab.sort = *key;
                    tab.ascending = true;
                }
                changed = true;
            }
            x += cols[k];
        }
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, theme::line()));
        if changed {
            let show = self.settings.show_hidden;
            self.tab().resort(show);
        }
    }

    fn empty_or_error(&self, ui: &mut egui::Ui) -> bool {
        let tab = self.cur();
        if tab.loading && tab.items.is_empty() {
            centered_note(ui, "Lade…", true);
            return true;
        }
        if let Some(err) = &tab.error {
            centered_note(ui, &format!("Ordner nicht lesbar\n{err}"), false);
            return true;
        }
        if tab.view.is_empty() {
            centered_note(ui, "Dieser Ordner ist leer", false);
            return true;
        }
        false
    }

    fn file_list(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let total_w = ui.available_width();
        let kind_w = if total_w >= 530.0 { 100.0 } else { 0.0 };
        let date_w = if total_w >= 430.0 { 150.0 } else { 0.0 };
        let cols = [(total_w - date_w - kind_w - 100.0).max(120.0), date_w, kind_w, 100.0];
        self.header(ui, &cols);
        let bg = ui.interact(ui.available_rect_before_wrap(), ui.scope_id().with("bg"), Sense::click());
        let mut action = None;
        if !self.empty_or_error(ui) {
            let n = self.cur().view.len();
            let scroll_to = if self.cur().scroll_to_cursor { self.cur().cursor } else { None };
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, ROW_H, n, |ui, range| {
                    for row in range {
                        let Some(item) = self.cur().item_at(row).cloned() else { continue };
                        let (rect, r) = ui.allocate_exact_size(vec2(total_w, ROW_H), Sense::click_and_drag());
                        if scroll_to == Some(row) {
                            r.scroll_to_me(None);
                        }
                        let tab = self.cur();
                        let selected = tab.selection.contains(&item.path);
                        let focused = tab.cursor == Some(row);
                        paint_row_bg(ui, rect, selected, focused, r.hovered(), row);
                        let icon = if item.is_dir { None } else { self.icon_for(&ctx, &item.path, false) };
                        let p = ui.painter_at(rect);
                        let name_rect = Rect::from_min_max(rect.min, pos2(rect.left() + cols[0] - 8.0, rect.bottom()));
                        draw_icon(&ui.painter_at(name_rect), icon.as_ref(), pos2(rect.left() + 10.0, rect.center().y), 18.0, item.is_dir);
                        let color = if item.hidden { theme::muted() } else if selected { theme::gold_bright() } else { theme::text() };
                        let name_galley = ui.painter_at(name_rect).text(pos2(rect.left() + 36.0, rect.center().y), Align2::LEFT_CENTER, &item.name, FontId::proportional(13.5), color);
                        if let Some(mark) = self.git_mark(&item.path) {
                            let (label, c) = git_style(mark);
                            ui.painter_at(name_rect).text(pos2(name_galley.right() + 8.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(11.0), c);
                        }
                        let mut x = rect.left() + cols[0];
                        if cols[1] > 0.0 {
                            let date = item.modified.map(fsops::format_time).unwrap_or_default();
                            p.text(pos2(x + 10.0, rect.center().y), Align2::LEFT_CENTER, date, FontId::proportional(12.5), theme::muted());
                        }
                        x += cols[1];
                        if cols[2] > 0.0 {
                            p.text(pos2(x + 10.0, rect.center().y), Align2::LEFT_CENTER, fsops::type_label(&item), FontId::proportional(12.5), theme::muted());
                        }
                        x += cols[2];
                        if !item.is_dir {
                            p.text(pos2(x + cols[3] - 10.0, rect.center().y), Align2::RIGHT_CENTER, fsops::format_size(item.size), FontId::proportional(12.5), theme::muted());
                        } else if self.settings.folder_sizes && item.drive.is_none() && crate::archive::split(&item.path).is_none() {
                            let text = match self.sizes.get(&item.path) {
                                Some(s) => fsops::format_size(s),
                                None => "…".to_string(),
                            };
                            p.text(pos2(x + cols[3] - 10.0, rect.center().y), Align2::RIGHT_CENTER, text, FontId::proportional(12.5), theme::gold_dim().lerp_to_gamma(theme::muted(), 0.5));
                        }
                        if let Some(a) = self.item_interaction(ui, &r, row, &item) {
                            action = Some(a);
                        }
                    }
                });
        }
        self.tab().scroll_to_cursor = false;
        self.background_menu(&bg, &mut action);
        self.apply(&ctx, action);
    }

    fn grid(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let bg = ui.interact(ui.available_rect_before_wrap(), ui.scope_id().with("bg"), Sense::click());
        let mut action = None;
        if !self.empty_or_error(ui) {
            let total_w = ui.available_width();
            let cols = ((total_w / TILE_W).floor() as usize).max(1);
            self.grid_cols = cols;
            let gap = (total_w - cols as f32 * TILE_W) / cols as f32;
            let n = self.cur().view.len();
            let rows = n.div_ceil(cols);
            let scroll_to = if self.cur().scroll_to_cursor { self.cur().cursor } else { None };
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, TILE_H, rows, |ui, range| {
                    for r_i in range {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for c in 0..cols {
                                let row = r_i * cols + c;
                                let Some(item) = self.cur().item_at(row).cloned() else { break };
                                let (rect, r) = ui.allocate_exact_size(vec2(TILE_W, TILE_H - 6.0), Sense::click_and_drag());
                                if scroll_to == Some(row) {
                                    r.scroll_to_me(None);
                                }
                                let tab = self.cur();
                                let selected = tab.selection.contains(&item.path);
                                let focused = tab.cursor == Some(row);
                                let bg = if selected { theme::row_selected() } else if r.hovered() { theme::row_hover() } else { Color32::TRANSPARENT };
                                ui.painter().rect_filled(rect, 10.0, bg);
                                if focused || selected {
                                    ui.painter().rect_stroke(rect, 10.0, Stroke::new(1.0, theme::gold_dim()), egui::StrokeKind::Inside);
                                }
                                let thumb_rect = Rect::from_center_size(pos2(rect.center().x, rect.top() + 8.0 + THUMB / 2.0), Vec2::splat(THUMB));
                                let tex = self.thumb_for(&ctx, &item.path, 128).or_else(|| self.icon_for(&ctx, &item.path, item.is_dir));
                                draw_fitted(ui, tex.as_ref(), thumb_rect, item.is_dir);
                                let color = if item.hidden { theme::muted() } else if selected { theme::gold_bright() } else { theme::text() };
                                let mut job = egui::text::LayoutJob::single_section(item.name.clone(), egui::TextFormat::simple(FontId::proportional(12.5), color));
                                job.wrap = egui::text::TextWrapping { max_width: TILE_W - 12.0, max_rows: 2, break_anywhere: true, overflow_character: Some('…') };
                                job.halign = Align::Center;
                                let galley = ui.painter().layout_job(job);
                                ui.painter().galley(pos2(rect.center().x, thumb_rect.bottom() + 8.0), galley, color);
                                if let Some(a) = self.item_interaction(ui, &r, row, &item) {
                                    action = Some(a);
                                }
                            }
                        });
                    }
                });
        }
        self.tab().scroll_to_cursor = false;
        self.background_menu(&bg, &mut action);
        self.apply(&ctx, action);
    }

    fn item_interaction(&self, ui: &egui::Ui, r: &egui::Response, row: usize, item: &Item) -> Option<Action> {
        let mut action = None;
        let mods = ui.input(|i| i.modifiers);
        if r.clicked() {
            action = Some(Action::Click { row, ctrl: mods.ctrl, shift: mods.shift });
        }
        if r.secondary_clicked() {
            action = Some(Action::ContextSelect(row));
        }
        if r.double_clicked() {
            action = Some(Action::Open(item.path.clone(), item.is_dir));
        }
        r.context_menu(|ui| {
            let mut targets = self.cur().selected_paths();
            if !targets.contains(&item.path) {
                targets = vec![item.path.clone()];
            }
            if let Some(a) = item_menu(ui, &item.path, item.is_dir, targets, false, self.settings.favorites.contains(&item.path)) {
                action = Some(a);
            }
        });
        action
    }

    fn background_menu(&self, bg: &egui::Response, action: &mut Option<Action>) {
        let Some(dir) = self.cur().path.clone() else { return };
        if bg.clicked() && action.is_none() {
            *action = Some(Action::Click { row: usize::MAX, ctrl: false, shift: false });
        }
        bg.context_menu(|ui| {
            if ui.button("Neuer Ordner     Strg+Umschalt+N").clicked() {
                *action = Some(Action::NewFolder);
                ui.close();
            }
            if ui.button("Einfügen     Strg+V").clicked() {
                *action = Some(Action::Paste(dir.clone()));
                ui.close();
            }
            if ui.button("Duplikate hier suchen").clicked() {
                *action = Some(Action::FindDupes(dir.clone()));
                ui.close();
            }
            ui.separator();
            if ui.button("Terminal hier").clicked() {
                *action = Some(Action::Terminal(dir.clone()));
                ui.close();
            }
            if ui.button("Im Windows-Explorer öffnen").clicked() {
                *action = Some(Action::SystemExplorer(dir.clone()));
                ui.close();
            }
            if ui.button("Eigenschaften").clicked() {
                *action = Some(Action::Properties(dir.clone()));
                ui.close();
            }
        });
    }

    fn this_pc(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut action = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(10.0);
            ui.label(RichText::new("Laufwerke").size(18.0).color(theme::gold()));
            ui.add_space(8.0);
            if self.cur().loading && self.cur().items.is_empty() {
                ui.spinner();
            }
            let items: Vec<Item> = self.cur().items.clone();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                for item in &items {
                    let Some(info) = &item.drive else { continue };
                    let (rect, r) = ui.allocate_exact_size(vec2(300.0, 84.0), Sense::click());
                    let fill = if r.hovered() { theme::row_hover() } else { theme::card() };
                    ui.painter().rect(rect, 12.0, fill, Stroke::new(1.0, if r.hovered() { theme::gold_dim() } else { theme::line() }), egui::StrokeKind::Inside);
                    let icon = self.icon_for(&ctx, &item.path, true);
                    draw_icon(ui.painter(), icon.as_ref(), pos2(rect.left() + 16.0, rect.top() + 30.0), 34.0, true);
                    let name = format!("{} ({})", info.label, item.name.trim_end_matches('\\'));
                    ui.painter().text(pos2(rect.left() + 62.0, rect.top() + 22.0), Align2::LEFT_CENTER, name, FontId::proportional(14.0), theme::text());
                    if info.total > 0 {
                        let used = 1.0 - info.free as f32 / info.total as f32;
                        let bar = Rect::from_min_size(pos2(rect.left() + 62.0, rect.top() + 40.0), vec2(rect.width() - 80.0, 8.0));
                        ui.painter().rect_filled(bar, 4.0, theme::bg());
                        let fill_color = if used > 0.9 { theme::danger() } else { theme::gold() };
                        ui.painter().rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * used, bar.height())), 4.0, fill_color);
                        let text = format!("{} frei von {}", fsops::format_size(info.free), fsops::format_size(info.total));
                        ui.painter().text(pos2(rect.left() + 62.0, rect.top() + 64.0), Align2::LEFT_CENTER, text, FontId::proportional(12.0), theme::muted());
                    }
                    if r.clicked() {
                        action = Some(Action::Navigate(Some(item.path.clone())));
                    }
                    r.context_menu(|ui| {
                        if ui.button("In neuem Tab öffnen").clicked() {
                            action = Some(Action::OpenInTab(item.path.clone()));
                            ui.close();
                        }
                        if ui.button("Eigenschaften").clicked() {
                            action = Some(Action::Properties(item.path.clone()));
                            ui.close();
                        }
                    });
                }
            });

            ui.add_space(24.0);
            ui.label(RichText::new("Orte").size(18.0).color(theme::gold()));
            ui.add_space(8.0);
            let places = self.places.clone();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                for (label, path) in &places {
                    let (rect, r) = ui.allocate_exact_size(vec2(180.0, 56.0), Sense::click());
                    let fill = if r.hovered() { theme::row_hover() } else { theme::card() };
                    ui.painter().rect(rect, 12.0, fill, Stroke::new(1.0, if r.hovered() { theme::gold_dim() } else { theme::line() }), egui::StrokeKind::Inside);
                    let icon = self.thumb_for(&ctx, path, 48);
                    draw_icon(ui.painter(), icon.as_ref(), pos2(rect.left() + 12.0, rect.center().y), 28.0, true);
                    ui.painter().text(pos2(rect.left() + 50.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.5), theme::text());
                    if r.clicked() {
                        action = Some(Action::Navigate(Some(path.clone())));
                    }
                }
            });

            ui.add_space(24.0);
            ui.label(RichText::new("Tipps").size(18.0).color(theme::gold()));
            ui.add_space(6.0);
            for (keys, text) in [
                ("Strg+F", "Sofort-Suche über alle Laufwerke"),
                ("Strg+P", "Zu jedem Ordner springen"),
                ("ext:png typ:ordner", "Filter in der Suche"),
                ("Strg+2", "Kachelansicht mit Vorschaubildern"),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(keys).monospace().color(theme::gold_bright()));
                    ui.label(RichText::new(text).color(theme::muted()));
                });
            }
        });
        self.apply(&ctx, action);
    }

    fn results_list(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if !self.index_ready() {
            centered_note(ui, "Index wird beim ersten Start aufgebaut…", true);
            return;
        }
        if self.results.is_empty() && !self.searching_now {
            centered_note(ui, "Nichts gefunden", false);
            return;
        }
        let total_w = ui.available_width();
        let row_h = 38.0;
        let mut action = None;
        let n = self.results.len();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, row_h, n, |ui, range| {
                for row in range {
                    let (path, is_dir) = {
                        let h = &self.results[row];
                        (h.path.clone(), h.is_dir)
                    };
                    let (rect, r) = ui.allocate_exact_size(vec2(total_w, row_h), Sense::click());
                    let selected = self.result_selected == Some(row);
                    paint_row_bg(ui, rect, selected, selected, r.hovered(), row);
                    let icon = if is_dir { None } else { self.icon_for(&ctx, &path, false) };
                    let p = ui.painter_at(rect);
                    draw_icon(&p, icon.as_ref(), pos2(rect.left() + 10.0, rect.center().y), 22.0, is_dir);
                    let name = file_name(&path);
                    let terms: Vec<String> = self.search.split_whitespace().filter(|t| !t.contains(':')).map(str::to_lowercase).collect();
                    let job = highlight(&name, &terms, FontId::proportional(13.5));
                    let galley = ui.painter().layout_job(job);
                    p.galley(pos2(rect.left() + 42.0, rect.top() + 3.0), galley, theme::text());
                    let parent = path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                    p.text(pos2(rect.left() + 42.0, rect.bottom() - 10.0), Align2::LEFT_CENTER, parent, FontId::proportional(11.5), theme::muted());
                    if r.clicked() || r.secondary_clicked() {
                        action = Some(Action::ResultClick(row));
                    }
                    if r.double_clicked() {
                        action = Some(Action::Open(path.clone(), is_dir));
                    }
                    r.context_menu(|ui| {
                        if let Some(a) = item_menu(ui, &path, is_dir, vec![path.clone()], true, self.settings.favorites.contains(&path)) {
                            action = Some(a);
                        }
                    });
                }
            });
        self.apply(&ctx, action);
    }

    fn preview_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Some(path) = self.preview.as_ref().map(|p| p.path.clone()) else { return };
        let item = if self.searching() {
            None
        } else {
            self.cur().cursor_item().cloned()
        };
        let is_dir = item.as_ref().map_or_else(|| path.is_dir(), |i| i.is_dir);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width();
            let has_text = self.preview.as_ref().is_some_and(|p| p.text.is_some());
            let side = if has_text { 120.0 } else { w.min(280.0) };
            let (rect, _) = ui.allocate_exact_size(vec2(w, side), Sense::hover());
            ui.painter().rect_filled(rect, 12.0, theme::card());
            let tex = self.thumb_for(&ctx, &path, 256).or_else(|| if is_dir { None } else { self.icon_for(&ctx, &path, false) });
            draw_fitted(ui, tex.as_ref(), rect.shrink(14.0), is_dir);
            ui.add_space(10.0);
            ui.label(RichText::new(file_name(&path)).size(15.0).strong().color(theme::text()));
            ui.add_space(4.0);
            let meta = item.clone().or_else(|| {
                std::fs::metadata(&path).ok().map(|m| Item {
                    name: file_name(&path),
                    path: path.clone(),
                    is_dir: m.is_dir(),
                    size: m.len(),
                    modified: m.modified().ok(),
                    hidden: false,
                    drive: None,
                })
            });
            if let Some(m) = meta {
                info_row(ui, "Typ", &fsops::type_label(&m));
                if !m.is_dir {
                    info_row(ui, "Größe", &fsops::format_size(m.size));
                }
                if let Some(t) = m.modified {
                    info_row(ui, "Geändert", &fsops::format_time(t));
                }
            }
            info_row(ui, "Ort", &path.parent().map(|p| p.display().to_string()).unwrap_or_default());
            if let Some(text) = self.preview.as_ref().and_then(|p| p.text.clone()) {
                ui.add_space(10.0);
                egui::Frame::new().fill(theme::bg()).corner_radius(8).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(text).monospace().size(11.5).color(theme::text()));
                });
            }
        });
    }

    fn drop_hint(&self, ui: &mut egui::Ui) {
        let hovering = ui.input(|i| !i.raw.hovered_files.is_empty());
        if !hovering || self.cur().path.is_none() {
            return;
        }
        let rect = ui.max_rect().shrink(10.0);
        ui.painter().rect(rect, 14.0, Color32::from_black_alpha(170), Stroke::new(2.0, theme::gold()), egui::StrokeKind::Inside);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Hier ablegen zum Kopieren  ·  Umschalt = Verschieben", FontId::proportional(18.0), theme::gold());
    }

    fn palette_window(&mut self, ctx: &egui::Context) {
        if !self.palette.open {
            return;
        }
        let mut go = None;
        let mut close = false;
        egui::Area::new(egui::Id::unique("palette_dim"))
            .order(egui::Order::Background)
            .fixed_pos(pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen = ctx.content_rect();
                ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(140));
                if ui.allocate_rect(screen, Sense::click()).clicked() {
                    close = true;
                }
            });
        egui::Window::new("palette")
            .title_bar(false)
            .resizable(false)
            .fixed_size(vec2(600.0, 0.0))
            .anchor(Align2::CENTER_TOP, [0.0, 90.0])
            .order(egui::Order::Foreground)
            .frame(egui::Frame::new().fill(theme::card()).stroke(Stroke::new(1.0, theme::gold_dim())).corner_radius(14).inner_margin(Margin::same(12)))
            .show(ctx, |ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.palette.query)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(17.0))
                        .margin(Margin::symmetric(10, 8))
                        .hint_text("Ordner, Favorit oder Ort…"),
                );
                if std::mem::take(&mut self.palette.focus) || !r.has_focus() {
                    r.request_focus();
                }
                if r.changed() || self.palette.entries.is_empty() && self.palette.query.is_empty() {
                    self.palette.selected = 0;
                    self.update_palette();
                }
                let n = self.palette.entries.len();
                if ui.input(|i| i.key_pressed(Key::ArrowDown)) && n > 0 {
                    self.palette.selected = (self.palette.selected + 1) % n;
                }
                if ui.input(|i| i.key_pressed(Key::ArrowUp)) && n > 0 {
                    self.palette.selected = (self.palette.selected + n - 1) % n;
                }
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
                if ui.input(|i| i.key_pressed(Key::Enter))
                    && let Some((_, _, p)) = self.palette.entries.get(self.palette.selected)
                {
                    go = Some(p.clone());
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    for (k, (icon, label, path)) in self.palette.entries.iter().enumerate() {
                        let sel = k == self.palette.selected;
                        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                        if sel {
                            ui.painter().rect_filled(rect, 8.0, theme::row_selected());
                            resp.scroll_to_me(None);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rect, 8.0, theme::row_hover());
                        }
                        let color = if sel { theme::gold_bright() } else { theme::text() };
                        icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), Vec2::splat(20.0)), *icon, if sel { theme::gold() } else { theme::muted() });
                        ui.painter().text(pos2(rect.left() + 44.0, rect.top() + 13.0), Align2::LEFT_CENTER, label, FontId::proportional(14.0), color);
                        ui.painter().text(pos2(rect.left() + 44.0, rect.bottom() - 10.0), Align2::LEFT_CENTER, path.display().to_string(), FontId::proportional(11.0), theme::muted());
                        if resp.clicked() {
                            go = Some(path.clone());
                        }
                    }
                    if self.palette.entries.is_empty() {
                        ui.label(RichText::new("Keine Treffer").color(theme::muted()));
                    }
                });
            });
        if let Some(p) = go {
            self.palette.open = false;
            self.navigate(ctx, Some(p));
        } else if close {
            self.palette.open = false;
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(Dialog::Rename { path, name, focus }) = &mut self.dialog else { return };
        let mut done = None;
        egui::Window::new("Umbenennen")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(egui::Frame::new().fill(theme::card()).stroke(Stroke::new(1.0, theme::gold_dim())).corner_radius(12).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                ui.label(RichText::new("Umbenennen").size(15.0).color(theme::gold()));
                ui.add_space(6.0);
                let r = ui.add(egui::TextEdit::singleline(name).desired_width(380.0).margin(Margin::symmetric(8, 6)));
                if std::mem::take(focus) {
                    r.request_focus();
                    let stem = Path::new(name.as_str()).file_stem().map_or(name.len(), |s| s.len());
                    if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), r.id) {
                        let range = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(name[..stem].chars().count()));
                        state.cursor.set_char_range(Some(range));
                        state.store(ui.ctx(), r.id);
                    }
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("Umbenennen").color(theme::gold())).clicked() || enter {
                        done = Some(true);
                    }
                    if ui.button("Abbrechen").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        done = Some(false);
                    }
                });
            });
        match done {
            Some(true) => {
                let (path, name) = (path.clone(), name.clone());
                self.dialog = None;
                match fsops::rename(&path, &name) {
                    Ok(new_path) => {
                        for h in &mut self.results {
                            if h.path == path {
                                h.path = new_path.clone();
                            }
                        }
                        let tab = self.tab();
                        tab.select_after_load = Some(new_path);
                        tab.reload(ctx);
                    }
                    Err(e) => self.notify(format!("Umbenennen fehlgeschlagen: {e}")),
                }
            }
            Some(false) => self.dialog = None,
            None => {}
        }
    }
}

fn item_menu(ui: &mut egui::Ui, path: &Path, is_dir: bool, targets: Vec<PathBuf>, from_search: bool, is_fav: bool) -> Option<Action> {
    let mut a = None;
    let p = || path.to_path_buf();
    let multi = targets.len() > 1;
    if !multi {
        if ui.button("Öffnen").clicked() {
            a = Some(Action::Open(p(), is_dir));
        }
        if is_dir && ui.button("In neuem Tab öffnen").clicked() {
            a = Some(Action::OpenInTab(p()));
        }
        if !is_dir && ui.button("Öffnen mit…").clicked() {
            a = Some(Action::OpenWith(p()));
        }
        if from_search && ui.button("Im Ordner zeigen").clicked() {
            a = Some(Action::Reveal(p()));
        }
        ui.separator();
    }
    let n = targets.len();
    let suffix = if multi { format!(" ({n})") } else { String::new() };
    if ui.button(format!("Kopieren{suffix}     Strg+C")).clicked() {
        a = Some(Action::Clip(targets.clone(), false));
    }
    if ui.button(format!("Ausschneiden{suffix}     Strg+X")).clicked() {
        a = Some(Action::Clip(targets.clone(), true));
    }
    if is_dir && !multi && ui.button("Hier einfügen").clicked() {
        a = Some(Action::Paste(p()));
    }
    if ui.button("Pfad kopieren").clicked() {
        a = Some(Action::CopyPath(targets.clone()));
    }
    let in_archive = crate::archive::split(path).is_some_and(|(_, inner)| !inner.is_empty());
    if path.parent().is_some() && !in_archive {
        ui.separator();
        if !multi && !is_dir && crate::archive::is_archive(path) {
            if ui.button("Hier entpacken").clicked() {
                a = Some(Action::Extract(p(), false));
            }
            if ui.button("In eigenen Ordner entpacken").clicked() {
                a = Some(Action::Extract(p(), true));
            }
        }
        if ui.button(format!("Als ZIP packen{suffix}")).clicked() {
            a = Some(Action::Zip(targets.clone()));
        }
        if multi && ui.button(format!("Massen-Umbenennen{suffix}     F2")).clicked() {
            a = Some(Action::BulkRename(targets.clone()));
        }
        if !multi && !is_dir && ui.button("Prüfsumme (SHA-256)").clicked() {
            a = Some(Action::Hash(p()));
        }
        if !multi && is_dir && ui.button("Duplikate suchen").clicked() {
            a = Some(Action::FindDupes(p()));
        }
    }
    if is_dir && !multi {
        let label = if is_fav { "Aus Favoriten entfernen" } else { "Zu Favoriten" };
        if ui.button(label).clicked() {
            a = Some(Action::Favorite(p()));
        }
    }
    if path.parent().is_some() {
        ui.separator();
        if !multi && ui.button("Umbenennen     F2").clicked() {
            a = Some(Action::Rename(p()));
        }
        if ui.button(RichText::new(format!("In den Papierkorb{suffix}     Entf")).color(theme::danger())).clicked() {
            a = Some(Action::Recycle(targets.clone()));
        }
    }
    ui.separator();
    if ui.button("Im Windows-Explorer zeigen").clicked() {
        a = Some(Action::SystemExplorer(p()));
    }
    if !multi && ui.button("Eigenschaften     Alt+Enter").clicked() {
        a = Some(Action::Properties(p()));
    }
    if a.is_some() {
        ui.close();
    }
    a
}

fn highlight(text: &str, terms: &[String], font: FontId) -> egui::text::LayoutJob {
    let lower = text.to_lowercase();
    let mut marks = vec![false; text.len()];
    if lower.len() == text.len() {
        for t in terms.iter().filter(|t| !t.is_empty()) {
            let mut from = 0;
            while let Some(pos) = lower[from..].find(t.as_str()) {
                let start = from + pos;
                for m in &mut marks[start..start + t.len()] {
                    *m = true;
                }
                from = start + t.len();
            }
        }
    }
    let mut job = egui::text::LayoutJob::default();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, _)) = chars.next() {
        let next = chars.peek().map_or(text.len(), |(j, _)| *j);
        let end_of_run = next == text.len() || marks[next] != marks[i];
        if end_of_run {
            let color = if marks[i] { theme::gold_bright() } else { theme::text() };
            job.append(&text[start..next], 0.0, egui::TextFormat::simple(font.clone(), color));
            start = next;
        }
    }
    job
}

fn crumb(ui: &mut egui::Ui, text: &str, last: bool) -> bool {
    let color = if last { theme::gold() } else { theme::text() };
    ui.add(egui::Button::new(RichText::new(text).color(color)).frame(false).min_size(vec2(0.0, 22.0)))
        .clicked()
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(12.0);
    ui.label(RichText::new(title).size(10.5).color(theme::gold_dim()).strong());
    ui.add_space(2.0);
}

fn side_item(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool) -> bool {
    side_item_resp(ui, icon, label, selected).clicked()
}

fn side_item_resp(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 7.0, theme::row_selected());
        ui.painter().rect_filled(Rect::from_min_size(pos2(rect.left(), rect.top() + 6.0), vec2(3.0, rect.height() - 12.0)), 2.0, theme::gold());
    } else if r.hovered() {
        ui.painter().rect_filled(rect, 7.0, theme::row_hover());
    }
    let color = if selected { theme::gold_bright() } else { theme::text() };
    icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 19.0, rect.center().y), Vec2::splat(17.0)), icon, if selected { theme::gold() } else { theme::muted() });
    ui.painter_at(rect).text(pos2(rect.left() + 36.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.5), color);
    r
}

fn git_style(mark: char) -> (&'static str, Color32) {
    match mark {
        'N' => ("neu", Color32::from_rgb(0x5c, 0xd6, 0x8a)),
        'D' => ("gelöscht", theme::danger()),
        '*' => ("●", theme::gold_dim().lerp_to_gamma(theme::gold(), 0.5)),
        _ => ("geändert", theme::gold()),
    }
}

fn paint_row_bg(ui: &egui::Ui, rect: Rect, selected: bool, focused: bool, hovered: bool, row: usize) {
    let fill = if selected {
        theme::row_selected()
    } else if hovered {
        theme::row_hover()
    } else if row % 2 == 1 {
        theme::panel().lerp_to_gamma(theme::card(), 0.6)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 6.0, fill);
    if focused {
        ui.painter().rect_filled(Rect::from_min_size(pos2(rect.left(), rect.top() + 4.0), vec2(3.0, rect.height() - 8.0)), 2.0, theme::gold());
    }
}

fn draw_icon(painter: &egui::Painter, tex: Option<&TextureHandle>, left_center: egui::Pos2, size: f32, is_dir: bool) {
    let rect = Rect::from_min_size(pos2(left_center.x, left_center.y - size / 2.0), Vec2::splat(size));
    match tex {
        Some(t) => {
            painter.image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None if is_dir => icons::folder_solid(painter, rect),
        None => icons::paint(painter, rect, Icon::File, theme::gold_dim()),
    }
}

fn draw_fitted(ui: &egui::Ui, tex: Option<&TextureHandle>, area: Rect, is_dir: bool) {
    match tex {
        Some(t) => {
            let s = t.resolution_vec2();
            let scale = (area.width() / s.x).min(area.height() / s.y).min(4.0);
            let rect = Rect::from_center_size(area.center(), s * scale);
            ui.painter().image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            let r = Rect::from_center_size(area.center(), Vec2::splat(area.width().min(area.height()) * 0.5));
            if is_dir {
                icons::folder_solid(ui.painter(), r);
            } else {
                icons::paint(ui.painter(), r, Icon::File, theme::gold_dim());
            }
        }
    }
}

fn info_row(ui: &mut egui::Ui, key: &str, value: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("{key}:")).color(theme::muted()));
        ui.label(RichText::new(value).color(theme::text()));
    });
}

fn centered_note(ui: &mut egui::Ui, text: &str, spinner: bool) {
    ui.add_space(60.0);
    ui.vertical_centered(|ui| {
        if spinner {
            ui.spinner();
        }
        ui.label(RichText::new(text).size(15.0).color(theme::muted()));
    });
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", thousands(n), if n == 1 { one } else { many })
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}
