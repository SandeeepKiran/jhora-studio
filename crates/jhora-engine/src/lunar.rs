//! The lunar year and month of the birth (amanta: a month runs from one new moon to the next).
//!
//! Rules:
//! - The month takes its name from the sidereal sign of the Sun at the new moon that starts it:
//!   Sun in Pisces → Chaitra, Aries → Vaisakha, and so on.
//! - If the Sun stays in one sign for the whole month (no sankranti), the month is "Adhika" (extra),
//!   and the month after it, with the same name, is "Nija".
//! - The year is the one in which the lunar year (Chaitra) began. Its name is from the 60-year cycle:
//!   index = (year − 1987) mod 60. Measured: 1989 → Sukla, −101 → Pramathi, −1 → Siddarthi.

use serde::Serialize;
use swisseph_sys as swe;

use crate::EngineError;
use crate::chart::{Ayanamsa, sidereal_planet};
use crate::ephemeris::Swe;
use crate::zodiac::sign_of;

pub const MONTH_NAMES: [&str; 12] = [
    "Chaitra", "Vaisakha", "Jyeshtha", "Ashadha", "Sravana", "Bhadrapada", "Aswayuja", "Karthika", "Margasira", "Pushya",
    "Magha", "Phalguna",
];

/// The 60 years of the cycle, as JHora spells them. Index 0 = Prabhava (1987–88).
pub const YEAR_NAMES: [&str; 60] = [
    "Prabhava", "Vibhava", "Sukla", "Pramoda", "Prajapati", "Angirasa", "Sreemukha", "Bhava", "Yuva", "Dhaata",
    "Isvara", "Bahu-dhanya", "Pramathi", "Vikrama", "Vrisha", "Chitrabhanu", "Subhanu", "Tarana", "Parthiva", "Vyaya",
    "Sarva-jit", "Sarva-dhari", "Virodhi", "Vikriti", "Khara", "Nandana", "Vijaya", "Jaya", "Manmatha", "Durmukha",
    "Hemalamba", "Vilamba", "Vikari", "Sharvari", "Plava", "Shubha-krit", "Shobhana", "Krodhi", "Viswa-vasu",
    "Parabhava", "Plavanga", "Keelaka", "Saumya", "Sadharana", "Virodha-krit", "Paridhavi", "Pramadi", "Ananda",
    "Rakshasa", "Nala", "Pingala", "Kaala-yukta", "Siddarthi", "Raudra", "Durmati", "Dundubhi", "Rudhirodgaari",
    "Raktaaksha", "Krodhana", "Kshaya",
];

const SYNODIC_MONTH: f64 = 29.530_588;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LunarMonth {
    /// 0 = Chaitra.
    pub month: usize,
    pub adhika: bool,
    pub nija: bool,
    /// The calendar year in which this lunar year (Chaitra) began.
    pub year: i32,
    /// Index into [`YEAR_NAMES`].
    pub year_index: usize,
    /// UT Julian day of the new moon that starts the month.
    pub start: f64,
}

impl LunarMonth {
    /// For example `Sukla - Pushya` or `Vibhava - Nija Sravana`.
    pub fn text(&self) -> String {
        let prefix = if self.adhika {
            "Adhika "
        } else if self.nija {
            "Nija "
        } else {
            ""
        };
        format!("{} - {prefix}{}", YEAR_NAMES[self.year_index], MONTH_NAMES[self.month])
    }
}

/// The angle Moon − Sun in degrees, from −180 to 180, and its speed in degrees per day.
fn elongation(swe: &Swe<'_>, jd_ut: f64) -> Result<(f64, f64), EngineError> {
    let flags = swe::SEFLG_SWIEPH | swe::SEFLG_TRUEPOS | swe::SEFLG_NONUT | swe::SEFLG_SPEED;
    let moon = swe.calc_ut(jd_ut, swe::SE_MOON, flags)?;
    let sun = swe.calc_ut(jd_ut, swe::SE_SUN, flags)?;
    let angle = (moon.longitude - sun.longitude + 540.0).rem_euclid(360.0) - 180.0;
    Ok((angle, moon.longitude_speed - sun.longitude_speed))
}

/// The new moon nearest to `estimate` (Newton iteration on Moon − Sun = 0).
fn new_moon_near(swe: &Swe<'_>, estimate: f64) -> Result<f64, EngineError> {
    let mut t = estimate;
    for _ in 0..30 {
        let (angle, speed) = elongation(swe, t)?;
        let step = angle / speed;
        t -= step;
        if step.abs() < 1e-9 {
            break;
        }
    }
    Ok(t)
}

/// The last new moon at or before `jd_ut`.
fn new_moon_before(swe: &Swe<'_>, jd_ut: f64) -> Result<f64, EngineError> {
    let (angle, _) = elongation(swe, jd_ut)?;
    let since = (angle.rem_euclid(360.0)) / 360.0 * SYNODIC_MONTH;
    let mut found = new_moon_near(swe, jd_ut - since)?;
    if found > jd_ut {
        found = new_moon_near(swe, found - SYNODIC_MONTH)?;
    }
    Ok(found)
}

fn sun_sign(swe: &Swe<'_>, jd_ut: f64, ayanamsa: Ayanamsa) -> Result<usize, EngineError> {
    Ok(sign_of(sidereal_planet(swe, jd_ut, swe::SE_SUN, ayanamsa)?))
}

pub fn calculate(swe: &Swe<'_>, jd_ut: f64, ayanamsa: Ayanamsa, gregorian: bool) -> Result<LunarMonth, EngineError> {
    let start = new_moon_before(swe, jd_ut)?;
    let next = new_moon_near(swe, start + SYNODIC_MONTH)?;
    let previous = new_moon_near(swe, start - SYNODIC_MONTH)?;
    let sign_at_start = sun_sign(swe, start, ayanamsa)?;
    let sign_at_next = sun_sign(swe, next, ayanamsa)?;
    let sign_at_previous = sun_sign(swe, previous, ayanamsa)?;
    let adhika = sign_at_start == sign_at_next;
    let nija = !adhika && sign_at_previous == sign_at_start;
    let month = (sign_at_start + 1) % 12;

    // The start of this lunar year: about `month` months before this month (one more after an adhika Chaitra … does not
    // change the calendar year, because Chaitra starts in March or April).
    let chaitra = start - month as f64 * SYNODIC_MONTH + 15.0;
    let (year, _, _, _) = swe.revjul(chaitra, gregorian);
    let year_index = (year - 1987).rem_euclid(60) as usize;
    Ok(LunarMonth { month, adhika, nija, year, year_index, start })
}
