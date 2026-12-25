use std::f32::consts::{FRAC_PI_2, TAU};

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Sense, Shape, Stroke, Vec2};

use crate::ui::theme;

pub fn show(ui: &mut egui::Ui, label: &str, percent: Option<f32>, color: Color32, detail: &str) {
    let width = ui.available_width().max(1.0);
    let diameter = width.min(270.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, diameter + 56.0), Sense::hover());

    let center = Pos2::new(rect.center().x, rect.top() + diameter / 2.0);
    let radius = (diameter / 2.0 - 12.0).max(8.0);
    let painter = ui.painter();

    painter.circle_filled(center, radius, theme::SURFACE);
    painter.circle_stroke(center, radius, Stroke::new(9.0_f32, theme::RING_TRACK));

    // Uma leitura inválida é diferente de zero.
    let valid = percent.filter(|value| value.is_finite() && (0.0..=100.0).contains(value));

    if let Some(value) = valid {
        if value > 0.0 {
            // Percorre apenas o arco correspondente à porcentagem.
            let end_angle = TAU * value / 100.0;
            let arc_stroke_width: f32 = 9.0;
            let points = (0..=120)
                .map(|step| {
                    let angle = -FRAC_PI_2 + end_angle * step as f32 / 120.0;
                    center + Vec2::new(angle.cos(), angle.sin()) * radius
                })
                .collect::<Vec<_>>();

            painter.add(Shape::line(points, Stroke::new(arc_stroke_width, color)));
        };
    };

    let value_text = match valid {
        Some(value) => format!("{value:.1}%"),
        None => String::from("N/D"),
    };

    painter.text(
        center + Vec2::new(0.0, -40.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(19.0),
        theme::TEXT,
    );

    painter.text(
        center + Vec2::new(0.0, 9.0),
        Align2::CENTER_CENTER,
        value_text,
        FontId::proportional(43.0),
        if valid.is_some() { color } else { theme::MUTED },
    );

    painter.text(
        Pos2::new(rect.center().x, rect.top() + diameter + 15.0),
        Align2::CENTER_CENTER,
        detail,
        FontId::proportional(15.0),
        theme::MUTED,
    );
}
