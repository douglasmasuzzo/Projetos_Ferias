use rusqlite::{Connection, Result};

use crate::repositories::metrics_repository::{MetricSnapshot, MetricsRepository};

pub struct HistoryService;

impl HistoryService {
    /// Recupera as amostras mais recentes.
    pub fn get_recent(&self, connection: &Connection, limit: i64) -> Result<Vec<MetricSnapshot>> {
        MetricsRepository::list_recent(connection, limit)
    }

    /// Recupera as amostras dentro de um intervalo temporal.
    pub fn get_range(
        &self,
        connection: &Connection,
        start_timestamp: i64,
        end_timestamp: i64,
        limit: i64,
    ) -> Result<Vec<MetricSnapshot>> {
        MetricsRepository::list_between(connection, start_timestamp, end_timestamp, limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{
        database::schema::initialize_schema,
        repositories::metrics_repository::{MetricsRepository, NewMetricSnapshot},
    };

    fn setup_database() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        initialize_schema(&connection).unwrap();
        connection
    }

    fn sample_snapshot(timestamp: i64) -> NewMetricSnapshot {
        NewMetricSnapshot {
            timestamp,
            cpu_usage: 25.0,
            memory_usage: 40.0,
            memory_used_bytes: 4_000_000_000,
            memory_total_bytes: 10_000_000_000,
            battery_percent: Some(80.0),
            battery_state: Some("Discharging".to_string()),
            battery_power_w: Some(8.5),
            battery_energy_wh: Some(35.0),
            battery_health_percent: Some(97.0),
            battery_time_to_empty_secs: Some(14400),
            battery_time_to_full_secs: None,
        }
    }

    #[test]
    fn should_retrieve_recent_history() {
        let connection = setup_database();

        MetricsRepository::insert(&connection, &sample_snapshot(1000)).unwrap();

        MetricsRepository::insert(&connection, &sample_snapshot(2000)).unwrap();

        let history = HistoryService;
        let records = history.get_recent(&connection, 10).unwrap();

        assert_eq!(records.len(), 2);
        assert_eq!(records[0].data.timestamp, 2000);
        assert_eq!(records[1].data.timestamp, 1000);
    }

    #[test]
    fn should_retrieve_history_by_timestamp_range() {
        let connection = setup_database();

        for timestamp in [1000, 2000, 3000, 4000] {
            MetricsRepository::insert(&connection, &sample_snapshot(timestamp)).unwrap();
        }

        let history = HistoryService;
        let records = history.get_range(&connection, 2000, 3000, 10).unwrap();

        assert_eq!(records.len(), 2);
        assert_eq!(records[0].data.timestamp, 2000);
        assert_eq!(records[1].data.timestamp, 3000);
    }

    #[test]
    fn should_return_empty_history_for_invalid_range() {
        let connection = setup_database();

        let history = HistoryService;
        let records = history.get_range(&connection, 3000, 1000, 10).unwrap();

        assert!(records.is_empty());
    }
}
