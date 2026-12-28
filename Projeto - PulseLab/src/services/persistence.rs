use std::{
    error::Error,
    time::{SystemTime, UNIX_EPOCH},
};

use rusqlite::{Connection, Result};

use crate::{
    models::metrics::{BatteryState, SystemSnapshot},
    repositories::metrics_repository::{MetricsRepository, NewMetricSnapshot},
};

pub fn save_snapshot(
    connection: &Connection,
    snapshot: &SystemSnapshot,
) -> Result<i64, Box<dyn Error>> {
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let timestamp = i64::try_from(timestamp)?;

    let battery = snapshot.battery;
    let record = NewMetricSnapshot {
        timestamp,
        cpu_usage: f64::from(snapshot.cpu.usage_percent),
        memory_usage: f64::from(snapshot.memory.usage_percent),
        memory_used_bytes: i64::try_from(snapshot.memory.used_bytes)?,
        memory_total_bytes: i64::try_from(snapshot.memory.total_bytes)?,
        battery_percent: battery.and_then(|metrics| metrics.percentage.map(f64::from)),
        battery_state: battery.map(|metrics| {
            match metrics.state {
                BatteryState::Charging => "Charging",
                BatteryState::Discharging => "Discharging",
                BatteryState::Full => "Full",
                BatteryState::Empty => "Empty",
                BatteryState::Paused => "Paused",
                BatteryState::Unknown => "Unknown",
            }
            .to_owned()
        }),
        battery_power_w: battery.and_then(|metrics| metrics.power_w.map(f64::from)),
        battery_energy_wh: battery.and_then(|metrics| metrics.energy_wh.map(f64::from)),
        battery_health_percent: battery.and_then(|metrics| metrics.health_percent.map(f64::from)),
        battery_time_to_empty_secs: battery
            .and_then(|metrics| metrics.time_to_empty_secs)
            .map(i64::try_from)
            .transpose()?,
        battery_time_to_full_secs: battery
            .and_then(|metrics| metrics.time_to_full_secs)
            .map(i64::try_from)
            .transpose()?,
    };

    Ok(MetricsRepository::insert(connection, &record)?)
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use crate::{
        database::schema::initialize_schema,
        models::metrics::{
            BatteryMetrics, BatteryState, CpuMetrics, MemoryMetrics, SystemSnapshot,
        },
        repositories::metrics_repository::MetricsRepository,
    };

    use super::save_snapshot;

    #[test]
    fn saves_system_snapshot_to_database() {
        let connection = Connection::open_in_memory().unwrap();
        initialize_schema(&connection).unwrap();
        let snapshot = SystemSnapshot {
            cpu: CpuMetrics {
                usage_percent: 12.5,
                logical_cores: 8,
            },
            memory: MemoryMetrics {
                total_bytes: 16_000,
                used_bytes: 8_000,
                usage_percent: 50.0,
            },
            battery: Some(BatteryMetrics {
                percentage: Some(75.0),
                state: BatteryState::Discharging,
                energy_wh: Some(30.0),
                energy_full_wh: Some(40.0),
                energy_full_design_wh: Some(45.0),
                power_w: Some(10.0),
                time_to_empty_secs: Some(10_800),
                time_to_full_secs: None,
                health_percent: Some(88.0),
            }),
        };

        let id = save_snapshot(&connection, &snapshot).unwrap();
        let saved = MetricsRepository::list_recent(&connection, 1).unwrap();

        assert!(id > 0);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].data.cpu_usage, 12.5);
        assert_eq!(saved[0].data.memory_usage, 50.0);
        assert_eq!(saved[0].data.battery_percent, Some(75.0));
        assert_eq!(saved[0].data.battery_state.as_deref(), Some("Discharging"));
    }
}
