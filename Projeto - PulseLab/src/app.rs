use std::time::Duration;

use eframe::egui;

use crate::{
    services::telemetry::{TelemetryState, TelemetryWorker},
    ui::{dashboard, theme},
};

pub struct PulseLabApp {
    telemetry: TelemetryWorker,
    latest: TelemetryState,
}

impl PulseLabApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);

        Self {
            telemetry: TelemetryWorker::start(),
            latest: TelemetryState::WarmingUp,
        }
    }
}

impl eframe::App for PulseLabApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(state) = self.telemetry.try_read() {
            self.latest = state;
        }

        dashboard::show(ctx, &self.latest);

        // A UI consulta o estado quatro vezes por segundo; a coleta
        // do hardware permanece independente, nominalmente a cada 1 s.
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
