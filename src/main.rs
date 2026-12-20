#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod platform;
mod input;

use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Vec2, ViewportBuilder, ViewportId};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::mpsc::{self, Receiver}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum CrosshairMode {
    WindowCenter,
    FollowMouse,
}

impl CrosshairMode {
    fn label(self) -> &'static str {
        match self {
            Self::WindowCenter => "Window Center",
            Self::FollowMouse => "Follow Mouse",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CrosshairSettings {
    color: [u8; 4],
    thickness: f32,
    length: f32,
    gap: f32,
    dot: bool,
    outline: bool,
    opacity: f32,
}

impl Default for CrosshairSettings {
    fn default() -> Self {
        Self { color: [70, 220, 255, 255], thickness: 3.0, length: 20.0, gap: 7.0, dot: true, outline: true, opacity: 1.0 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AppConfig {
    enabled: bool,
    #[serde(default)]
    overlay_enabled: bool,
    mode: CrosshairMode,
    crosshair: CrosshairSettings,
    cursor_path: Option<String>,
    cursor_scale: f32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self { enabled: true, overlay_enabled: false, mode: CrosshairMode::WindowCenter, crosshair: CrosshairSettings::default(), cursor_path: None, cursor_scale: 1.0 }
    }
}

struct StudioApp {
    config: AppConfig,
    saved_presets: Vec<String>,
    selected_preset: usize,
    preview_cursor: Pos2,
    message: String,
    platform: platform::PlatformInfo,
    m5_events: Receiver<()>,
}

impl StudioApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let platform = platform::PlatformInfo::detect();
        let (m5_tx, m5_events) = mpsc::channel();
        input::start_m5_listener(platform.session == "x11", m5_tx);
        let mut app = Self { config: load_config(), saved_presets: vec!["Default".into()], selected_preset: 0, preview_cursor: Pos2::ZERO, message: "Pronto".into(), platform, m5_events };
        app.preview_cursor = Pos2::new(310.0, 180.0);
        app
    }

    fn save(&mut self) {
        match config_path() {
            Some(path) => match fs::create_dir_all(path.parent().unwrap()).and_then(|_| fs::write(path, serde_json::to_vec_pretty(&self.config).unwrap())) {
                Ok(_) => self.message = "Configuração salva".into(),
                Err(err) => self.message = format!("Falha ao salvar: {err}"),
            },
            None => self.message = "Não foi possível localizar a pasta de configuração".into(),
        }
    }

    fn import_cursor(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("Imagens", &["png", "svg", "webp", "jpg", "jpeg"]).pick_file() {
            self.config.cursor_path = Some(path.display().to_string());
            self.message = format!("Ponteiro importado: {}", path.file_name().unwrap_or_default().to_string_lossy());
            self.save();
        }
    }

    fn draw_crosshair(&self, painter: &egui::Painter, center: Pos2) {
        if !self.config.enabled { return; }
        let c = self.config.crosshair.color;
        let color = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (c[3] as f32 * self.config.crosshair.opacity) as u8);
        let s = &self.config.crosshair;
        let gap = s.gap;
        let len = s.length;
        let stroke = Stroke::new(s.thickness, color);
        let outline = Stroke::new(s.thickness + 3.0, Color32::from_black_alpha(150));
        let lines = [
            (Pos2::new(center.x - gap - len, center.y), Pos2::new(center.x - gap, center.y)),
            (Pos2::new(center.x + gap, center.y), Pos2::new(center.x + gap + len, center.y)),
            (Pos2::new(center.x, center.y - gap - len), Pos2::new(center.x, center.y - gap)),
            (Pos2::new(center.x, center.y + gap), Pos2::new(center.x, center.y + gap + len)),
        ];
        for (a, b) in lines {
            if s.outline { painter.line_segment([a, b], outline); }
            painter.line_segment([a, b], stroke);
        }
        if s.dot {
            if s.outline { painter.circle_filled(center, s.thickness + 2.0, Color32::from_black_alpha(150)); }
            painter.circle_filled(center, s.thickness, color);
        }
    }

    fn preview(&mut self, ui: &mut egui::Ui) {
        let available = ui.available_size_before_wrap();
        let (rect, response) = ui.allocate_exact_size(Vec2::new(available.x.max(420.0), available.y.max(300.0)), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 14.0, Color32::from_rgb(12, 18, 28));
        painter.rect_stroke(rect, 14.0, Stroke::new(1.0_f32, Color32::from_rgb(42, 58, 78)));
        if self.config.mode == CrosshairMode::FollowMouse {
            if let Some(pos) = response.hover_pos() { self.preview_cursor = pos; }
        } else { self.preview_cursor = rect.center(); }
        painter.text(rect.left_top() + Vec2::new(18.0, 15.0), egui::Align2::LEFT_TOP, "LIVE PREVIEW", egui::FontId::proportional(12.0), Color32::from_rgb(112, 145, 178));
        painter.text(rect.right_top() + Vec2::new(-18.0, 15.0), egui::Align2::RIGHT_TOP, self.config.mode.label(), egui::FontId::proportional(12.0), Color32::from_rgb(112, 145, 178));
        self.draw_crosshair(&painter, self.preview_cursor);
        if let Some(path) = &self.config.cursor_path {
            let label = PathBuf::from(path).file_name().unwrap_or_default().to_string_lossy().into_owned();
            painter.text(self.preview_cursor + Vec2::new(20.0, 18.0), egui::Align2::LEFT_TOP, format!("Cursor: {label}"), egui::FontId::proportional(11.0), Color32::from_gray(180));
        }
    }

    fn overlay(&self, ctx: &egui::Context) {
        if !self.config.overlay_enabled || !self.platform.overlay_possible { return; }
        let viewport = ViewportBuilder::default()
            .with_title("Crosshair Overlay")
            .with_fullscreen(true)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_mouse_passthrough(true);
        let settings = self.config.crosshair.clone();
        let enabled = self.config.enabled;
        ctx.show_viewport_deferred(ViewportId::from_hash_of("crosshair-overlay"), viewport, move |ctx, _class| {
            egui::CentralPanel::default().frame(egui::Frame::default()).show(ctx, |ui| {
                if !enabled { return; }
                let center = ui.max_rect().center();
                let color = Color32::from_rgba_unmultiplied(settings.color[0], settings.color[1], settings.color[2], (settings.color[3] as f32 * settings.opacity) as u8);
                let stroke = Stroke::new(settings.thickness, color);
                let outline = Stroke::new(settings.thickness + 3.0, Color32::from_black_alpha(150));
                let gap = settings.gap;
                let len = settings.length;
                let lines = [
                    (Pos2::new(center.x - gap - len, center.y), Pos2::new(center.x - gap, center.y)),
                    (Pos2::new(center.x + gap, center.y), Pos2::new(center.x + gap + len, center.y)),
                    (Pos2::new(center.x, center.y - gap - len), Pos2::new(center.x, center.y - gap)),
                    (Pos2::new(center.x, center.y + gap), Pos2::new(center.x, center.y + gap + len)),
                ];
                for (a, b) in lines {
                    if settings.outline { ui.painter().line_segment([a, b], outline); }
                    ui.painter().line_segment([a, b], stroke);
                }
                if settings.dot {
                    if settings.outline { ui.painter().circle_filled(center, settings.thickness + 2.0, Color32::from_black_alpha(150)); }
                    ui.painter().circle_filled(center, settings.thickness, color);
                }
            });
            ctx.request_repaint();
        });
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();
        while self.m5_events.try_recv().is_ok() {
            self.config.overlay_enabled = !self.config.overlay_enabled;
            self.message = if self.config.overlay_enabled { "M5: overlay ativado".into() } else { "M5: overlay desativado".into() };
        }
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Linux Crosshair & Cursor Studio");
                ui.separator();
                ui.label(egui::RichText::new("MVP • Arch Linux / KDE").small().color(Color32::from_rgb(120, 160, 190)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(if self.config.overlay_enabled { "■ Overlay ativo" } else { "□ Overlay Roblox" }).clicked() {
                        self.config.overlay_enabled = !self.config.overlay_enabled;
                        self.message = if self.config.overlay_enabled { "Overlay transparente ativado".into() } else { "Overlay desativado".into() };
                    }
                    if ui.button(if self.config.enabled { "● Mira ativa" } else { "○ Mira desligada" }).clicked() { self.config.enabled = !self.config.enabled; }
                    if ui.button("Salvar").clicked() { self.save(); }
                });
            });
        });
        egui::SidePanel::left("sidebar").min_width(230.0).show(ctx, |ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("CONTROLE RÁPIDO").small().strong().color(Color32::from_rgb(110, 145, 180)));
            ui.add_space(5.0);
            ui.horizontal(|ui| { ui.label("Estado"); ui.checkbox(&mut self.config.enabled, "Ativa"); });
            ui.label("Modo da mira");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.config.mode, CrosshairMode::WindowCenter, "Centro");
                ui.selectable_value(&mut self.config.mode, CrosshairMode::FollowMouse, "Mouse");
            });
            ui.separator();
            ui.label(egui::RichText::new("EDITOR DE MIRA").small().strong().color(Color32::from_rgb(110, 145, 180)));
            let s = &mut self.config.crosshair;
            let mut color = Color32::from_rgba_unmultiplied(s.color[0], s.color[1], s.color[2], s.color[3]);
            if ui.color_edit_button_srgba(&mut color).changed() { s.color = color.to_array(); }
            ui.add(egui::Slider::new(&mut s.thickness, 1.0..=10.0).text("Espessura"));
            ui.add(egui::Slider::new(&mut s.length, 4.0..=60.0).text("Comprimento"));
            ui.add(egui::Slider::new(&mut s.gap, 0.0..=30.0).text("Espaço central"));
            ui.add(egui::Slider::new(&mut s.opacity, 0.1..=1.0).text("Transparência"));
            ui.checkbox(&mut s.dot, "Ponto central");
            ui.checkbox(&mut s.outline, "Contorno");
            ui.separator();
            ui.label(egui::RichText::new("CURSOR STUDIO").small().strong().color(Color32::from_rgb(110, 145, 180)));
            if ui.button("Importar imagem…").clicked() { self.import_cursor(); }
            ui.add(egui::Slider::new(&mut self.config.cursor_scale, 0.25..=3.0).text("Escala"));
            if let Some(path) = &self.config.cursor_path { ui.label(egui::RichText::new(PathBuf::from(path).file_name().unwrap_or_default().to_string_lossy()).small()); }
            ui.separator();
            ui.label(egui::RichText::new("PRESETS").small().strong().color(Color32::from_rgb(110, 145, 180)));
            egui::ComboBox::from_id_salt("preset").selected_text(&self.saved_presets[self.selected_preset]).show_ui(ui, |ui| { for (i, name) in self.saved_presets.iter().enumerate() { ui.selectable_value(&mut self.selected_preset, i, name); } });
            if ui.button("Salvar como preset").clicked() { let name = format!("Preset {}", self.saved_presets.len()); self.saved_presets.push(name); self.selected_preset = self.saved_presets.len() - 1; self.message = "Preset criado nesta sessão".into(); }
            ui.add_space(10.0);
            ui.label(egui::RichText::new("AMBIENTE").small().strong().color(Color32::from_rgb(110, 145, 180)));
            ui.label(format!("{} • {}", self.platform.desktop, self.platform.session));
            ui.label(egui::RichText::new(&self.platform.note).small().color(Color32::from_gray(145)));
            ui.label(egui::RichText::new(format!("Overlay: {} | Cursor global: {} | Hotkeys: {}", if self.platform.overlay_possible { "disponível" } else { "indisponível" }, if self.platform.global_pointer_possible { "disponível" } else { "limitado" }, if self.platform.global_hotkeys_possible { "disponível" } else { "limitado" })).small().color(Color32::from_gray(155)));
            ui.add_space(5.0);
            ui.label(egui::RichText::new(&self.message).small().color(Color32::from_rgb(130, 170, 145)));
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Overlay Roblox: janela transparente, sempre no topo e click-through. No Wayland, o compositor pode bloquear esse comportamento.").small().color(Color32::from_gray(130)));
        });
        egui::CentralPanel::default().show(ctx, |ui| { self.preview(ui); });
        self.overlay(ctx);
    }
}

fn config_path() -> Option<PathBuf> { directories::ProjectDirs::from("com", "Viniii-git", "linux-crosshair-cursor-studio").map(|dirs| dirs.config_dir().join("config.json")) }
fn load_config() -> AppConfig { config_path().and_then(|p| fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([1120.0, 720.0]).with_min_inner_size([900.0, 580.0]), ..Default::default() };
    eframe::run_native("Linux Crosshair & Cursor Studio", options, Box::new(|cc| Ok(Box::new(StudioApp::new(cc)))))
}
