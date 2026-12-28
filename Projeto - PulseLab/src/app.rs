use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui;
use rusqlite::Connection;

use crate::{
    repositories::metrics_repository::MetricSnapshot,
    services::{
        history::HistoryService,
        telemetry::{TelemetryState, TelemetryWorker},
    },
    ui::{dashboard, theme},
};

const HISTORY_LIMIT_PER_MINUTE: i64 = 60;
const HISTORY_REFRESH_INTERVAL: Duration = Duration::from_secs(2);

pub struct PulseLabApp {
    telemetry: TelemetryWorker,
    latest: TelemetryState,

    history_connection: Connection,
    history_service: HistoryService,
    history: Vec<MetricSnapshot>,
    last_history_refresh: Option<Instant>,

    history_window_secs: i64,
}

impl PulseLabApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        telemetry_connection: Connection,
        history_connection: Connection,
    ) -> Self {
        theme::apply(&cc.egui_ctx);

        Self {
            telemetry: TelemetryWorker::start(telemetry_connection),
            latest: TelemetryState::WarmingUp,

            history_connection,
            history_service: HistoryService,
            history: Vec::new(),
            last_history_refresh: None,

            history_window_secs: 60,
        }
    }

    fn refresh_history(&mut self) {
        let end_timestamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(duration) => match i64::try_from(duration.as_millis()) {
                Ok(timestamp) => timestamp,
                Err(error) => {
                    eprintln!("Timestamp do histórico fora do intervalo: {error}");
                    self.last_history_refresh = Some(Instant::now());
                    return;
                }
            },
            Err(error) => {
                eprintln!("Não foi possível obter o horário do sistema: {error}");
                self.last_history_refresh = Some(Instant::now());
                return;
            }
        };

        let start_timestamp = end_timestamp.saturating_sub(self.history_window_secs * 1000);

        let limit = (self.history_window_secs / 60).saturating_mul(HISTORY_LIMIT_PER_MINUTE);

        match self.history_service.get_range(
            &self.history_connection,
            start_timestamp,
            end_timestamp,
            limit,
        ) {
            Ok(records) => {
                self.history = records;
            }
            Err(error) => {
                eprintln!("Falha ao consultar histórico: {error}");
            }
        }

        self.last_history_refresh = Some(Instant::now());
    }
}

impl eframe::App for PulseLabApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(state) = self.telemetry.try_read() {
            self.latest = state;
        }

        let previous_window = self.history_window_secs;

        dashboard::show(
            ctx,
            &self.latest,
            &self.history,
            &mut self.history_window_secs,
        );

        // Uma mudança de período solicita uma consulta imediata.
        let period_changed = previous_window != self.history_window_secs;

        let should_refresh_history = self
            .last_history_refresh
            .map_or(true, |last| last.elapsed() >= HISTORY_REFRESH_INTERVAL);

        if period_changed || should_refresh_history {
            self.refresh_history();
        }

        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
