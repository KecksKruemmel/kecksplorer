use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Key, Margin, RichText, Sense, Stroke, vec2};

use crate::app::{App, Dialog};
use crate::bulk;
use crate::fsops::{self, format_size};
use crate::icons::{self, Icon};
use crate::theme;
use crate::treemap;

const MAP_COLORS: [Color32; 6] = [
    Color32::from_rgb(0x6b, 0x55, 0x19),
    Color32::from_rgb(0x55, 0x43, 0x14),
    Color32::from_rgb(0x7a, 0x60, 0x20),
    Color32::from_rgb(0x4a, 0x3b, 0x12),
    Color32::from_rgb(0x63, 0x4e, 0x1b),
    Color32::from_rgb(0x40, 0x33, 0x10),
];

fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0, theme::GOLD_DIM))
        .corner_radius(14)
        .inner_margin(Margin::same(18))
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(text).size(11.0).strong().color(theme::GOLD_DIM));
    ui.add_space(2.0);
}

fn note(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).wrap());
}

fn primary(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    let fill = if enabled { theme::GOLD } else { theme::GOLD_DIM };
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).strong().color(theme::BG)).fill(fill).stroke(Stroke::NONE).corner_radius(8).min_size(vec2(120.0, 32.0)),
    )
    .clicked()
}

fn secondary(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add(egui::Button::new(RichText::new(label).color(theme::TEXT)).fill(theme::PANEL).stroke(Stroke::new(1.0, theme::LINE)).corner_radius(8).min_size(vec2(100.0, 32.0)))
        .clicked()
}

fn install_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Programs").join("Kecksplorer"))
}

