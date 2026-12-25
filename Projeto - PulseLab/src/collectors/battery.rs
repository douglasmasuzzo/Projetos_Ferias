use starship_battery::{
    Battery, Manager, State,
    units::{energy::watt_hour, power::watt, ratio::percent, time::second},
};

use crate::models::metrics::{BatteryMetrics, BatteryState};

pub struct BatteryCollector {
    manager: Manager,
    battery: Battery,
}

impl BatteryCollector {
    pub fn new() -> Result<Option<Self>, starship_battery::Error> {
        let manager = Manager::new()?;

        let mut batteries = manager.batteries()?;

        let battery = match batteries.next() {
            Some(result) => result?,
            None => return Ok(None),
        };

        Ok(Some(Self { manager, battery }))
    }

    pub fn collect(&mut self) -> Result<BatteryMetrics, starship_battery::Error> {
        self.manager.refresh(&mut self.battery)?;

        let percentage = valid_percent(self.battery.state_of_charge().get::<percent>());

        let health_percent = valid_percent(self.battery.state_of_health().get::<percent>());

        let energy_wh = positive(self.battery.energy().get::<watt_hour>());

        let energy_full_wh = positive(self.battery.energy_full().get::<watt_hour>());

        let energy_full_design_wh = positive(self.battery.energy_full_design().get::<watt_hour>());

        let power_w = positive(self.battery.energy_rate().get::<watt>());

        let time_to_empty_secs = to_seconds(self.battery.time_to_empty());

        let time_to_full_secs = to_seconds(self.battery.time_to_full());

        Ok(BatteryMetrics {
            percentage,
            state: map_state(self.battery.state()),
            energy_wh,
            energy_full_wh,
            energy_full_design_wh,
            power_w,
            time_to_empty_secs,
            time_to_full_secs,
            health_percent,
        })
    }
}

fn map_state(state: State) -> BatteryState {
    match state {
        State::Charging => BatteryState::Charging,
        State::Discharging => BatteryState::Discharging,
        State::Full => BatteryState::Full,
        State::Empty => BatteryState::Empty,
        State::Paused => BatteryState::Paused,
        State::Unknown => BatteryState::Unknown,
    }
}

fn valid_percent(value: f32) -> Option<f32> {
    if value.is_finite() && (0.0..=100.0).contains(&value) {
        Some(value)
    } else {
        None
    }
}

fn positive(value: f32) -> Option<f32> {
    if value.is_finite() && value > 0.0 {
        Some(value)
    } else {
        None
    }
}

fn to_seconds(value: Option<starship_battery::units::Time>) -> Option<u64> {
    value.and_then(|time| {
        let seconds = time.get::<second>();

        if seconds.is_finite() && seconds >= 0.0 {
            Some(seconds.round() as u64)
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_charging_state() {
        assert_eq!(map_state(State::Charging), BatteryState::Charging);
    }

    #[test]
    fn rejects_invalid_percentage() {
        assert_eq!(valid_percent(120.0), None);
        assert_eq!(valid_percent(f32::NAN), None);
    }

    #[test]
    fn accepts_valid_percentage() {
        assert_eq!(valid_percent(80.0), Some(80.0));
    }
}
