use eframe::egui::{self, Color32, RichText};

use crate::{
    models::statistics::MetricStatistics,
    repositories::metrics_repository::MetricSnapshot,
    ui::{
        components::{graphics, history_charts},
        theme,
    },
};

pub struct MetricCard<'a> {
    pub title: &'a str,
    pub current: Option<f32>,
    pub detail: &'a str,
    pub color: Color32,
    pub statistics: &'a MetricStatistics,
}

pub fn show(
    ui: &mut egui::Ui,
    card: MetricCard<'_>,
    history: &[MetricSnapshot],
    window_secs: i64,
    value_selector: impl Fn(&MetricSnapshot) -> Option<f64>,
) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());

        // Uma leitura inválida é diferente de zero.
        let valid = card
            .current
            .filter(|v| v.is_finite() && (0.0..=100.0).contains(v));

        ui.label(RichText::new(card.title).size(15.0).color(theme::MUTED));
        ui.label(
            RichText::new(valid.map_or_else(|| "N/D".to_owned(), |v| format!("{v:.1}%")))
                .size(44.0)
                .color(if valid.is_some() {
                    theme::TEXT
                } else {
                    theme::MUTED
                }),
        );
        graphics::usage_bar(ui, valid.map(f64::from), card.color);
        ui.label(RichText::new(card.detail).color(theme::MUTED));
        ui.add_space(8.0);

        history_charts::show(
            ui,
            card.title,
            history,
            window_secs,
            card.color,
            value_selector,
        );

        ui.add_space(8.0);
        let text = |v: Option<f64>| v.map_or_else(|| "--".to_owned(), |v| format!("{v:.1}%"));
        ui.columns(3, |columns| {
            let values = [
                ("Mínimo", card.statistics.minimum),
                ("Média", card.statistics.average),
                ("Máximo", card.statistics.maximum),
            ];
            for (column, (label, v)) in columns.iter_mut().zip(values) {
                column.label(RichText::new(label).size(12.0).color(theme::MUTED));
                column.label(RichText::new(text(v)).size(16.0));
            }
        });
    });
}
