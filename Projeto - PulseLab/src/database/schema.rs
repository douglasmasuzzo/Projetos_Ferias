use rusqlite::Connection;

pub fn initialize_schema(connection: &Connection) -> Result<(), rusqlite::Error> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS metric_snapshots (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp INTEGER NOT NULL,
            cpu_usage REAL NOT NULL CHECK (cpu_usage BETWEEN 0 AND 100),
            memory_usage REAL NOT NULL CHECK (memory_usage BETWEEN 0 AND 100),
            memory_used_bytes INTEGER NOT NULL,
            memory_total_bytes INTEGER NOT NULL,

            battery_percent REAL CHECK (
                battery_percent IS NULL OR battery_percent BETWEEN 0 AND 100
            ),
            battery_state TEXT,
            battery_power_w REAL,
            battery_energy_wh REAL,
            battery_health_percent REAL CHECK (
                battery_health_percent IS NULL OR battery_health_percent BETWEEN 0 AND 100
            ),
            battery_time_to_empty_secs INTEGER,
            battery_time_to_full_secs INTEGER
        );

        CREATE INDEX IF NOT EXISTS
            idx_metric_snapshots_timestamp
        ON metric_snapshots(timestamp);
        ",
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::initialize_schema;

    #[test]
    fn initializes_metric_snapshots_table() {
        let connection = Connection::open_in_memory().unwrap();

        initialize_schema(&connection).unwrap();

        let table_exists: bool = connection
            .query_row(
                "SELECT EXISTS (
                    SELECT 1 FROM sqlite_master
                    WHERE type = 'table' AND name = 'metric_snapshots'
                )",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert!(table_exists);
    }
}
