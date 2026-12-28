use crate::{
    models::statistics::{HistoryStatistics, MetricStatistics},
    repositories::metrics_repository::MetricSnapshot,
};

pub struct StatisticsService;

impl StatisticsService {
    /// Calcula as estatísticas de CPU, RAM e bateria.
    pub fn calculate(history: &[MetricSnapshot]) -> HistoryStatistics {
        let cpu_values = history.iter().map(|record| record.data.cpu_usage as f64);

        let memory_values = history.iter().map(|record| record.data.memory_usage as f64);

        let battery_values = history
            .iter()
            .filter_map(|record| record.data.battery_percent.map(|value| value as f64));

        HistoryStatistics {
            cpu: Self::calculate_metric(cpu_values),
            memory: Self::calculate_metric(memory_values),
            battery: Self::calculate_metric(battery_values),
        }
    }

    /// Calcula média, mínimo, máximo e quantidade de amostras.
    fn calculate_metric<I>(values: I) -> MetricStatistics
    where
        I: Iterator<Item = f64>,
    {
        let mut sum = 0.0;
        let mut minimum = f64::INFINITY;
        let mut maximum = f64::NEG_INFINITY;
        let mut sample_count = 0usize;

        for value in values {
            if !value.is_finite() || !(0.0..=100.0).contains(&value) {
                continue;
            }

            sum += value;
            minimum = minimum.min(value);
            maximum = maximum.max(value);
            sample_count += 1;
        }

        if sample_count == 0 {
            return MetricStatistics::default();
        }

        MetricStatistics {
            average: Some(sum / sample_count as f64),
            minimum: Some(minimum),
            maximum: Some(maximum),
            sample_count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::repositories::metrics_repository::NewMetricSnapshot;

    fn sample_snapshot(cpu: f64, memory: f64, battery: Option<f64>) -> MetricSnapshot {
        MetricSnapshot {
            id: 1,
            data: NewMetricSnapshot {
                timestamp: 1000,
                cpu_usage: cpu,
                memory_usage: memory,
                memory_used_bytes: 4_000_000_000,
                memory_total_bytes: 10_000_000_000,
                battery_percent: battery,
                battery_state: Some("Discharging".to_string()),
                battery_power_w: None,
                battery_energy_wh: None,
                battery_health_percent: None,
                battery_time_to_empty_secs: None,
                battery_time_to_full_secs: None,
            },
        }
    }

    #[test]
    fn should_calculate_average_minimum_and_maximum() {
        let history = vec![
            sample_snapshot(20.0, 30.0, Some(80.0)),
            sample_snapshot(40.0, 50.0, Some(60.0)),
            sample_snapshot(60.0, 70.0, Some(40.0)),
        ];

        let statistics = StatisticsService::calculate(&history);

        assert_eq!(statistics.cpu.average, Some(40.0));
        assert_eq!(statistics.cpu.minimum, Some(20.0));
        assert_eq!(statistics.cpu.maximum, Some(60.0));
        assert_eq!(statistics.cpu.sample_count, 3);

        assert_eq!(statistics.memory.average, Some(50.0));
        assert_eq!(statistics.memory.minimum, Some(30.0));
        assert_eq!(statistics.memory.maximum, Some(70.0));

        assert_eq!(statistics.battery.average, Some(60.0));
        assert_eq!(statistics.battery.minimum, Some(40.0));
        assert_eq!(statistics.battery.maximum, Some(80.0));
    }

    #[test]
    fn should_ignore_missing_battery_samples() {
        let history = vec![
            sample_snapshot(20.0, 30.0, Some(80.0)),
            sample_snapshot(40.0, 50.0, None),
            sample_snapshot(60.0, 70.0, Some(40.0)),
        ];

        let statistics = StatisticsService::calculate(&history);

        assert_eq!(statistics.battery.average, Some(60.0));
        assert_eq!(statistics.battery.sample_count, 2);
    }

    #[test]
    fn should_return_empty_statistics_for_empty_history() {
        let statistics = StatisticsService::calculate(&[]);

        assert_eq!(statistics.cpu, MetricStatistics::default());
        assert_eq!(statistics.memory, MetricStatistics::default());
        assert_eq!(statistics.battery, MetricStatistics::default());
    }

    #[test]
    fn should_ignore_invalid_values() {
        let history = vec![
            sample_snapshot(20.0, 30.0, Some(80.0)),
            sample_snapshot(150.0, -10.0, Some(120.0)),
        ];

        let statistics = StatisticsService::calculate(&history);

        assert_eq!(statistics.cpu.average, Some(20.0));
        assert_eq!(statistics.cpu.sample_count, 1);

        assert_eq!(statistics.memory.average, Some(30.0));
        assert_eq!(statistics.memory.sample_count, 1);

        assert_eq!(statistics.battery.average, Some(80.0));
        assert_eq!(statistics.battery.sample_count, 1);
    }
}
