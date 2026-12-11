#![windows_subsystem = "windows"]

#[allow(dead_code)]
#[path = "../../src/theme.rs"]
#[allow(dead_code)]
mod theme;

#[allow(dead_code)]
#[path = "../../src/explorer.rs"]
#[allow(dead_code)]
mod explorer;

mod install;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{self, Margin, RichText, Sense, Stroke, pos2, vec2};

use install::Options;

static PAYLOAD: &[u8] = include_bytes!(env!("KECKSPLORER_EXE"));

enum Stage {
    Ask,
    Working,
    Done(Result<(), String>),
}

struct Setup {
    uninstall: bool,
    stage: Stage,
    opts: Options,
    remove_data: bool,
    update: bool,
    shot: Option<(std::path::PathBuf, u32, Arc<AtomicBool>)>,
    logo: egui::TextureHandle,
}

fn main() -> eframe::Result {
    let uninstall = std::env::args().any(|a| a == "--uninstall");
    if std::env::args().any(|a| a == "--silent") {
        let result = if uninstall {
            install::uninstall(std::env::args().any(|a| a == "--remove-data"))
        } else {
            let opts = Options { start_menu: true, desktop: false, context_menu: true, launch: false };
            install::install(PAYLOAD, &opts).map(|_| ())
        };
        std::process::exit(if result.is_ok() { 0 } else { 1 });
    }
    let shot = std::env::var("KECKSPLORER_SHOT").ok().map(|p| (std::path::PathBuf::from(p), 0, Arc::new(AtomicBool::new(false))));
    let title = if uninstall { "Kecksplorer entfernen" } else { "Kecksplorer Setup" };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(title)
        .with_icon(theme::icon())
        .with_inner_size([560.0, 430.0])
        .with_resizable(false)
        .with_maximize_button(false);
    if shot.is_some() {
        viewport = viewport.with_position([-20000.0, -20000.0]).with_active(false).with_taskbar(false);
    }
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        title,
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(Setup {
                uninstall,
                stage: Stage::Ask,
                opts: Options {
                    start_menu: true,
                    desktop: false,
                    context_menu: true,
                    launch: true,
                },
                remove_data: false,
                update: install::is_installed(),
                shot,
                logo: cc.egui_ctx.load_texture("logo", theme::icon_image(), egui::TextureOptions::LINEAR),
            }))
        }),
    )
}

impl eframe::App for Setup {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if matches!(self.stage, Stage::Working) {
            let result = if self.uninstall {
                install::uninstall(self.remove_data)
            } else {
                install::install(PAYLOAD, &self.opts).map(|_| ())
            };
            self.stage = Stage::Done(result);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::bg()).inner_margin(Margin::same(28)))
            .show(ui, |ui| {
                self.header(ui);
                ui.add_space(18.0);
                match &self.stage {
                    Stage::Ask if self.uninstall => self.ask_uninstall(ui),
                    Stage::Ask => self.ask_install(ui),
                    Stage::Working => {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| {
                            ui.spinner();
                            ui.label(RichText::new("Einen Moment…").color(theme::muted()));
                        });
                    }
                    Stage::Done(result) => {
                        let result = result.clone();
                        self.done(ui, &result);
                    }
                }
            });

        if let Some((out, frame, taken)) = &mut self.shot {
            *frame += 1;
            if taken.load(Ordering::Relaxed) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if *frame == 20 {
                let (out, taken, ctx2) = (out.clone(), taken.clone(), ctx.clone());
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                    let _ = write_bmp(&out, &img);
                    taken.store(true, Ordering::Relaxed);
                    ctx2.request_repaint();
                })));
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
    }
}

