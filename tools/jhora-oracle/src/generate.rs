//! Generates fake charts from a seed. The same seed always gives the same charts.
//!
//! The mix of cases follows `docs\04-test-plan.md` §3: both hemispheres, east and west, time zones
//! from UTC−12 to UTC+14, high latitudes, Julian-calendar dates and dates before 1 AD.

use jhd::{BirthData, Calendar};
use serde::{Deserialize, Serialize};

use crate::rng::Rng;

/// The version of the generator rules. Change it when a rule changes, so old sets keep their meaning.
pub const GENERATOR_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedChart {
    /// For example `d001-0007`. Also the file name of the chart (`d001-0007.jhd`).
    pub id: String,
    pub data: BirthData,
}

/// One era of the date mix: years `from..=to` with this weight.
struct Era {
    weight: f64,
    from: i32,
    to: i32,
}

/// Weights add up to 1. Most charts are modern, as real charts are. Years before 1 use JHora's numbering
/// (measured: see `docs\02-jhora-facts.md`).
const ERAS: [Era; 6] = [
    Era { weight: 0.55, from: 1900, to: 2050 },
    Era { weight: 0.15, from: 1583, to: 1899 },
    Era { weight: 0.10, from: 2051, to: 2400 },
    Era { weight: 0.10, from: 1, to: 1581 },
    Era { weight: 0.05, from: -3000, to: 0 },
    Era { weight: 0.05, from: 2401, to: 3000 },
];

pub fn generate(seed: u64, count: usize, prefix: &str) -> Vec<GeneratedChart> {
    let mut rng = Rng::new(seed);
    (1..=count)
        .map(|index| {
            let data = one_chart(&mut rng, index);
            GeneratedChart { id: format!("{prefix}-{index:04}"), data }
        })
        .collect()
}

fn one_chart(rng: &mut Rng, index: usize) -> BirthData {
    let era = pick_era(rng);
    let year = rng.range(i64::from(era.from), i64::from(era.to)) as i32;
    let calendar = if year <= 1582 { Calendar::Julian } else { Calendar::Gregorian };
    let month = rng.range(1, 12) as u32;
    let day = rng.range(1, i64::from(days_in_month(year, month, calendar))) as u32;
    // Avoid the 10 days that the Gregorian reform removed, and the reform month itself.
    let (month, day) = if year == 1582 && month >= 10 { (9, day.min(30)) } else { (month, day) };

    let time_seconds = rng.range(0, 86_399);
    let latitude_seconds = match rng.unit() {
        u if u < 0.80 => rng.range(-60 * 3600, 60 * 3600),
        u if u < 0.95 => {
            let value = rng.range(60 * 3600, 66 * 3600);
            with_random_sign(rng, value)
        }
        _ => {
            let value = rng.range(66 * 3600, 72 * 3600);
            with_random_sign(rng, value)
        }
    };
    let longitude_seconds = rng.range(-180 * 3600, 180 * 3600 - 1);
    let longitude = longitude_seconds as f64 / 3600.0;

    let base_zone = (longitude / 15.0).round();
    let offset_minutes = match rng.unit() {
        u if u < 0.60 => 0,
        u if u < 0.75 => if rng.chance(0.5) { 30 } else { -30 },
        u if u < 0.90 => if rng.chance(0.5) { 60 } else { -60 },
        _ => rng.range(-4, 4) * 15,
    };
    let zone_minutes = (base_zone as i64 * 60 + offset_minutes).clamp(-12 * 60, 14 * 60);

    let altitude = if rng.chance(0.7) { 0 } else { rng.range(0, 4000) };

    let mut data = BirthData::new(year, month, day, time_seconds as f64 / 3600.0);
    data.calendar = calendar;
    data.zone_hours_east = zone_minutes as f64 / 60.0;
    data.longitude_east = longitude;
    data.latitude_north = latitude_seconds as f64 / 3600.0;
    data.altitude_m = altitude as f64;
    data.city = format!("TestCity{index:04}");
    data.country = "TestLand".into();
    data
}

fn pick_era(rng: &mut Rng) -> &'static Era {
    let mut roll = rng.unit();
    for era in &ERAS {
        if roll < era.weight {
            return era;
        }
        roll -= era.weight;
    }
    &ERAS[0]
}

fn with_random_sign(rng: &mut Rng, value: i64) -> i64 {
    if rng.chance(0.5) { value } else { -value }
}

/// Days in a month. Julian calendar: every 4th year is a leap year (also before 1 AD, in astronomical numbering).
pub fn days_in_month(year: i32, month: u32, calendar: Calendar) -> u32 {
    let leap = match calendar {
        Calendar::Julian => year.rem_euclid(4) == 0,
        Calendar::Gregorian => (year.rem_euclid(4) == 0 && year.rem_euclid(100) != 0) || year.rem_euclid(400) == 0,
    };
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if leap => 29,
        _ => 28,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_charts() {
        let a = generate(7, 50, "t");
        let b = generate(7, 50, "t");
        let text_a: Vec<String> = a.iter().map(|c| jhd::write(&c.data)).collect();
        let text_b: Vec<String> = b.iter().map(|c| jhd::write(&c.data)).collect();
        assert_eq!(text_a, text_b);
    }

    #[test]
    fn every_chart_is_a_valid_jhd() {
        for chart in generate(11, 500, "t") {
            let text = jhd::write(&chart.data);
            let back = jhd::parse(&text).unwrap();
            assert_eq!(jhd::write(&back), text, "chart {}", chart.id);
            assert!(chart.data.day <= days_in_month(chart.data.year, chart.data.month, chart.data.calendar));
            assert!((-12.0..=14.0).contains(&chart.data.zone_hours_east));
            assert!(chart.data.latitude_north.abs() <= 72.0);
        }
    }
}
