use crate::models::metrics::MemoryMetrics;
use sysinfo::System;

fn collect_usage_percent(used_bytes: u64, total_bytes: u64) -> f32 {
    if total_bytes == 0 {
        0.0
    } else {
        (used_bytes as f64 / total_bytes as f64 * 100.0) as f32
    }
}

pub fn collect(system: &System) -> MemoryMetrics {
    let total_bytes = system.total_memory();
    let used_bytes = system.used_memory();

    let usage_percent = collect_usage_percent(used_bytes, total_bytes);

    MemoryMetrics {
        total_bytes,
        used_bytes,
        usage_percent,
    }
}

#[cfg(test)]
mod tests {
    use super::collect_usage_percent;

    #[test]
    fn calculates_memory_usage_correctly() {
        let result = collect_usage_percent(32, 100);
        assert!((result - 32.0).abs() < f32::EPSILON);
    }

    #[test]
    fn handles_zero_total_memory() {
        assert_eq!(collect_usage_percent(0, 0), 0.0);
    }
}
