use std::time::Duration;

use eframe::egui::{self, Color32, RichText, Sense, Vec2};

use crate::{
    models::statistics::{HistoryStatistics, MetricStatistics},
    repositories::metrics_repository::MetricSnapshot,
    services::{
        battery_monitor::BatteryStatus, statistics::StatisticsService, telemetry::TelemetryState,
    },
    ui::{
        components::{
            battery_card, graphics, history_charts,
            metric_card::{self, MetricCard},
        },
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

    let tab_id = egui::Id::new("dashboard_tab");
    let mut tab = ctx.data_mut(|data| data.get_temp::<Tab>(tab_id).unwrap_or_default());

    let bar = egui::Frame::new()
        .fill(theme::BACKGROUND)
        .inner_margin(egui::Margin::symmetric(24, 12));
    let is_live = status == "AO VIVO";

    egui::TopBottomPanel::top("header")
        .frame(bar)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("PulseLab").size(24.0).strong());
                if is_live {
                    live_indicator(ui);
                } else {
                    ui.label(RichText::new(status).size(12.0).color(status_color));
                }
            });
            ui.horizontal(|ui| {
                ui.selectable_value(&mut tab, Tab::Overview, "Visão geral");
                ui.selectable_value(&mut tab, Tab::History, "Histórico");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Ordem invertida: o layout começa pela direita.
                    ui.selectable_value(history_window_secs, 900, "15 min");
                    ui.selectable_value(history_window_secs, 300, "5 min");
                    ui.selectable_value(history_window_secs, 60, "60 s");
                });
            });
        });

    egui::TopBottomPanel::bottom("footer")
        .frame(bar)
        .show(ctx, |ui| {
            let (text, color) = match state {
                TelemetryState::WarmingUp => {
                    ("Preparando a primeira amostra...".to_owned(), theme::MUTED)
                }
                TelemetryState::Error(error) => {
                    (format!("Falha na coleta: {error}"), theme::ACCENT)
                }
                TelemetryState::Live { sampled_at, .. } => (
                    format!(
                        "Última amostra: {:.1} s atrás",
                        sampled_at.elapsed().as_secs_f32()
                    ),
                    theme::MUTED,
                ),
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(text).size(12.0).color(color));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new("CPU/RAM a cada 1 s, bateria a cada 10 s (v0.1.0)")
                            .size(12.0)
                            .color(theme::MUTED),
                    );
                });
            });
        });

    ctx.data_mut(|data| data.insert_temp(tab_id, tab));
    let window_secs = *history_window_secs;

    egui::CentralPanel::default().frame(bar).show(ctx, |ui| {
        egui::ScrollArea::vertical()
            .id_salt(tab)
            .show(ui, |ui| match tab {
                Tab::Overview => {
                    ui.columns(2, |columns| {
                        metric_card::show(
                            &mut columns[0],
                            MetricCard {
                                title: "CPU",
                                current: cpu,
                                detail: &cpu_detail,
                                color: theme::CPU_COLOR,
                                statistics: &statistics.cpu,
                            },
                            history,
                            window_secs,
                            |r| Some(r.data.cpu_usage as f64),
                        );
                        metric_card::show(
                            &mut columns[1],
                            MetricCard {
                                title: "RAM",
                                current: ram,
                                detail: &ram_detail,
                                color: theme::RAM_COLOR,
                                statistics: &statistics.memory,
                            },
                            history,
                            window_secs,
                            |r| Some(r.data.memory_usage as f64),
                        );
                    });
                    ui.add_space(4.0);
                    battery_card::show(ui, state);
                }
                Tab::History => {
                    theme::card().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("Carga da bateria").size(15.0));
                        history_charts::show(
                            ui,
                            "Bateria",
                            history,
                            window_secs,
                            theme::GREEN,
                            |r| r.data.battery_percent.map(|v| v as f64),
                        );
                    });
                    show_statistics(ui, &statistics);
                    show_history(ui, history);
                }
            });
    });
}

fn live_indicator(ui: &mut egui::Ui) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
    let time = ui.ctx().input(|input| input.time) as f32;
    let pulse = ((time * std::f32::consts::TAU / 1.8).sin() + 1.0) * 0.5;
    let center = rect.center();
    let painter = ui.painter();

    painter.circle_filled(
        center,
        5.0 + pulse * 4.0,
        Color32::from_rgba_unmultiplied(74, 209, 150, (18.0 + pulse * 42.0) as u8),
    );
    painter.circle_filled(center, 4.0, theme::GREEN);

    response.on_hover_text("Ao vivo");
}

#[derive(Clone, Copy, Default, PartialEq, Hash)]
enum Tab {
    #[default]
    Overview,
    History,
}

fn show_statistics(ui: &mut egui::Ui, statistics: &HistoryStatistics) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new("Estatísticas do período")
                .size(18.0)
                .color(theme::TEXT),
        );

        ui.add_space(8.0);
        ui.columns(3, |columns| {
            show_metric_statistics(&mut columns[0], "CPU", &statistics.cpu, theme::CPU_COLOR);
            show_metric_statistics(&mut columns[1], "RAM", &statistics.memory, theme::RAM_COLOR);
            show_metric_statistics(
                &mut columns[2],
                "Bateria",
                &statistics.battery,
                theme::GREEN,
            );
        });
    });
}

fn show_metric_statistics(
    ui: &mut egui::Ui,
    label: &str,
    statistics: &MetricStatistics,
    color: egui::Color32,
) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).color(color).strong());
        for (name, value) in [
            ("Mínimo", statistics.minimum),
            ("Média", statistics.average),
            ("Máximo", statistics.maximum),
        ] {
            let text = value.map_or_else(|| "--".to_owned(), |v| format!("{v:.1}%"));
            ui.label(RichText::new(format!("{name}: {text}")).size(13.0));
            graphics::usage_bar(ui, value, color);
        }
        ui.label(
            RichText::new(format!("{} amostras", statistics.sample_count)).color(theme::MUTED),
        );
    });
}

fn show_history(ui: &mut egui::Ui, history: &[MetricSnapshot]) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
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

        ui.columns(4, |columns| {
            for (column, title) in columns.iter_mut().zip(["Amostra", "CPU", "RAM", "Bateria"]) {
                column.label(RichText::new(title).color(theme::MUTED));
            }
        });
        ui.separator();

        for record in history.iter().rev().take(10) {
            let age = newest_timestamp.saturating_sub(record.data.timestamp) / 1000;
            let values = [
                (Some(record.data.cpu_usage as f64), theme::CPU_COLOR),
                (Some(record.data.memory_usage as f64), theme::RAM_COLOR),
                (record.data.battery_percent.map(|v| v as f64), theme::GREEN),
            ];

            ui.columns(4, |columns| {
                columns[0].label(if age < 60 {
                    format!("{age}s atrás")
                } else {
                    format!("{}min atrás", age / 60)
                });
                for (column, (value, color)) in columns[1..].iter_mut().zip(values) {
                    column.label(value.map_or_else(|| "N/D".to_owned(), |v| format!("{v:.1}%")));
                    graphics::usage_bar(column, value, color);
                }
            });
        }
    });
}
