use eframe::egui::{self, Color32, CornerRadius, Stroke};

pub const BACKGROUND: Color32 = Color32::from_rgb(16, 20, 28);
pub const SURFACE: Color32 = Color32::from_rgb(25, 31, 42);
pub const BORDER: Color32 = Color32::from_rgb(45, 54, 70);
pub const TEXT: Color32 = Color32::from_rgb(232, 237, 244);
pub const MUTED: Color32 = Color32::from_rgb(139, 152, 171);
pub const ACCENT: Color32 = Color32::from_rgb(255, 184, 77);
pub const CPU_COLOR: Color32 = Color32::from_rgb(88, 166, 255);
pub const RAM_COLOR: Color32 = Color32::from_rgb(180, 142, 255);
pub const GREEN: Color32 = Color32::from_rgb(74, 209, 150);

pub fn apply(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BACKGROUND;
    visuals.extreme_bg_color = BACKGROUND;
    visuals.selection.bg_fill = BORDER;
    visuals.selection.stroke = Stroke::new(1.0_f32, TEXT);
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(12.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
    });
}

pub fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(16))
}
