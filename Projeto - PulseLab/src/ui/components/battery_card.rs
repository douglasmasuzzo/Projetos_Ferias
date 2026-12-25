use std::time::Duration;

use eframe::egui::{self, RichText};

use crate::{
    models::metrics::{BatteryMetrics, BatteryState},
    services::{battery_monitor::BatteryStatus, telemetry::TelemetryState},
    ui::theme,
};

pub fn show(ui: &mut egui::Ui, telemetry: &TelemetryState) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Bateria").size(20.0).color(theme::TEXT));
            ui.add_space(4.0);

            match telemetry {
                TelemetryState::Live {
                    snapshot,
                    battery_status,
                    battery_sampled_at,
                    ..
                } => match battery_status {
                    BatteryStatus::Checking => {
                        message(ui, "Aguardando a primeira leitura...", theme::MUTED);
                    }
                    BatteryStatus::NotPresent => {
                        message(ui, "Nenhuma bateria detectada", theme::MUTED);
                    }
                    BatteryStatus::Unavailable(error) => {
                        message(
                            ui,
                            "Leitura de bateria indisponível (nova tentativa em 10 s)",
                            theme::ACCENT,
                        );
                        ui.label(RichText::new(error).size(12.0).color(theme::MUTED));
                    }
                    BatteryStatus::Available => {
                        match (snapshot.battery.as_ref(), battery_sampled_at) {
                            (Some(metrics), Some(at))
                                if at.elapsed() <= Duration::from_secs(25) =>
                            {
                                show_metrics(ui, metrics);
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Última leitura: {:.0} s atrás",
                                        at.elapsed().as_secs_f32()
                                    ))
                                    .size(12.0)
                                    .color(theme::MUTED),
                                );
                            }
                            _ => message(
                                ui,
                                "Leitura de bateria desatualizada ou indisponível",
                                theme::ACCENT,
                            ),
                        }
                    }
                },
                TelemetryState::WarmingUp => {
                    message(ui, "Aguardando a primeira leitura...", theme::MUTED);
                }
                TelemetryState::Error(_) => {
                    message(ui, "Serviço de telemetria indisponível", theme::ACCENT);
                }
            }
        });
}

fn message(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    ui.label(RichText::new(text).color(color));
}

fn show_metrics(ui: &mut egui::Ui, metrics: &BatteryMetrics) {
    let (state, color) = match metrics.state {
        BatteryState::Charging => ("Carregando", theme::GREEN),
        BatteryState::Discharging => ("Descarregando", theme::CPU_COLOR),
        BatteryState::Full => ("Carga completa", theme::GREEN),
        BatteryState::Empty => ("Vazia", theme::ACCENT),
        BatteryState::Paused => ("Carregamento pausado", theme::MUTED),
        BatteryState::Unknown => ("Estado desconhecido", theme::MUTED),
    };

    let charge = metrics
        .percentage
        .filter(|p| p.is_finite() && (0.0..=100.0).contains(p));
    let charge_color = if charge.is_some_and(|p| p <= 15.0) {
        theme::ACCENT
    } else {
        theme::GREEN
    };

    ui.horizontal(|ui| {
        ui.label(RichText::new(state).color(color));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(value(charge, "%"))
                    .size(22.0)
                    .color(charge_color),
            );
        });
    });

    // Ausência de dados não pode desenhar uma carga de 0%.
    if let Some(percent) = charge {
        ui.add(egui::ProgressBar::new(percent / 100.0).fill(charge_color));
    }

    ui.add_space(8.0);
    ui.columns(3, |columns| {
        let (label, estimate) = match metrics.state {
            BatteryState::Charging => ("Até carga completa", metrics.time_to_full_secs),
            BatteryState::Discharging => ("Autonomia restante", metrics.time_to_empty_secs),
            _ => ("Autonomia restante", None),
        };
        metric(&mut columns[0], label, &duration_text(estimate));
        metric(
            &mut columns[1],
            "Saúde",
            &value(metrics.health_percent, "%"),
        );
        metric(&mut columns[2], "Potência", &value(metrics.power_w, " W"));
    });

    ui.add_space(8.0);
    ui.label(
        RichText::new(format!(
            "Energia: {} / {}  ·  Capacidade de projeto: {}",
            value(metrics.energy_wh, " Wh"),
            value(metrics.energy_full_wh, " Wh"),
            value(metrics.energy_full_design_wh, " Wh"),
        ))
        .color(theme::MUTED),
    );
    ui.label(
        RichText::new("Estimativas fornecidas pelo sistema, quando disponíveis.")
            .size(12.0)
            .color(theme::MUTED),
    );
}

fn metric(ui: &mut egui::Ui, label: &str, reading: &str) {
    ui.label(RichText::new(label).size(12.0).color(theme::MUTED));
    ui.label(RichText::new(reading).size(17.0).color(theme::TEXT));
}

fn value(reading: Option<f32>, unit: &str) -> String {
    match reading.filter(|v| v.is_finite() && *v >= 0.0) {
        Some(v) => format!("{v:.1}{unit}"),
        None => String::from("N/D"),
    }
}

fn duration_text(seconds: Option<u64>) -> String {
    match seconds {
        Some(s) if s >= 3600 => format!("{} h {:02} min", s / 3600, (s % 3600) / 60),
        Some(s) if s >= 60 => format!("{} min", s / 60),
        Some(s) if s > 0 => format!("{s} s"),
        _ => String::from("N/D"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_charge_is_not_zero() {
        assert_eq!(value(None, "%"), "N/D");
        assert_eq!(value(Some(0.0), "%"), "0.0%");
    }

    #[test]
    fn invalid_number_is_unavailable() {
        assert_eq!(value(Some(f32::NAN), " W"), "N/D");
        assert_eq!(value(Some(-1.0), "%"), "N/D");
    }

    #[test]
    fn formats_system_estimates() {
        assert_eq!(duration_text(Some(3720)), "1 h 02 min");
        assert_eq!(duration_text(Some(45)), "45 s");
        assert_eq!(duration_text(None), "N/D");
        assert_eq!(duration_text(Some(0)), "N/D");
    }
}
