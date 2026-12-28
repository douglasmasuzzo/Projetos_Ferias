use std::time::Duration;

use eframe::egui::{self, RichText};

use crate::{
    models::statistics::{HistoryStatistics, MetricStatistics},
    repositories::metrics_repository::MetricSnapshot,
    services::{
        battery_monitor::BatteryStatus, statistics::StatisticsService, telemetry::TelemetryState,
    },
    ui::{
        components::{battery_card, gauge, history_charts},
        theme,
    },
};

const GIB: f64 = 1_073_741_824.0;

pub fn show(
    ctx: &egui::Context,
    state: &TelemetryState,
    history: &[MetricSnapshot],
    history_window_secs: &mut i64,
) {
    let statistics = StatisticsService::calculate(history);
    let (status, status_color) = match state {
        TelemetryState::WarmingUp => ("AGUARDANDO", theme::MUTED),
        TelemetryState::Error(_) => ("ERRO DE COLETA", theme::ACCENT),
        TelemetryState::Live { sampled_at, .. }
            if sampled_at.elapsed() > Duration::from_secs(3) =>
        {
            ("DESATUALIZADO", theme::ACCENT)
        }
        TelemetryState::Live { snapshot, .. }
            if snapshot.cpu.logical_cores == 0
                || !snapshot.cpu.usage_percent.is_finite()
                || !(0.0..=100.0).contains(&snapshot.cpu.usage_percent)
                || snapshot.memory.total_bytes == 0
                || snapshot.memory.used_bytes > snapshot.memory.total_bytes =>
        {
            ("COLETA PARCIAL", theme::ACCENT)
        }
        TelemetryState::Live {
            battery_status: BatteryStatus::Unavailable(_),
            ..
        } => ("COLETA PARCIAL", theme::ACCENT),
        TelemetryState::Live { .. } => ("AO VIVO", theme::GREEN),
    };

    let (cpu, ram, cpu_detail, ram_detail) = match state {
        TelemetryState::Live { snapshot, .. } => {
            let cpu_value = (snapshot.cpu.logical_cores > 0).then_some(snapshot.cpu.usage_percent);

            let memory_available = snapshot.memory.total_bytes > 0
                && snapshot.memory.used_bytes <= snapshot.memory.total_bytes;

            let ram_value = memory_available.then_some(snapshot.memory.usage_percent);

            let cpu_detail = if snapshot.cpu.logical_cores > 0 {
                format!("{} núcleos lógicos", snapshot.cpu.logical_cores)
            } else {
                "Processador indisponível".to_owned()
            };

            let ram_detail = if memory_available {
                format!(
                    "{:.2} / {:.2} GiB",
                    snapshot.memory.used_bytes as f64 / GIB,
                    snapshot.memory.total_bytes as f64 / GIB
                )
            } else {
                "Memória indisponível".to_owned()
            };

            (cpu_value, ram_value, cpu_detail, ram_detail)
        }
        _ => (
            None,
            None,
            "Sem leitura válida".to_owned(),
            "Sem leitura válida".to_owned(),
        ),
    };

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BACKGROUND)
                .inner_margin(egui::Margin::same(24)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Frame::new()
                    .fill(theme::SURFACE)
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("PulseLab").size(28.0).color(theme::ACCENT));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(RichText::new(status).size(13.0).color(status_color));
                                },
                            );
                        });
                        ui.label(RichText::new("Monitoramento do sistema").color(theme::MUTED));
                    });

                ui.add_space(16.0);

                ui.columns(2, |columns| {
                    gauge::show(&mut columns[0], "CPU", cpu, theme::CPU_COLOR, &cpu_detail);
                    gauge::show(&mut columns[1], "RAM", ram, theme::RAM_COLOR, &ram_detail);
                });

                ui.add_space(12.0);
                battery_card::show(ui, state);

                ui.add_space(16.0);

                egui::Frame::new()
                    .fill(theme::SURFACE)
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Período de análise").color(theme::TEXT));

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    egui::ComboBox::from_id_salt("history_period")
                                        .selected_text(match *history_window_secs {
                                            60 => "60 segundos",
                                            300 => "5 minutos",
                                            900 => "15 minutos",
                                            _ => "Personalizado",
                                        })
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                history_window_secs,
                                                60,
                                                "60 segundos",
                                            );

                                            ui.selectable_value(
                                                history_window_secs,
                                                300,
                                                "5 minutos",
                                            );

                                            ui.selectable_value(
                                                history_window_secs,
                                                900,
                                                "15 minutos",
                                            );
                                        });
                                },
                            );
                        });
                    });

                history_charts::show(ui, history, *history_window_secs);
                show_statistics(ui, &statistics);
                show_history(ui, history);
                ui.add_space(16.0);
                ui.separator();
                ui.add_space(8.0);

                match state {
                    TelemetryState::WarmingUp => {
                        ui.label(
                            RichText::new("Preparando a primeira amostra...").color(theme::MUTED),
                        );
                    }
                    TelemetryState::Error(error) => {
                        ui.label(
                            RichText::new(format!("Falha na coleta: {error}")).color(theme::ACCENT),
                        );
                    }
                    TelemetryState::Live { sampled_at, .. } => {
                        ui.label(
                            RichText::new(format!(
                                "Última amostra: {:.1} s atrás",
                                sampled_at.elapsed().as_secs_f32()
                            ))
                            .color(theme::MUTED),
                        );
                    }
                };

                ui.label(
                    RichText::new("CPU/RAM: 1 s  ·  Bateria: 10 s  ·  v0.1.0")
                        .size(13.0)
                        .color(theme::MUTED),
                );
            });
        });
}

