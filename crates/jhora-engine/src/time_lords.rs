//! The lords of the time units of the birth moment: hora, mahakala hora and kaala.
//!
//! Rules measured on 294 generated charts (each rule: 294 of 294 correct):
//! - Hora: 24 equal horas from sunrise to the next sunrise (JHora: "hora is 1/24th of sunrise-to-sunrise day").
//!   Lords in the Chaldean order (Saturn, Jupiter, Mars, Sun, Venus, Mercury, Moon), from the lord of the weekday.
//! - Mahakala hora: horas of exactly 1 hour from 6 am local mean time. Lords as above, from the lord of the
//!   weekday of that 6 am day.
//! - Kaala: the day (sunrise to sunset) and the night (sunset to next sunrise) are each cut into 8 equal parts.
//!   Lords run in the cycle Sun, Mars, Jupiter, Mercury, Venus, Saturn, Moon, Rahu. The first part of the day
//!   has the lord of the weekday; the first part of the night has the lord 4 places later in the cycle.
//!
//! Not built yet (rule not found, see `docs\02-jhora-facts.md`): the "5 min sign" of the horas, and the
//! "Mahakala" lord of the kaala line.

use serde::Serialize;

use crate::chart::Chart;
use crate::panchanga::WEEKDAYS;

const CHALDEAN: [&str; 7] = ["Saturn", "Jupiter", "Mars", "Sun", "Venus", "Mercury", "Moon"];
const KAALA_CYCLE: [&str; 8] = ["Sun", "Mars", "Jupiter", "Mercury", "Venus", "Saturn", "Moon", "Rahu"];
const WEEKDAY_LORDS: [&str; 7] = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TimeLords {
    pub hora: &'static str,
    pub mahakala_hora: &'static str,
    pub kaala: &'static str,
}

fn position(list: &[&str], name: &str) -> usize {
    list.iter().position(|item| *item == name).expect("every weekday lord is in the list")
}

/// `None` if the Vedic day has no sunrise or sunset (polar day or night).
pub fn calculate(chart: &Chart, weekday: usize) -> Option<TimeLords> {
    let day = &chart.vedic_day;
    let (rise, set, next) = (day.sunrise?, day.sunset?, day.next_sunrise?);
    let t = chart.jd_ut;
    debug_assert!(weekday < WEEKDAYS.len());

    let hora_index = (24.0 * (t - rise) / (next - rise)).floor() as usize;
    let hora = CHALDEAN[(position(&CHALDEAN, WEEKDAY_LORDS[weekday]) + hora_index) % 7];

    // Local mean time: UT plus the longitude in hours. The mahakala day starts at 6 am of it.
    let lmt = t + chart.birth.longitude_east / 360.0;
    let since_six = lmt + 0.5 - 0.25;
    let six_am_day = since_six.floor();
    let six_am_weekday = ((six_am_day as i64) + 1).rem_euclid(7) as usize;
    let mahakala_index = ((since_six - six_am_day) * 24.0).floor() as usize;
    let mahakala_hora = CHALDEAN[(position(&CHALDEAN, WEEKDAY_LORDS[six_am_weekday]) + mahakala_index) % 7];

    let (night_offset, part) = if t < set { (0, (t - rise) / (set - rise)) } else { (4, (t - set) / (next - set)) };
    let kaala_index = (part * 8.0).floor() as usize;
    let kaala = KAALA_CYCLE[(position(&KAALA_CYCLE, WEEKDAY_LORDS[weekday]) + night_offset + kaala_index) % 8];

    Some(TimeLords { hora, mahakala_hora, kaala })
}
