use eframe::egui::{self, Color32, RichText};
use egui_plot::{Line, Plot};

use crate::{repositories::metrics_repository::MetricSnapshot, ui::theme};

pub fn show(ui: &mut egui::Ui, history: &[MetricSnapshot], window_secs: i64) {
    ui.add_space(16.0);

    egui::Frame::new()
        .fill(theme::SURFACE)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Análise histórica")
                    .size(20.0)
                    .color(theme::TEXT),
            );

            ui.label(
                RichText::new(format!(
                    "Evolução das métricas nos últimos {}",
                    format_period(window_secs)
                ))
                .color(theme::MUTED),
            );

            ui.add_space(12.0);

            if history.is_empty() {
                ui.label(RichText::new("Aguardando dados históricos...").color(theme::MUTED));
                return;
            }

            show_metric_plot(
                ui,
                "CPU",
                "cpu_history",
                history,
                window_secs,
                Color32::from_rgb(96, 165, 250),
                |record| Some(record.data.cpu_usage as f64),
            );

            ui.add_space(12.0);

            show_metric_plot(
                ui,
                "RAM",
                "ram_history",
                history,
                window_secs,
                Color32::from_rgb(52, 211, 153),
                |record| Some(record.data.memory_usage as f64),
            );

            ui.add_space(12.0);

            show_metric_plot(
                ui,
                "Bateria",
                "battery_history",
                history,
                window_secs,
                Color32::from_rgb(251, 191, 36),
                |record| record.data.battery_percent.map(|value| value as f64),
            );
        });
}

fn format_period(seconds: i64) -> String {
    match seconds {
        60 => "60 segundos".to_owned(),
        300 => "5 minutos".to_owned(),
        900 => "15 minutos".to_owned(),
        _ => format!("{seconds} segundos"),
    }
}

fn show_metric_plot<F>(
    ui: &mut egui::Ui,
    title: &str,
    plot_id: &str,
    history: &[MetricSnapshot],
    window_secs: i64,
    color: Color32,
    value_selector: F,
) where
    F: Fn(&MetricSnapshot) -> Option<f64>,
{
    ui.label(RichText::new(title).size(16.0).color(theme::TEXT));

    let Some(newest_timestamp) = history.iter().map(|record| record.data.timestamp).max() else {
        return;
    };

    let cutoff_timestamp = newest_timestamp.saturating_sub(window_secs * 1000);

    let mut samples: Vec<(i64, f64)> = history
        .iter()
        .filter_map(|record| {
            let timestamp = record.data.timestamp;

            if timestamp < cutoff_timestamp {
                return None;
            }

            let value = value_selector(record)?;

            if !value.is_finite() || !(0.0..=100.0).contains(&value) {
                return None;
            }

            Some((timestamp, value))
        })
        .collect();

    samples.sort_by_key(|(timestamp, _)| *timestamp);

    if samples.is_empty() {
        ui.label(RichText::new("Nenhuma amostra válida neste período.").color(theme::MUTED));
        return;
    }

    let points: Vec<[f64; 2]> = samples
        .iter()
        .map(|(timestamp, value)| {
            let elapsed = (*timestamp - newest_timestamp) as f64 / 1000.0;
            [elapsed, *value]
        })
        .collect();

    let line = Line::new(points).name(title).color(color).width(2.0_f32);

    Plot::new(plot_id)
        .height(160.0)
        .include_x(-(window_secs as f64))
        .include_x(0.0)
        .include_y(0.0)
        .include_y(100.0)
        .allow_zoom(false)
        .allow_drag(false)
        .label_formatter(|name, point| {
            format!(
                "{}\nTempo: {:.1} s atrás\nValor: {:.2}%",
                name,
                point.x.abs(),
                point.y
            )
        })
        .show(ui, |plot_ui| {
            plot_ui.line(line);
        });
}