fn show_statistics(ui: &mut egui::Ui, statistics: &HistoryStatistics) {
    ui.add_space(16.0);
    egui::Frame::new()
        .fill(theme::SURFACE)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Estatísticas do período")
                    .size(18.0)
                    .color(theme::TEXT),
            );

            ui.add_space(8.0);
            ui.columns(3, |columns| {
                show_metric_statistics(&mut columns[0], "CPU", &statistics.cpu);
                show_metric_statistics(&mut columns[1], "RAM", &statistics.memory);
                show_metric_statistics(&mut columns[2], "Bateria", &statistics.battery);
            });
        });
}

fn show_metric_statistics(ui: &mut egui::Ui, label: &str, statistics: &MetricStatistics) {
    let format_value = |value: Option<f64>| {
        value
            .map(|value| format!("{value:.1}%"))
            .unwrap_or_else(|| "--".to_owned())
    };

    ui.vertical(|ui| {
        ui.label(RichText::new(label).color(theme::TEXT));
        ui.label(format!("Média: {}", format_value(statistics.average)));
        ui.label(format!("Mín: {}", format_value(statistics.minimum)));
        ui.label(format!("Máx: {}", format_value(statistics.maximum)));
        ui.label(
            RichText::new(format!("{} amostras", statistics.sample_count)).color(theme::MUTED),
        );
    });
}

fn show_history(ui: &mut egui::Ui, history: &[MetricSnapshot]) {
    ui.add_space(16.0);
    egui::Frame::new()
        .fill(theme::SURFACE)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Histórico recente")
                    .size(18.0)
                    .color(theme::TEXT),
            );

            if history.is_empty() {
                ui.label(RichText::new("Ainda não há amostras.").color(theme::MUTED));
                return;
            }

            let newest_timestamp = history
                .last()
                .map(|record| record.data.timestamp)
                .unwrap_or_default();

            egui::Grid::new("metrics_history")
                .striped(true)
                .show(ui, |ui| {
                    ui.label(RichText::new("Amostra").color(theme::MUTED));
                    ui.label(RichText::new("CPU").color(theme::MUTED));
                    ui.label(RichText::new("RAM").color(theme::MUTED));
                    ui.label(RichText::new("Bateria").color(theme::MUTED));
                    ui.end_row();

                    for record in history.iter().rev().take(10) {
                        let age_seconds =
                            newest_timestamp.saturating_sub(record.data.timestamp) / 1000;
                        let age_label = if age_seconds < 60 {
                            format!("{age_seconds}s atrás")
                        } else {
                            format!("{}min atrás", age_seconds / 60)
                        };
                        let battery = record
                            .data
                            .battery_percent
                            .map(|value| format!("{value:.1}%"))
                            .unwrap_or_else(|| "N/D".to_owned());

                        ui.label(age_label);
                        ui.label(format!("{:.1}%", record.data.cpu_usage));
                        ui.label(format!("{:.1}%", record.data.memory_usage));
                        ui.label(battery);
                        ui.end_row();
                    }
                });
        });
}
