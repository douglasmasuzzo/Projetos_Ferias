use std::{
    sync::{
        Arc, Mutex, TryLockError,
        mpsc::{self, RecvTimeoutError, Sender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use sysinfo::{MINIMUM_CPU_UPDATE_INTERVAL, System};

use crate::{
    collectors,
    models::metrics::SystemSnapshot,
    services::{
        battery_monitor::{BatteryMonitor, BatteryStatus},
        persistence,
    },
};

#[derive(Clone)]
pub enum TelemetryState {
    WarmingUp,
    Live {
        snapshot: SystemSnapshot,
        sampled_at: Instant,
        battery_status: BatteryStatus,
        battery_sampled_at: Option<Instant>,
    },
    Error(String),
}

pub struct TelemetryWorker {
    shared: Arc<Mutex<TelemetryState>>,
    stop: Sender<()>,
    thread: Option<JoinHandle<()>>,
}

impl TelemetryWorker {
    pub fn start(connection: rusqlite::Connection) -> Self {
        let shared = Arc::new(Mutex::new(TelemetryState::WarmingUp));
        let worker_state = Arc::clone(&shared);
        let (stop, stop_rx) = mpsc::channel::<()>();

        // O objeto System pertence apenas à thread de coleta.
        let worker = thread::Builder::new()
            .name("pulselab-telemetry".to_owned())
            .spawn(move || {
                let mut system = match System::new_all() {
                    Ok(system) => system,
                    Err(error) => {
                        publish(&worker_state, TelemetryState::Error(error.to_string()));
                        return;
                    }
                };

                // BatteryCollector também pertence exclusivamente à thread.
                let mut battery = BatteryMonitor::new();
                system.refresh_cpu_usage();

                let interval = Duration::from_secs(1).max(MINIMUM_CPU_UPDATE_INTERVAL);

                // A primeira amostra válida necessita de uma leitura anterior.
                // recv_timeout também permite interromper a espera ao fechar.
                while matches!(
                    stop_rx.recv_timeout(interval),
                    Err(RecvTimeoutError::Timeout)
                ) {
                    system.refresh_cpu_usage();
                    system.refresh_memory();

                    let cpu = collectors::cpu::collect(&system);
                    let memory = collectors::memory::collect(&system);
                    let sampled_at = Instant::now();

                    battery.refresh_if_due();

                    let snapshot = SystemSnapshot {
                        cpu,
                        memory,
                        battery: battery.metrics,
                    };

                    if let Err(error) = persistence::save_snapshot(&connection, &snapshot) {
                        publish(&worker_state, TelemetryState::Error(error.to_string()));
                        break;
                    }

                    publish(
                        &worker_state,
                        TelemetryState::Live {
                            snapshot,
                            sampled_at,
                            battery_status: battery.status.clone(),
                            battery_sampled_at: battery.sampled_at,
                        },
                    );
                }
            });

        let thread = match worker {
            Ok(handle) => Some(handle),
            Err(error) => {
                publish(&shared, TelemetryState::Error(error.to_string()));
                None
            }
        };

        Self {
            shared,
            stop,
            thread,
        }
    }

    // Não bloqueia a thread gráfica aguardando o Mutex.
    pub fn try_read(&self) -> Option<TelemetryState> {
        match self.shared.try_lock() {
            Ok(state) => Some(state.clone()),
            Err(TryLockError::WouldBlock) => None,
            Err(TryLockError::Poisoned(_)) => Some(TelemetryState::Error(
                "Estado da telemetria indisponível".to_owned(),
            )),
        }
    }
}

fn publish(shared: &Mutex<TelemetryState>, value: TelemetryState) {
    if let Ok(mut current) = shared.lock() {
        *current = value;
    }
}

impl Drop for TelemetryWorker {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.thread.take() {
            // Aguarda a leitura em andamento, se houver.
            let _ = worker.join();
        }
    }
}
