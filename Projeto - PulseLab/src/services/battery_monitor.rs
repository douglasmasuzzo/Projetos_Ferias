use std::time::{Duration, Instant};

use crate::{collectors::battery::BatteryCollector, models::metrics::BatteryMetrics};

const INTERVAL: Duration = Duration::from_secs(10);

#[derive(Debug, Clone)]
pub enum BatteryStatus {
    Checking,
    Available,
    NotPresent,
    Unavailable(String),
}

pub struct BatteryMonitor {
    collector: Option<BatteryCollector>,
    next_check: Option<Instant>,
    pub metrics: Option<BatteryMetrics>,
    pub status: BatteryStatus,
    pub sampled_at: Option<Instant>,
}

impl BatteryMonitor {
    pub fn new() -> Self {
        Self {
            collector: None,
            next_check: None,
            metrics: None,
            status: BatteryStatus::Checking,
            sampled_at: None,
        }
    }

    // A primeira coleta é imediata. As seguintes não consultam o
    // hardware antes do intervalo de 10 s, mesmo se a UI repintar.
    pub fn refresh_if_due(&mut self) {
        if !is_due(self.next_check, Instant::now()) {
            return;
        }

        match self.read() {
            Ok(Some(metrics)) => {
                self.metrics = Some(metrics);
                self.status = BatteryStatus::Available;
                self.sampled_at = Some(Instant::now());
            }
            Ok(None) => {
                self.metrics = None;
                self.status = BatteryStatus::NotPresent;
                self.sampled_at = None;
            }
            Err(error) => {
                // Não apresente uma medida antiga como se fosse atual.
                // A próxima tentativa redescobre o dispositivo.
                self.collector = None;
                self.metrics = None;
                self.status = BatteryStatus::Unavailable(error.to_string());
                self.sampled_at = None;
            }
        }

        self.next_check = Some(Instant::now() + INTERVAL);
    }

    fn read(&mut self) -> Result<Option<BatteryMetrics>, starship_battery::Error> {
        if self.collector.is_none() {
            self.collector = BatteryCollector::new()?;
        }

        match self.collector.as_mut() {
            Some(collector) => collector.collect().map(Some),
            None => Ok(None),
        }
    }
}

fn is_due(next: Option<Instant>, now: Instant) -> bool {
    next.is_none_or(|scheduled| now >= scheduled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_read_is_immediate() {
        assert!(is_due(None, Instant::now()));
    }

    #[test]
    fn subsequent_reads_respect_interval() {
        let now = Instant::now();
        let next = Some(now + INTERVAL);
        assert!(!is_due(next, now + Duration::from_secs(9)));
        assert!(is_due(next, now + Duration::from_secs(10)));
        assert!(is_due(next, now + Duration::from_secs(11)));
    }
}
