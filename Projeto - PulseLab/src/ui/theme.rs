use eframe::egui::{self, Color32};

pub const BACKGROUND: Color32 = Color32::from_rgb(43, 16, 29);
pub const SURFACE: Color32 = Color32::from_rgb(61, 25, 38);
pub const RING_TRACK: Color32 = Color32::from_rgb(95, 57, 74);
pub const TEXT: Color32 = Color32::from_rgb(255, 237, 220);
pub const MUTED: Color32 = Color32::from_rgb(208, 170, 157);
pub const ACCENT: Color32 = Color32::from_rgb(255, 146, 96);
pub const CPU_COLOR: Color32 = Color32::from_rgb(55, 205, 255);
pub const RAM_COLOR: Color32 = Color32::from_rgb(220, 48, 239);
pub const GREEN: Color32 = Color32::from_rgb(100, 230, 160);

pub fn apply(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    ctx.set_visuals(visuals);
}
