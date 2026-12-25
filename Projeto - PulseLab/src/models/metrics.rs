#[derive(Debug, Clone, Copy, Default)]
pub struct CpuMetrics {
    pub usage_percent: f32,
    pub logical_cores: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub usage_percent: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BatteryState {
    Charging,
    Discharging,
    Full,
    Empty,
    Paused,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BatteryMetrics {
    pub percentage: Option<f32>,
    pub state: BatteryState,

    pub energy_wh: Option<f32>,
    pub energy_full_wh: Option<f32>,
    pub energy_full_design_wh: Option<f32>,

    pub power_w: Option<f32>,

    pub time_to_empty_secs: Option<u64>,
    pub time_to_full_secs: Option<u64>,

    pub health_percent: Option<f32>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemSnapshot {
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub battery: Option<BatteryMetrics>,
}
