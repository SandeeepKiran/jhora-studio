//! Sunrise and sunset of the Vedic day of the birth.
//!
//! The Vedic day starts at sunrise. If the birth is before the sunrise of its calendar day,
//! the Vedic day is the one of the sunrise before (JHora then prints the date of that sunrise).
//!
//! JHora's default (`SunriseDefinition=0`): "The center of Sun's disk is truly on the eastern horizon".
//! Measured on 227 generated charts (|latitude| < 60°), from JHora's Janma Ghatis (±0.04 s):
//! - the Sun's TRUE position (no aberration, no light deflection) of date, WITH nutation;
//! - the centre of the disc at true altitude 0 as seen from the observer: the geocentric altitude
//!   minus the Sun's horizontal parallax (8.794″ at 1 AU);
//! - no refraction, and the observer's altitude above sea has no effect.
//!
//! Result: JHora minus engine = −0.002 s on average, largest difference 0.08 s.
//! (The Swiss Ephemeris rise function gives 1.4 s earlier times: it uses the apparent position.)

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

/// The Sun's horizontal parallax at 1 AU, in degrees.
const SOLAR_PARALLAX: f64 = 8.794 / 3600.0;

/// The true altitude (degrees) of the centre of the Sun for the observer.
fn sun_altitude(swe: &Swe<'_>, jd_ut: f64, observer: &Observer) -> Result<f64, EngineError> {
    let flags = swe::SEFLG_SWIEPH | swe::SEFLG_EQUATORIAL | swe::SEFLG_TRUEPOS;
    let sun = swe.calc_ut(jd_ut, swe::SE_SUN, flags)?;
    let hour_angle = (swe.sidereal_time(jd_ut) * 15.0 + observer.longitude - sun.longitude).to_radians();
    let (phi, delta) = (observer.latitude.to_radians(), sun.latitude.to_radians());
    let geocentric = (phi.sin() * delta.sin() + phi.cos() * delta.cos() * hour_angle.cos()).asin().to_degrees();
    Ok(geocentric - SOLAR_PARALLAX / sun.distance * geocentric.to_radians().cos())
}

/// The moment near `estimate` when the true altitude of the Sun's centre is 0. Newton iteration.
fn refine(swe: &Swe<'_>, estimate: f64, observer: &Observer) -> Result<f64, EngineError> {
    let mut t = estimate;
    let step = 1e-5;
    for _ in 0..20 {
        let value = sun_altitude(swe, t, observer)?;
        let slope = (sun_altitude(swe, t + step, observer)? - sun_altitude(swe, t - step, observer)?) / (2.0 * step);
        if slope.abs() < 1e-3 {
            break;
        }
        let next = t - value / slope;
        if (next - t).abs() < 1e-10 {
            return Ok(next);
        }
        t = next;
    }
    Ok(t)
}

/// A first estimate from the Swiss Ephemeris rise function. It also tells if the event happens at all.
fn estimate(swe: &Swe<'_>, start: f64, kind: i32, observer: &Observer) -> Result<Option<f64>, EngineError> {
    let geo = [observer.longitude, observer.latitude, 0.0];
    let rule = swe::SE_BIT_DISC_CENTER | swe::SE_BIT_NO_REFRACTION | swe::SE_BIT_FORCE_SLOW_METHOD;
    swe.rise_trans(start, swe::SE_SUN, kind | rule, swe::SEFLG_TRUEPOS, geo, observer.pressure, observer.temperature)
}

fn event(swe: &Swe<'_>, start: f64, kind: i32, observer: &Observer) -> Result<Option<f64>, EngineError> {
    match estimate(swe, start, kind, observer)? {
        Some(t) => Ok(Some(refine(swe, t, observer)?)),
        None => Ok(None),
    }
}

/// Finds the last sunrise at or before `jd_ut`, the sunset after it, and the next sunrise.
pub fn vedic_day(swe: &Swe<'_>, jd_ut: f64, _rule: SunriseRule, observer: &Observer) -> Result<VedicDay, EngineError> {
    // The sunrise after (birth − 1 day) is the sunrise of the birth day or the day before.
    let mut sunrise = event(swe, jd_ut - 1.0, swe::SE_CALC_RISE, observer)?;
    if let Some(first) = sunrise {
        if first > jd_ut {
            // That sunrise is after the birth. Search again one day earlier.
            sunrise = event(swe, jd_ut - 2.0, swe::SE_CALC_RISE, observer)?;
        } else if let Some(later) = event(swe, first + 0.001, swe::SE_CALC_RISE, observer)?
            && later <= jd_ut
        {
            sunrise = Some(later);
        }
    }
    let Some(rise) = sunrise.filter(|&r| r <= jd_ut) else {
        return Ok(VedicDay { sunrise: None, sunset: None, next_sunrise: None });
    };
    let sunset = event(swe, rise, swe::SE_CALC_SET, observer)?;
    let next_sunrise = event(swe, rise + 0.001, swe::SE_CALC_RISE, observer)?;
    Ok(VedicDay { sunrise: Some(rise), sunset, next_sunrise })
}