impl App {
    pub fn tool_windows(&mut self, ctx: &egui::Context) {
        self.settings_window(ctx);
        self.bulk_dialog(ctx);
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        let mut rebuild = false;
        let mut open_data = false;
        egui::Window::new("settings")
            .title_bar(false)
            .resizable(false)
            .fixed_size(vec2(480.0, 0.0))
            .anchor(Align2::RIGHT_TOP, [-16.0, 46.0])
            .order(egui::Order::Foreground)
            .frame(card())
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    icons::paint(ui.painter(), egui::Rect::from_min_size(ui.cursor().min, vec2(22.0, 22.0)), Icon::Settings, theme::GOLD);
                    ui.add_space(30.0);
                    ui.label(RichText::new("Einstellungen").size(18.0).strong().color(theme::GOLD));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons::small(ui, Icon::Close, theme::MUTED, "Schließen (Esc)") {
                            close = true;
                        }
                    });
                });

                heading(ui, "WINDOWS-EXPLORER ERSETZEN");
                let mut on = self.explorer_on;
                if theme::toggle(ui, &mut on, "Ordner immer mit Kecksplorer öffnen") {
                    if on {
                        if let Ok(exe) = std::env::current_exe() {
                            crate::explorer::enable(&exe);
                        }
                    } else {
                        crate::explorer::disable();
                    }
                    self.explorer_on = crate::explorer::is_enabled();
                    self.notify(if self.explorer_on { "Kecksplorer öffnet jetzt deine Ordner" } else { "Windows-Explorer ist wieder Standard" });
                }
                note(ui, "Doppelklick auf Ordner, Win+E und „Ordner öffnen“ aus anderen Programmen landen hier. Ausschalten stellt den Windows-Explorer sofort wieder her. Systemordner wie Papierkorb und Systemsteuerung bleiben beim Explorer.", theme::MUTED);
                let portable = std::env::current_exe().ok().zip(install_dir()).is_some_and(|(exe, dir)| !exe.starts_with(dir));
                if self.explorer_on && portable {
                    ui.add_space(4.0);
                    note(ui, "Du nutzt gerade die portable Datei. Wenn du sie verschiebst oder löschst, öffnen Ordner nicht mehr. Mit dem Installer bist du auf der sicheren Seite.", theme::DANGER);
                }

                heading(ui, "ANSICHT");
                let mut hidden = self.settings.show_hidden;
                if theme::toggle(ui, &mut hidden, "Versteckte Dateien anzeigen  (Strg+H)") {
                    self.settings.show_hidden = hidden;
                    self.settings.save();
                    self.tab().resort(hidden);
                }
                let mut preview = self.settings.preview;
                if theme::toggle(ui, &mut preview, "Vorschau-Leiste  (Alt+P)") {
                    self.settings.preview = preview;
                    self.settings.save();
                }

                heading(ui, "SUCHINDEX");
                let (count, building) = {
                    let st = self.index.lock().unwrap_or_else(|e| e.into_inner());
                    (st.index.as_ref().map_or(0, |i| i.entries.len()), st.building)
                };
                ui.horizontal(|ui| {
                    let text = if building { "Wird gerade aufgebaut…".to_string() } else { format!("{} Einträge", crate::app::thousands(count)) };
                    ui.label(RichText::new(text).color(theme::TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !building && secondary(ui, "Neu aufbauen") {
                            rebuild = true;
                        }
                    });
                });
                note(ui, "Wird alle 6 Stunden beim Start erneuert, mit niedriger Priorität.", theme::MUTED);

                heading(ui, "ÜBER");
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(28.0, 28.0)));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("Kecksplorer {}", env!("CARGO_PKG_VERSION"))).strong().color(theme::TEXT));
                        ui.label(RichText::new("Keine Telemetrie, kein Konto.").size(12.0).color(theme::MUTED));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if secondary(ui, "Datenordner") {
                            open_data = true;
                        }
                    });
                });
            });
        if rebuild {
            self.start_index(ctx, true);
        }
        if open_data {
            close = true;
            self.navigate(ctx, Some(fsops::data_dir()));
        }
        if close {
            self.settings_open = false;
        }
    }

    fn bulk_dialog(&mut self, ctx: &egui::Context) {
        let Some(Dialog::Bulk { files, rule }) = &mut self.dialog else { return };
        let planned = bulk::plan(files, rule);
        let changes = planned.iter().filter(|p| p.from.file_name().is_some_and(|n| n.to_string_lossy() != p.to)).count();
        let problems = planned.iter().filter(|p| p.problem.is_some()).count();
        let mut done = None;
        egui::Window::new("bulk")
            .title_bar(false)
            .resizable(false)
            .fixed_size(vec2(680.0, 0.0))
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .frame(card())
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    icons::paint(ui.painter(), egui::Rect::from_min_size(ui.cursor().min, vec2(22.0, 22.0)), Icon::Rename, theme::GOLD);
                    ui.add_space(30.0);
                    ui.label(RichText::new(format!("{} Dateien umbenennen", files.len())).size(18.0).strong().color(theme::GOLD));
                });
                ui.add_space(10.0);
                egui::Grid::new("bulk_fields").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label(RichText::new("Suchen").color(theme::MUTED));
                    ui.add(egui::TextEdit::singleline(&mut rule.find).desired_width(520.0).margin(Margin::symmetric(8, 5)).hint_text("Text im Namen, z. B. IMG_"));
                    ui.end_row();
                    ui.label(RichText::new("Ersetzen").color(theme::MUTED));
                    ui.add(egui::TextEdit::singleline(&mut rule.replace).desired_width(520.0).margin(Margin::symmetric(8, 5)).hint_text("leer lassen zum Entfernen"));
                    ui.end_row();
                    ui.label(RichText::new("Muster").color(theme::MUTED));
                    ui.add(egui::TextEdit::singleline(&mut rule.pattern).desired_width(520.0).margin(Margin::symmetric(8, 5)).font(FontId::monospace(14.0)));
                    ui.end_row();
                    ui.label("");
                    ui.horizontal(|ui| {
                        for (label, add, front) in [("+ Nummer", " {n}", false), ("+ Datum", "{date} ", true), ("Zurücksetzen", "", false)] {
                            if ui.add(egui::Button::new(RichText::new(label).size(12.0).color(theme::GOLD)).fill(theme::PANEL).stroke(Stroke::new(1.0, theme::LINE)).corner_radius(12)).clicked() {
                                if add.is_empty() {
                                    *rule = bulk::Rule::default();
                                } else if front {
                                    rule.pattern.insert_str(0, add);
                                } else {
                                    rule.pattern.push_str(add);
                                }
                            }
                        }
                        ui.add_space(8.0);
                        ui.label(RichText::new("Start").color(theme::MUTED));
                        ui.add(egui::DragValue::new(&mut rule.start).range(0..=99_999));
                    });
                    ui.end_row();
                });
                ui.add_space(4.0);
                note(ui, "{name} = bisheriger Name   {n} = laufende Nummer   {date} = Änderungsdatum. Die Endung bleibt.", theme::MUTED);
                ui.add_space(10.0);
                egui::Frame::new().fill(theme::BG).corner_radius(10).inner_margin(Margin::same(10)).show(ui, |ui| {
                    let rows = (planned.len() as f32 * 26.0).min(300.0);
                    egui::ScrollArea::vertical().min_scrolled_height(rows).max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                        for p in &planned {
                            let old = p.from.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                            let changed = old != p.to;
                            ui.horizontal(|ui| {
                                ui.set_min_height(22.0);
                                ui.allocate_ui_with_layout(vec2(280.0, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.set_width(280.0);
                                    ui.add(egui::Label::new(RichText::new(&old).color(theme::MUTED)).truncate());
                                });
                                ui.label(RichText::new("→").color(if changed { theme::GOLD } else { theme::LINE }));
                                let color = if p.problem.is_some() { theme::DANGER } else if changed { theme::GOLD_BRIGHT } else { theme::MUTED };
                                let text = match p.problem {
                                    Some(why) => format!("{}  ({why})", p.to),
                                    None => p.to.clone(),
                                };
                                ui.add(egui::Label::new(RichText::new(text).color(color)).truncate());
                            });
                        }
                    });
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let label = if problems > 0 { format!("{problems} Probleme") } else { format!("{changes} umbenennen") };
                    if primary(ui, &label, problems == 0 && changes > 0) {
                        done = Some(true);
                    }
                    if secondary(ui, "Abbrechen") || ui.input(|i| i.key_pressed(Key::Escape)) {
                        done = Some(false);
                    }
                });
            });
        match done {
            Some(true) => {
                let result = bulk::apply(&planned);
                self.dialog = None;
                match result {
                    Ok(n) => self.notify(format!("{n} Dateien umbenannt")),
                    Err(e) => self.notify(format!("Umbenennen fehlgeschlagen: {e}")),
                }
                self.tab().reload(ctx);
            }
            Some(false) => self.dialog = None,
            None => {}
        }
    }

    pub fn map_view(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.ensure_map(&ctx);
        let Some(m) = &self.map else { return };
        let Some(blocks) = &m.blocks else {
            let done = m.done.load(Ordering::Relaxed);
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() / 2.0 - 40.0);
                    ui.add(egui::Spinner::new().size(28.0).color(theme::GOLD));
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("Ordnergrößen werden berechnet…  {}", format_size(done))).color(theme::MUTED));
                });
            });
            ctx.request_repaint_after(Duration::from_millis(120));
            return;
        };
        let total: u64 = blocks.iter().map(|b| b.size).sum();
        ui.horizontal(|ui| {
            icons::paint(ui.painter(), egui::Rect::from_min_size(ui.cursor().min + vec2(0.0, 2.0), vec2(18.0, 18.0)), Icon::Map, theme::GOLD);
            ui.add_space(24.0);
            ui.label(RichText::new("Speicher-Karte").strong().color(theme::GOLD));
            ui.label(RichText::new(format!("{}  in {} Einträgen   ·   Klick auf einen Ordner geht hinein", format_size(total), blocks.len())).color(theme::MUTED));
        });
        ui.add_space(6.0);
        let area = ui.available_rect_before_wrap();
        ui.allocate_rect(area, Sense::hover());
        let shown: Vec<&treemap::Block> = blocks.iter().filter(|b| b.size > 0).take(250).collect();
        if shown.is_empty() {
            ui.painter().text(area.center(), Align2::CENTER_CENTER, "Hier liegt nichts, das Platz braucht", FontId::proportional(14.0), theme::MUTED);
            return;
        }
        let sizes: Vec<u64> = shown.iter().map(|b| b.size).collect();
        let rects = treemap::squarify(&sizes, area);
        let mut go = None;
        let mut open = None;
        for (k, (b, r)) in shown.iter().zip(rects).enumerate() {
            let r = r.shrink(2.0);
            if r.width() < 2.0 || r.height() < 2.0 {
                continue;
            }
            let resp = ui.interact(r, ui.scope_id().with(("map", k)), Sense::click());
            let base = if b.is_dir { MAP_COLORS[k % MAP_COLORS.len()] } else { Color32::from_rgb(0x2a, 0x26, 0x20) };
            let hover = resp.hovered();
            ui.painter().rect(r, 8.0, if hover { base.lerp_to_gamma(theme::GOLD, 0.2) } else { base }, Stroke::new(1.0, if hover { theme::GOLD } else { theme::BG }), egui::StrokeKind::Inside);
            let share = b.size as f64 / total.max(1) as f64 * 100.0;
            if r.width() > 70.0 && r.height() > 36.0 {
                let p = ui.painter().with_clip_rect(r.shrink(6.0));
                let icon = if b.is_dir { Icon::Folder } else if crate::archive::is_archive(&b.path) { Icon::Archive } else { Icon::File };
                icons::paint(&p, egui::Rect::from_min_size(r.min + vec2(9.0, 9.0), vec2(16.0, 16.0)), icon, theme::GOLD_BRIGHT);
                p.text(r.min + vec2(31.0, 17.0), Align2::LEFT_CENTER, &b.name, FontId::proportional(14.0), theme::TEXT);
                p.text(r.min + vec2(10.0, 36.0), Align2::LEFT_CENTER, format!("{}  ·  {share:.1} %", format_size(b.size)), FontId::proportional(11.5), theme::TEXT.gamma_multiply(0.7));
            }
            let inner = egui::Rect::from_min_max(r.min + vec2(6.0, 50.0), r.max - vec2(6.0, 6.0));
            let mut on_child = false;
            let kids: Vec<&treemap::Block> = b.children.iter().filter(|c| c.size > 0).take(60).collect();
            if !kids.is_empty() && inner.width() > 60.0 && inner.height() > 40.0 {
                let ks: Vec<u64> = kids.iter().map(|c| c.size).collect();
                for (j, (c, cr)) in kids.iter().zip(treemap::squarify(&ks, inner)).enumerate() {
                    let cr = cr.shrink(1.5);
                    if cr.width() < 2.0 || cr.height() < 2.0 {
                        continue;
                    }
                    let cresp = ui.interact(cr, ui.scope_id().with(("map", k, j)), Sense::click());
                    let shade = if j % 2 == 0 { 0.32 } else { 0.22 };
                    let fill = if cresp.hovered() { base.lerp_to_gamma(theme::GOLD, 0.45) } else { base.lerp_to_gamma(theme::BG, shade) };
                    ui.painter().rect(cr, 5.0, fill, Stroke::new(1.0, if cresp.hovered() { theme::GOLD_BRIGHT } else { Color32::TRANSPARENT }), egui::StrokeKind::Inside);
                    if cr.width() > 60.0 && cr.height() > 30.0 {
                        let p = ui.painter().with_clip_rect(cr.shrink(4.0));
                        p.text(cr.min + vec2(7.0, 11.0), Align2::LEFT_CENTER, &c.name, FontId::proportional(12.0), theme::TEXT);
                        p.text(cr.min + vec2(7.0, 25.0), Align2::LEFT_CENTER, format_size(c.size), FontId::proportional(10.5), theme::TEXT.gamma_multiply(0.6));
                    }
                    let cresp = cresp.on_hover_text(format!("{}\n{}", c.name, format_size(c.size)));
                    on_child |= cresp.hovered();
                    if cresp.clicked() {
                        go = Some(if c.is_dir { c.path.clone() } else { b.path.clone() });
                    }
                    if cresp.double_clicked() && !c.is_dir {
                        open = Some(c.path.clone());
                    }
                }
            }
            if on_child {
                continue;
            }
            let resp = resp.on_hover_text(format!("{}\n{}  ·  {share:.1} %", b.name, format_size(b.size)));
            if resp.clicked() && b.is_dir {
                go = Some(b.path.clone());
            }
            if resp.double_clicked() && !b.is_dir {
                open = Some(b.path.clone());
            }
        }
        if let Some(p) = go {
            self.navigate(&ctx, Some(p));
        }
        if let Some(p) = open {
            fsops::open(&p);
        }
    }
}
