use std::time::Duration;

use eframe::egui::{self, RichText};

use crate::{
    services::{battery_monitor::BatteryStatus, telemetry::TelemetryState},
    ui::{
        components::{battery_card, gauge},
        theme,
    },
};

const GIB: f64 = 1_073_741_824.0;

pub fn show(ctx: &egui::Context, state: &TelemetryState) {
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
