use eframe::egui::{self, Color32, CornerRadius, Pos2, ProgressBar, Rect, Stroke, Vec2};

use crate::ui::theme;

pub fn usage_bar(ui: &mut egui::Ui, value: Option<f64>, color: Color32) {
    let value = value.filter(|value| value.is_finite() && (0.0..=100.0).contains(value));

    match value {
        Some(value) => {
            ui.add(
                ProgressBar::new((value / 100.0) as f32)
                    .desired_height(8.0)
                    .fill(color),
            );
        }
        None => {
            ui.add(
                ProgressBar::new(0.0)
                    .desired_height(8.0)
                    .fill(theme::BORDER)
                    .text("N/D"),
            );
        }
    }
}

pub fn battery_icon(ui: &mut egui::Ui, percent: f32, color: Color32) {
    let size = Vec2::new(32.0, 18.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let body = Rect::from_min_size(rect.min, Vec2::new(28.0, 18.0));
    let painter = ui.painter();

    painter.rect_stroke(
        body,
        CornerRadius::same(3),
        Stroke::new(1.5_f32, theme::MUTED),
        egui::StrokeKind::Inside,
    );
    painter.rect_filled(
        Rect::from_min_size(
            body.min + Vec2::splat(3.0),
            Vec2::new(22.0 * (percent.clamp(0.0, 100.0) / 100.0), 12.0),
        ),
        CornerRadius::same(1),
        color,
    );
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(body.right() + 1.0, body.center().y - 4.0),
            Vec2::new(3.0, 8.0),
        ),
        CornerRadius::same(1),
        theme::MUTED,
    );
}
