use eframe::egui::{self, Color32, RichText};
use egui_plot::{Line, Plot};

use crate::{repositories::metrics_repository::MetricSnapshot, ui::theme};

pub fn show<F>(
    ui: &mut egui::Ui,
    title: &str,
    history: &[MetricSnapshot],
    window_secs: i64,
    color: Color32,
    value_selector: F,
) where
    F: Fn(&MetricSnapshot) -> Option<f64>,
{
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

    let line = Line::new(points)
        .name(title)
        .color(color)
        .width(2.0_f32)
        .fill(0.0_f32);

    Plot::new(("history_plot", title))
        .height(150.0)
        .show_axes([false, true])
        .show_background(false)
        .show_grid([false, true])
        .allow_scroll(false)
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
