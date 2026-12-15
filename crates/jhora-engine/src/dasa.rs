//! Vimsottari dasa (120 years), started from the Moon, with JHora's default year:
//! "Using true sidereal solar years". A year = the time in which JHora's sidereal Sun moves 360°.
//! So a period of `y` years ends when the Sun has moved `y × 360°` since the period started.
//!
//! The balance at birth: the part of the Moon's nakshatra that the Moon has passed is the part of the
//! first maha dasa that has passed.

use serde::Serialize;
use swisseph_sys as swe;

use crate::EngineError;
use crate::chart::{Ayanamsa, BodyId, Chart, LocalMoment, sidereal_planet};
use crate::ephemeris::Swe;
use crate::zodiac::NAKSHATRA_SPAN;

/// The lords in order, from the lord of Aswini, with their years. Names as JHora's export writes them.
pub const VIMSOTTARI: [(&str, f64); 9] = [
    ("Ket", 7.0),
    ("Ven", 20.0),
    ("Sun", 6.0),
    ("Moon", 10.0),
    ("Mars", 7.0),
    ("Rah", 18.0),
    ("Jup", 16.0),
    ("Sat", 19.0),
    ("Merc", 17.0),
];

const TOTAL_YEARS: f64 = 120.0;
/// The mean speed of the Sun, degrees per day. Only for first estimates.
pub(crate) const SUN_SPEED: f64 = 0.985_6;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Period {
    /// Index into [`VIMSOTTARI`].
    pub lord: usize,
    /// UT Julian day of the start.
    pub start: f64,
    pub start_local: LocalMoment,
    pub end: f64,
    pub end_local: LocalMoment,
    /// The next level (antardasas of a maha dasa). Empty for the lowest level that was calculated.
    pub sub_periods: Vec<Period>,
}

/// The moment when the Sun has moved `degrees` (can be negative or more than 360) from where it was at `from`.
pub(crate) fn sun_moved(swe: &Swe<'_>, from: f64, sun_at_from: f64, degrees: f64, ayanamsa: Ayanamsa) -> Result<f64, EngineError> {
    let target = (sun_at_from + degrees).rem_euclid(360.0);
    let mut t = from + degrees / SUN_SPEED;
    for _ in 0..30 {
        let sun = sidereal_planet(swe, t, swe::SE_SUN, ayanamsa)?;
        let gap = (target - sun + 540.0).rem_euclid(360.0) - 180.0;
        let step = gap / SUN_SPEED;
        t += step;
        if step.abs() < 1e-9 {
            break;
        }
    }
    Ok(t)
}

pub(crate) fn local(swe: &Swe<'_>, jd_ut: f64, chart: &Chart) -> LocalMoment {
    let gregorian = chart.birth.calendar == jhd::Calendar::Gregorian;
    let (year, month, day, hours) = swe.revjul(jd_ut + chart.birth.zone_hours_east / 24.0, gregorian);
    LocalMoment { year, month, day, hours }
}

/// The date as JHora's dasa tables print it, for example `1983-02-05`.
pub fn date_text(moment: &LocalMoment) -> String {
    format!("{}-{:02}-{:02}", moment.year, moment.month, moment.day)
}

/// [`vimsottari`] with its own lock of the library.
pub fn vimsottari_of(ephemeris: &crate::ephemeris::Ephemeris, chart: &Chart) -> Result<Vec<Period>, EngineError> {
    let swe = ephemeris.lock()?;
    vimsottari(&swe, chart)
}

/// The 9 maha dasas from the one that runs at birth, each with its 9 antardasas.
pub fn vimsottari(swe: &Swe<'_>, chart: &Chart) -> Result<Vec<Period>, EngineError> {
    let ayanamsa = chart.settings.ayanamsa;
    let moon = chart.body(BodyId::Moon).longitude;
    let nakshatra = (moon / NAKSHATRA_SPAN).floor() as usize;
    let passed = (moon / NAKSHATRA_SPAN).fract();
    let first = nakshatra % 9;
    let birth = chart.jd_ut;
    let sun_at_birth = sidereal_planet(swe, birth, swe::SE_SUN, ayanamsa)?;

    // Years from birth to the start of each maha dasa (the first one is negative).
    let mut years_from_birth = -passed * VIMSOTTARI[first].1;
    let mut periods = Vec::with_capacity(9);
    let moment = |years: f64| sun_moved(swe, birth, sun_at_birth, years * 360.0, ayanamsa);
    let mut start = moment(years_from_birth)?;
    for step in 0..9 {
        let lord = (first + step) % 9;
        let md_years = VIMSOTTARI[lord].1;
        let end = moment(years_from_birth + md_years)?;
        let mut sub_periods = Vec::with_capacity(9);
        let mut sub_years = years_from_birth;
        let mut sub_start = start;
        for sub_step in 0..9 {
            let sub_lord = (lord + sub_step) % 9;
            sub_years += md_years * VIMSOTTARI[sub_lord].1 / TOTAL_YEARS;
            let sub_end = if sub_step == 8 { end } else { moment(sub_years)? };
            sub_periods.push(Period {
                lord: sub_lord,
                start: sub_start,
                start_local: local(swe, sub_start, chart),
                end: sub_end,
                end_local: local(swe, sub_end, chart),
                sub_periods: Vec::new(),
            });
            sub_start = sub_end;
        }
        periods.push(Period { lord, start, start_local: local(swe, start, chart), end, end_local: local(swe, end, chart), sub_periods });
        years_from_birth += md_years;
        start = end;
    }
    Ok(periods)
}
