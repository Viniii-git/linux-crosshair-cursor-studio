#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]



use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Vec2};

use serde::{Deserialize, Serialize};

use std::{fs, path::PathBuf};



#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]

enum CrosshairMode { WindowCenter, FollowMouse }

impl CrosshairMode { fn label(self) -> &'static str { match self { Self::WindowCenter => "Window Center", Self::FollowMouse => "Follow Mouse" } } }



#[derive(Clone, Debug, Serialize, Deserialize)]

struct CrosshairSettings { color: [u8; 4], thickness: f32, length: f32, gap: f32, dot: bool, outline: bool, opacity: f32 }

impl Default for CrosshairSettings { fn default() -> Self { Self { color: [70, 220, 255, 255], thickness: 3.0, length: 20.0, gap: 7.0, dot: true, outline: true, opacity: 1.0 } } }



#[derive(Clone, Debug, Serialize, Deserialize)]

struct AppConfig { enabled: bool, mode: CrosshairMode, crosshair: CrosshairSettings, cursor_path: Option<String>, cursor_scale: f32 }

impl Default for AppConfig { fn default() -> Self { Self { enabled: true, mode: CrosshairMode::WindowCenter, crosshair: CrosshairSettings::default(), cursor_path: None, cursor_scale: 1.0 } } }



struct StudioApp { config: AppConfig, saved_presets: Vec<String>, selected_preset: usize, preview_cursor: Pos2, message: String }

impl StudioApp {
  
    fn new(cc: &eframe::CreationContext<'_>) -> Self { egui_extras::install_image_loaders(&cc.egui_ctx); let mut app = Self { config: load_config(), saved_presets: vec!["Default".into()], selected_preset: 0, preview_cursor: Pos2::ZERO, message: "Pronto".into() }; app.preview_cursor = Pos2::new(310.0, 180.0); app }
  
    fn save(&mut self) { match config_path() { Some(path) => match fs::create_dir_all(path.parent().unwrap()).and_then(|_| fs::write(path, serde_json::to_vec_pretty(&self.config).unwrap())) { Ok(_) => self.message = "Configuração salva".into(), Err(err) => self.message = format!("Falha ao salvar: {err}"), }, None => self.message = "Não foi possível localizar a pasta de configuração".into(), } }
  
    fn import_cursor(&mut self) { if let Some(path) = rfd::FileDialog::new().add_filter("Imagens", &["png", "svg", "webp", "jpg", "jpeg"]).pick_file() { self.config.cursor_path = Some(path.display().to_string()); self.message = format!("Ponteiro importado: {}", path.file_name().unwrap_or_default().to_string_lossy()); self.save(); } }
  
    fn draw_crosshair(&self, painter: &egui::Painter, center: Pos2) { if !self.config.enabled { return; } let c = self.config.crosshair.color; let color = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (c[3] as f32 * self.config.crosshair.opacity) as u8); let s = &self.config.crosshair; let gap = s.gap; let len = s.length; let stroke = Stroke::new(s.thickness, color); let outline = Stroke::new(s.thickness + 3.0, Color32::from_black_alpha(150)); let lines = [(Pos2::new(center.x - gap - len, center.y), Pos2::new(center.x - gap, center.y)), (Pos2::new(center.x + gap, center.y), Pos2::new(center.x + gap + len, center.y)), (Pos2::new(center.x, center.y - gap - len), Pos2::new(center.x, center.y - gap)), (Pos2::new(center.x, center.y + gap), Pos2::new(center.x, center.y + gap + len))]; for (a, b) in lines { if s.outline { painter.line_segment([a, b], outline); } painter.line_segment([a, b], stroke); } if s.dot { if s.outline { painter.circle_filled(center, s.thickness + 2.0, Color32::from_black_alpha(150)); } painter.circle_filled(center, s.thickness, color); } }
  
    fn preview(&mut self, ui: &mut egui::Ui) { let available = ui.available_size_before_wrap(); let (rect, response) =