impl Setup {
    fn header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(54.0, 54.0)));
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("Kecksplorer").size(26.0).strong().color(theme::gold()));
                ui.label(RichText::new(format!("Version {}", install::VERSION)).color(theme::muted()));
            });
        });
    }

    fn ask_install(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let intro = if self.update {
            "Kecksplorer ist schon installiert. Setup aktualisiert auf diese Version, deine Favoriten und der Index bleiben."
        } else {
            "Schneller Datei-Explorer mit Sofort-Suche. Wird nur für dich installiert, ohne Adminrechte."
        };
        ui.label(RichText::new(intro).size(14.0).color(theme::text()));
        ui.add_space(12.0);
        egui::Frame::new()
            .fill(theme::card())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(10)
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Zielordner").small().color(theme::muted()));
                ui.label(RichText::new("%LOCALAPPDATA%\\Programs\\Kecksplorer").monospace().color(theme::text()));
            });
        ui.add_space(12.0);
        theme::toggle(ui, &mut self.opts.start_menu, "Eintrag im Startmenü");
        theme::toggle(ui, &mut self.opts.desktop, "Verknüpfung auf dem Desktop");
        theme::toggle(ui, &mut self.opts.context_menu, "„Mit Kecksplorer öffnen“ im Rechtsklick auf Ordner");
        theme::toggle(ui, &mut self.opts.launch, "Nach der Installation starten");

        ui.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if self.update { "Aktualisieren" } else { "Installieren" };
                    if primary(ui, label) {
                        self.stage = Stage::Working;
                        ctx.request_repaint();
                    }
                    if secondary(ui, "Abbrechen") {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
    }

    fn ask_uninstall(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.label(RichText::new("Kecksplorer wird von diesem PC entfernt: Programm, Verknüpfungen und Kontextmenü.").size(14.0).color(theme::text()));
        ui.add_space(14.0);
        theme::toggle(ui, &mut self.remove_data, "Auch Favoriten, Einstellungen und Suchindex löschen");
        ui.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary(ui, "Entfernen") {
                        self.stage = Stage::Working;
                        ctx.request_repaint();
                    }
                    if secondary(ui, "Abbrechen") {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
    }

    fn done(&mut self, ui: &mut egui::Ui, result: &Result<(), String>) {
        let ctx = ui.ctx().clone();
        ui.add_space(10.0);
        match result {
            Ok(()) => {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 16.0, theme::gold());
                    let p = |x: f32, y: f32| pos2(r.left() + x * r.width(), r.top() + y * r.height());
                    ui.painter().line(vec![p(0.3, 0.52), p(0.45, 0.66), p(0.72, 0.36)], Stroke::new(3.0, theme::bg()));
                    let text = if self.uninstall { "Kecksplorer wurde entfernt." } else { "Fertig! Kecksplorer ist installiert." };
                    ui.label(RichText::new(text).size(17.0).color(theme::text()));
                });
                if !self.uninstall {
                    ui.add_space(14.0);
                    for (k, t) in [("Strg+F", "überall suchen"), ("Strg+P", "zu jedem Ordner springen"), ("Strg+2", "Kacheln mit Vorschaubildern")] {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(k).monospace().color(theme::gold_bright()));
                            ui.label(RichText::new(t).color(theme::muted()));
                        });
                    }
                }
            }
            Err(e) => {
                ui.label(RichText::new("Das hat nicht geklappt").size(17.0).color(theme::danger()));
                ui.add_space(6.0);
                ui.label(RichText::new(e).color(theme::text()));
            }
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary(ui, "Schließen") {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if result.is_err() && secondary(ui, "Nochmal") {
                        self.stage = Stage::Ask;
                    }
                });
            });
        });
    }
}

fn primary(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).strong().size(14.0).color(theme::bg()))
            .fill(theme::gold())
            .stroke(Stroke::NONE)
            .corner_radius(9)
            .min_size(vec2(140.0, 38.0)),
    )
    .clicked()
}

fn secondary(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).size(14.0).color(theme::text()))
            .fill(theme::card())
            .stroke(Stroke::new(1.0, theme::line()))
            .corner_radius(9)
            .min_size(vec2(110.0, 38.0)),
    )
    .clicked()
}

fn write_bmp(path: &std::path::Path, img: &egui::ColorImage) -> std::io::Result<()> {
    let (w, h) = (img.resolution()[0] as u32, img.resolution()[1] as u32);
    let size: u32 = 54 + w * h * 4;
    let mut out = Vec::with_capacity(size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for p in img.pixels() {
        out.extend_from_slice(&[p.b(), p.g(), p.r(), 255]);
    }
    std::fs::write(path, out)
}
