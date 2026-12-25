use crate::models::metrics::CpuMetrics;
use sysinfo::System;

pub fn collect(system: &System) -> CpuMetrics {
    CpuMetrics {
        usage_percent: system.global_cpu_usage(),
        logical_cores: system.cpus().len(),
    }
}
