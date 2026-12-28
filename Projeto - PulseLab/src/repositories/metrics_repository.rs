use rusqlite::{Connection, Result, params};

#[derive(Debug, Clone, PartialEq)]
pub struct NewMetricSnapshot {
    pub timestamp: i64,
    pub cpu_usage: f64,
    pub memory_usage: f64,
    pub memory_used_bytes: i64,
    pub memory_total_bytes: i64,
    pub battery_percent: Option<f64>,
    pub battery_state: Option<String>,
    pub battery_power_w: Option<f64>,
    pub battery_energy_wh: Option<f64>,
    pub battery_health_percent: Option<f64>,
    pub battery_time_to_empty_secs: Option<i64>,
    pub battery_time_to_full_secs: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MetricSnapshot {
    pub id: i64,
    pub data: NewMetricSnapshot,
}

pub struct MetricsRepository;

impl MetricsRepository {
    /// Insere uma nova amostra de métricas no banco de dados.
    pub fn insert(connection: &Connection, snapshot: &NewMetricSnapshot) -> Result<i64> {
        connection.execute(
            "INSERT INTO metric_snapshots (
                timestamp,
                cpu_usage,
                memory_usage,
                memory_used_bytes,
                memory_total_bytes,
                battery_percent,
                battery_state,
                battery_power_w,
                battery_energy_wh,
                battery_health_percent,
                battery_time_to_empty_secs,
                battery_time_to_full_secs
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6,
                ?7, ?8, ?9, ?10, ?11, ?12
            )",
            params![
                snapshot.timestamp,
                snapshot.cpu_usage,
                snapshot.memory_usage,
                snapshot.memory_used_bytes,
                snapshot.memory_total_bytes,
                snapshot.battery_percent,
                snapshot.battery_state,
                snapshot.battery_power_w,
                snapshot.battery_energy_wh,
                snapshot.battery_health_percent,
                snapshot.battery_time_to_empty_secs,
                snapshot.battery_time_to_full_secs,
            ],
        )?;

        Ok(connection.last_insert_rowid())
    }

    /// Recupera as amostras mais recentes.
    /// Limites iguais ou inferiores a zero retornam uma lista vazia.
    pub fn list_recent(connection: &Connection, limit: i64) -> Result<Vec<MetricSnapshot>> {
        if limit <= 0 {
            return Ok(Vec::new());
        }

        let mut statement = connection.prepare(
            "SELECT
                id,
                timestamp,
                cpu_usage,
                memory_usage,
                memory_used_bytes,
                memory_total_bytes,
                battery_percent,
                battery_state,
                battery_power_w,
                battery_energy_wh,
                battery_health_percent,
                battery_time_to_empty_secs,
                battery_time_to_full_secs
            FROM metric_snapshots
            ORDER BY timestamp DESC, id DESC
            LIMIT ?1",
        )?;

        let rows = statement.query_map([limit], |row| {
            Ok(MetricSnapshot {
                id: row.get(0)?,
                data: NewMetricSnapshot {
                    timestamp: row.get(1)?,
                    cpu_usage: row.get(2)?,
                    memory_usage: row.get(3)?,
                    memory_used_bytes: row.get(4)?,
                    memory_total_bytes: row.get(5)?,
                    battery_percent: row.get(6)?,
                    battery_state: row.get(7)?,
                    battery_power_w: row.get(8)?,
                    battery_energy_wh: row.get(9)?,
                    battery_health_percent: row.get(10)?,
                    battery_time_to_empty_secs: row.get(11)?,
                    battery_time_to_full_secs: row.get(12)?,
                },
            })
        })?;

        rows.collect()
    }

    /// Recupera amostras dentro de um intervalo de timestamps.
    /// Os resultados são organizados cronologicamente.
    pub fn list_between(
        connection: &Connection,
        start_timestamp: i64,
        end_timestamp: i64,
        limit: i64,
    ) -> Result<Vec<MetricSnapshot>> {
        if start_timestamp > end_timestamp || limit <= 0 {
            return Ok(Vec::new());
        }

        let mut statement = connection.prepare(
            "SELECT
                id,
                timestamp,
                cpu_usage,
                memory_usage,
                memory_used_bytes,
                memory_total_bytes,
                battery_percent,
                battery_state,
                battery_power_w,
                battery_energy_wh,
                battery_health_percent,
                battery_time_to_empty_secs,
                battery_time_to_full_secs
            FROM metric_snapshots
            WHERE timestamp >= ?1 AND timestamp <= ?2
            ORDER BY timestamp ASC, id ASC
            LIMIT ?3",
        )?;

        let rows = statement.query_map(params![start_timestamp, end_timestamp, limit], |row| {
            Ok(MetricSnapshot {
                id: row.get(0)?,
                data: NewMetricSnapshot {
                    timestamp: row.get(1)?,
                    cpu_usage: row.get(2)?,
                    memory_usage: row.get(3)?,
                    memory_used_bytes: row.get(4)?,
                    memory_total_bytes: row.get(5)?,
                    battery_percent: row.get(6)?,
                    battery_state: row.get(7)?,
                    battery_power_w: row.get(8)?,
                    battery_energy_wh: row.get(9)?,
                    battery_health_percent: row.get(10)?,
                    battery_time_to_empty_secs: row.get(11)?,
                    battery_time_to_full_secs: row.get(12)?,
                },
            })
        })?;

        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::schema::initialize_schema;

    fn setup_database() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        initialize_schema(&connection).unwrap();
        connection
    }

    fn sample_snapshot() -> NewMetricSnapshot {
        NewMetricSnapshot {
            timestamp: 1766700000000,
            cpu_usage: 25.5,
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
    fn should_insert_snapshot() {
        let connection = setup_database();
        let snapshot = sample_snapshot();

        let id = MetricsRepository::insert(&connection, &snapshot).unwrap();

        assert!(id > 0);
    }

    #[test]
    fn should_retrieve_recent_snapshots() {
        let connection = setup_database();
        let snapshot = sample_snapshot();

        MetricsRepository::insert(&connection, &snapshot).unwrap();

        let records = MetricsRepository::list_recent(&connection, 10).unwrap();

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].data.cpu_usage, 25.5);
        assert_eq!(records[0].data.battery_percent, Some(80.0));
    }

    #[test]
    fn should_accept_snapshot_without_battery() {
        let connection = setup_database();
        let mut snapshot = sample_snapshot();

        snapshot.battery_percent = None;
        snapshot.battery_state = None;
        snapshot.battery_power_w = None;
        snapshot.battery_energy_wh = None;
        snapshot.battery_health_percent = None;
        snapshot.battery_time_to_empty_secs = None;
        snapshot.battery_time_to_full_secs = None;

        MetricsRepository::insert(&connection, &snapshot).unwrap();

        let records = MetricsRepository::list_recent(&connection, 10).unwrap();

        assert_eq!(records.len(), 1);
        assert_eq!(records[0].data.battery_percent, None);
    }

    #[test]
    fn should_return_empty_list_when_limit_is_zero() {
        let connection = setup_database();

        let records = MetricsRepository::list_recent(&connection, 0).unwrap();

        assert!(records.is_empty());
    }

    #[test]
    fn should_return_empty_list_when_limit_is_negative() {
        let connection = setup_database();

        let records = MetricsRepository::list_recent(&connection, -1).unwrap();

        assert!(records.is_empty());
    }
}
