//! Sunrise and sunset of the Vedic day of the birth.
//!
//! The Vedic day starts at sunrise. If the birth is before the sunrise of its calendar day,
//! the Vedic day is the one of the sunrise before (JHora then prints the date of that sunrise).
//!
//! JHora's default (`SunriseDefinition=0`): "The center of Sun's disk is truly on the eastern horizon".
//! Measured on 227 generated charts (|latitude| < 60°), from JHora's Janma Ghatis (±0.04 s):
//! - the Sun's TRUE position (no aberration, no light deflection) of date, WITH nutation;
//! - the centre of the disc at true altitude 0 as seen from the observer (topocentric, so with the Sun's parallax);
//! - no refraction, and the observer's altitude above sea has no effect.
//!
//! This is the Swiss Ephemeris rise function with `SEFLG_TRUEPOS`, the disc centre and no refraction, in its
//! "slow method" (the method of JHora's version 2.02). (Without `SEFLG_TRUEPOS` it gives 1.4 s earlier times.)
//! The search itself rounds the moment by up to 0.007 s; JHora's rounding is copied (see [`LAST_INTERVAL`]).

use serde::Serialize;
use swisseph_sys as swe;

use crate::EngineError;
use crate::ephemeris::Swe;

/// Which point of the Sun's disc, and if refraction counts. JHora setting `SunriseDefinition`.
/// Only JHora's default is built now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum SunriseRule {
    /// "The center of Sun's disk is truly on the eastern horizon" (JHora's default, 0).
    CentreTrue,
}

/// The observer: longitude east, latitude north, altitude (m), pressure (mbar), temperature (°C).
#[derive(Debug, Clone, Copy)]
pub struct Observer {
    pub longitude: f64,
    pub latitude: f64,
    pub altitude: f64,
    pub pressure: f64,
    pub temperature: f64,
}

/// The sunrise and sunset of the Vedic day that contains `jd_ut`. UT Julian days.
/// `None` = the Sun does not rise or set on that day (polar day or polar night).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct VedicDay {
    pub sunrise: Option<f64>,
    pub sunset: Option<f64>,
    /// The next sunrise (the end of the Vedic day).
    pub next_sunrise: Option<f64>,
}

/// The last interval of JHora's rise and set search: 2 hours / 2¹⁹, in days (0.0137 s).
///
/// JHora's Swiss Ephemeris (2.02) finds a rise or set like the "slow method" of 2.10: it takes the Sun's altitude
/// every 2 hours from the start moment, then halves the 2-hour interval that has the event, and gives the midpoint
/// of the 20th interval (this one). So the answer can be up to half of it (0.0069 s) from the true moment, and which
/// way it is off depends only on the start moment, modulo this interval. Measured on the 11 sample charts that have a sunrise
/// (Bhava, Hora and Ghati Lagna magnify the sunrise 15–75 times): JHora's sunrise, sunset and next sunrise are
/// reproduced to 0.0003 s when the starts are these:
/// - sunrise: the birth + ½ interval − whole half days (a start of the same class as a moment that the search gave);
/// - sunset: the sunrise that was found;
/// - next sunrise: the birth moment.
///
/// The true moment (Newton iteration) gives the Gulika and the three lagnas 0.1–0.6″ off; this search gives them to 0.01″.
pub const LAST_INTERVAL: f64 = 1.0 / 12.0 / 524_288.0;

/// The first rise or set after `start`, found as JHora's Swiss Ephemeris finds it (see [`LAST_INTERVAL`]).
/// `None` = the event does not happen within about a day (polar day or polar night).
fn event(swe: &Swe<'_>, start: f64, kind: i32, observer: &Observer) -> Result<Option<f64>, EngineError> {
    // The observer's height has no effect in JHora; pressure and temperature have none without refraction.
    let geo = [observer.longitude, observer.latitude, 0.0];
    let rule = swe::SE_BIT_DISC_CENTER | swe::SE_BIT_NO_REFRACTION | swe::SE_BIT_FORCE_SLOW_METHOD;
    swe.rise_trans(start, swe::SE_SUN, kind | rule, swe::SEFLG_TRUEPOS, geo, observer.pressure, observer.temperature)
}

/// Finds the last sunrise at or before `jd_ut`, the sunset after it, and the next sunrise.
pub fn vedic_day(swe: &Swe<'_>, jd_ut: f64, _rule: SunriseRule, observer: &Observer) -> Result<VedicDay, EngineError> {
    // Half a day is a whole number of last intervals, so these starts all give the rounding that JHora gives.
    let shifted = jd_ut + LAST_INTERVAL / 2.0;
    let mut sunrise = event(swe, shifted - 1.0, swe::SE_CALC_RISE, observer)?;
    if let Some(first) = sunrise {
        if first > jd_ut {
            // That sunrise is after the birth. Search again one day earlier.
            sunrise = event(swe, shifted - 2.0, swe::SE_CALC_RISE, observer)?;
        } else if let Some(later) = event(swe, shifted - 0.5, swe::SE_CALC_RISE, observer)?
            && later <= jd_ut
        {
            sunrise = Some(later);
        }
    }
    let Some(rise) = sunrise.filter(|&r| r <= jd_ut) else {
        return Ok(VedicDay { sunrise: None, sunset: None, next_sunrise: None });
    };
    let sunset = event(swe, rise, swe::SE_CALC_SET, observer)?;
    let next_sunrise = event(swe, jd_ut, swe::SE_CALC_RISE, observer)?;
    Ok(VedicDay { sunrise: Some(rise), sunset, next_sunrise })
}
