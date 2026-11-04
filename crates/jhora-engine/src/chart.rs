//! The natal chart: time, ayanamsa, planets, nodes and Lagna.
//!
//! Rules measured against JHora 8.0 (clean default settings). Details: `docs\02-jhora-facts.md`.
//! - Planets: Swiss Ephemeris TRUE (geometric) positions, mean equinox of date (no nutation),
//!   minus the ayanamsa at the birth moment in TT. Why: JHora's setting `TruePositions=1`.
//! - Ayanamsa (default "True Lahiri/Chitrapaksha"): the true position of Spica, no nutation, minus 180°.
//! - ⚠️ The ayanamsa that JHora PRINTS, and the one that it takes away from the Lagna, is calculated
//!   with the UT moment used as if it were TT (ΔT is not added). Measured: in a chart of 2378 BC
//!   (ΔT ≈ 15.7 h) both are 0.09″ smaller than the planets' ayanamsa.
//! - Lagna: the ascendant of date (with nutation), minus the printed ayanamsa.
//! - Rahu: the mean node (`TrueNodes=0`), no nutation. Ketu = Rahu + 180°.

use jhd::{BirthData, Calendar};
use serde::Serialize;
use swisseph_sys as swe;

use crate::EngineError;
use crate::ephemeris::{Ephemeris, Swe};
use crate::sun::{Observer, SunriseRule, VedicDay, vedic_day};
use crate::zodiac::normalize;

/// The calculation settings. `Settings::default()` = JHora 8.0's default settings.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Settings {
    pub ayanamsa: Ayanamsa,
    pub nodes: Nodes,
    pub sunrise: SunriseRule,
}

impl Default for Settings {
    fn default() -> Self {
        Self { ayanamsa: Ayanamsa::TrueChitrapaksha, nodes: Nodes::Mean, sunrise: SunriseRule::CentreTrue }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Ayanamsa {
    /// JHora: "True Lahiri/Chitrapaksha (Spica in the middle of Chitra always)". JHora's default.
    TrueChitrapaksha,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Nodes {
    /// JHora's default (`TrueNodes=0`).
    Mean,
    True,
}

/// The bodies in the order of JHora's body table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum BodyId {
    Lagna,
    Sun,
    Moon,
    Mars,
    Mercury,
    Jupiter,
    Venus,
    Saturn,
    Rahu,
    Ketu,
}

impl BodyId {
    pub const TABLE_ORDER: [BodyId; 10] = [
        BodyId::Lagna,
        BodyId::Sun,
        BodyId::Moon,
        BodyId::Mars,
        BodyId::Mercury,
        BodyId::Jupiter,
        BodyId::Venus,
        BodyId::Saturn,
        BodyId::Rahu,
        BodyId::Ketu,
    ];

    /// The name in JHora's body table.
    pub fn name(self) -> &'static str {
        match self {
            BodyId::Lagna => "Lagna",
            BodyId::Sun => "Sun",
            BodyId::Moon => "Moon",
            BodyId::Mars => "Mars",
            BodyId::Mercury => "Mercury",
            BodyId::Jupiter => "Jupiter",
            BodyId::Venus => "Venus",
            BodyId::Saturn => "Saturn",
            BodyId::Rahu => "Rahu",
            BodyId::Ketu => "Ketu",
        }
    }

    fn swiss_id(self) -> Option<i32> {
        match self {
            BodyId::Sun => Some(swe::SE_SUN),
            BodyId::Moon => Some(swe::SE_MOON),
            BodyId::Mars => Some(swe::SE_MARS),
            BodyId::Mercury => Some(swe::SE_MERCURY),
            BodyId::Jupiter => Some(swe::SE_JUPITER),
            BodyId::Venus => Some(swe::SE_VENUS),
            BodyId::Saturn => Some(swe::SE_SATURN),
            BodyId::Lagna | BodyId::Rahu | BodyId::Ketu => None,
        }
    }
}

/// The 8 chara karakas, from the highest degree in the sign to the lowest.
pub const KARAKAS: [&str; 8] = ["AK", "AmK", "BK", "MK", "PiK", "PK", "GK", "DK"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Body {
    pub id: BodyId,
    /// Sidereal longitude in degrees, `[0, 360)`.
    pub longitude: f64,
    /// Degrees per day (tropical). Negative = retrograde.
    pub speed: f64,
    /// JHora marks a planet "(R)" when it moves backwards. JHora never marks Rahu and Ketu.
    pub retrograde: bool,
    /// The chara karaka (8-karaka scheme), for example "AK".
    pub karaka: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Chart {
    pub birth: BirthData,
    pub settings: Settings,
    /// Julian day (UT) of the birth moment.
    pub jd_ut: f64,
    /// The ayanamsa that JHora prints and takes away from the Lagna (see the notes at the top of this file).
    pub ayanamsa: f64,
    /// The ayanamsa that JHora takes away from the planets and nodes.
    pub planet_ayanamsa: f64,
    /// Local apparent sidereal time, in hours.
    pub sidereal_time: f64,
    /// In JHora's table order.
    pub bodies: Vec<Body>,
    pub vedic_day: VedicDay,
    /// Sunrise and sunset as local date and time, in the calendar of the chart.
    /// ⚠️ If the Sun does not rise (polar night), JHora uses Julian day 0 (24 November 4714 BC at 12:00 UT).
    pub sunrise_local: LocalMoment,
    pub sunset_local: LocalMoment,
    /// Ghatis (1/60 of a day) from sunrise to birth.
    pub janma_ghatis: f64,
    pub lunar_month: crate::lunar::LunarMonth,
    /// JHora's sidereal Sun at the sunrise of the Vedic day. `None` if there is no sunrise.
    pub sun_at_sunrise: Option<f64>,
    /// Upagrahas that rise at a part of the day or night: (JHora's name, sidereal longitude).
    pub time_upagrahas: Vec<(&'static str, f64)>,
}

/// The day (sunrise to sunset) and the night (sunset to next sunrise) have 8 equal parts each.
/// Parts of the day: lords from the weekday lord in weekday order (Sun, Moon, Mars, Mercury, Jupiter, Venus,
/// Saturn); the 8th part has no lord. Parts of the night: the same, from the 5th lord from the weekday lord.
fn planet_part(day: &VedicDay, jd_ut: f64, weekday: usize, planet: usize) -> Option<(f64, f64)> {
    let (rise, set, next) = (day.sunrise?, day.sunset?, day.next_sunrise?);
    let (start, end, first_lord) = if jd_ut < set { (rise, set, weekday) } else { (set, next, (weekday + 4) % 7) };
    let part_index = (planet + 7 - first_lord) % 7;
    let length = (end - start) / 8.0;
    let part_start = start + part_index as f64 * length;
    Some((part_start, part_start + length))
}

/// Gulika and Maandi: the Lagna at the start (Gulika) and at the middle (Maandi) of Saturn's part.
/// Measured: the sign is right in 294 of 294 charts. (Kaala, Mrityu, Artha Prahara and Yama Ghantaka do not
/// follow this rule for their planets; they are not built yet.)
fn time_upagrahas(swe: &Swe<'_>, chart_day: &VedicDay, jd_ut: f64, birth: &BirthData, ayanamsa: Ayanamsa) -> Result<Vec<(&'static str, f64)>, EngineError> {
    const SATURN: usize = 6;
    let Some(rise) = chart_day.sunrise else { return Ok(Vec::new()) };
    let weekday = ((rise + birth.zone_hours_east / 24.0 + 0.5).floor() as i64 + 1).rem_euclid(7) as usize;
    let Some((start, end)) = planet_part(chart_day, jd_ut, weekday, SATURN) else { return Ok(Vec::new()) };
    let lagna_at = |moment: f64| sidereal_lagna(swe, moment, birth.latitude_north, birth.longitude_east, ayanamsa);
    Ok(vec![("Maandi", lagna_at((start + end) / 2.0)?), ("Gulika", lagna_at(start)?)])
}

/// A local date and time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LocalMoment {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hours: f64,
}

fn local_moment(swe: &Swe<'_>, jd_ut: f64, birth: &BirthData) -> LocalMoment {
    let (year, month, day, hours) = swe.revjul(jd_ut + birth.zone_hours_east / 24.0, birth.calendar == Calendar::Gregorian);
    LocalMoment { year, month, day, hours }
}

impl Chart {
    pub fn body(&self, id: BodyId) -> &Body {
        self.bodies.iter().find(|b| b.id == id).expect("every chart has every body of BodyId::TABLE_ORDER")
    }
}

/// Swiss Ephemeris flags for JHora's planet positions.
const PLANET_FLAGS: i32 = swe::SEFLG_SWIEPH | swe::SEFLG_TRUEPOS | swe::SEFLG_NONUT | swe::SEFLG_SPEED;

/// The Julian day (UT) of the birth moment. The date is in the calendar of the chart file.
pub fn birth_jd_ut(swe: &Swe<'_>, birth: &BirthData) -> f64 {
    let gregorian = birth.calendar == Calendar::Gregorian;
    swe.julday(birth.year, birth.month, birth.day, birth.time_hours, gregorian) - birth.zone_hours_east / 24.0
}

/// JHora's sidereal Lagna at a UT Julian day (see the notes at the top of this file).
pub fn sidereal_lagna(swe: &Swe<'_>, jd_ut: f64, latitude: f64, longitude: f64, kind: Ayanamsa) -> Result<f64, EngineError> {
    let (_, angles) = swe.houses(jd_ut, swe::SEFLG_SWIEPH, latitude, longitude, b'E');
    Ok(normalize(angles[0] - ayanamsa_at_tt(swe, jd_ut, kind)?))
}

/// JHora's sidereal longitude of a planet at a UT Julian day.
pub fn sidereal_planet(swe: &Swe<'_>, jd_ut: f64, swiss_body: i32, kind: Ayanamsa) -> Result<f64, EngineError> {
    let position = swe.calc_ut(jd_ut, swiss_body, PLANET_FLAGS)?;
    Ok(normalize(position.longitude - ayanamsa_at_tt(swe, jd_ut + swe.delta_t(jd_ut), kind)?))
}

/// The ayanamsa at a TT Julian day.
pub fn ayanamsa_at_tt(swe: &Swe<'_>, jd_tt: f64, kind: Ayanamsa) -> Result<f64, EngineError> {
    match kind {
        Ayanamsa::TrueChitrapaksha => {
            let flags = swe::SEFLG_SWIEPH | swe::SEFLG_TRUEPOS | swe::SEFLG_NONUT;
            // JHora's Spica data (2006 catalogue), from the star file of the ephemeris folder.
            let spica = swe.fixed_star_tt("JhoraSpica", jd_tt, flags)?;
            Ok(spica.longitude - 180.0)
        }
    }
}

/// Calculates the chart.
pub fn calculate(ephemeris: &Ephemeris, birth: &BirthData, settings: &Settings) -> Result<Chart, EngineError> {
    if birth.layout == jhd::Layout::Legacy {
        return Err(EngineError::Input("this chart file uses an old layout that is not supported yet".into()));
    }
    let swe = ephemeris.lock()?;
    let jd_ut = birth_jd_ut(&swe, birth);
    let ayanamsa = ayanamsa_at_tt(&swe, jd_ut, settings.ayanamsa)?;
    let planet_ayanamsa = ayanamsa_at_tt(&swe, jd_ut + swe.delta_t(jd_ut), settings.ayanamsa)?;

    let mut bodies = Vec::with_capacity(BodyId::TABLE_ORDER.len());
    for id in BodyId::TABLE_ORDER {
        let (longitude, speed) = match id {
            BodyId::Lagna => {
                let (_, angles) = swe.houses(jd_ut, swe::SEFLG_SWIEPH, birth.latitude_north, birth.longitude_east, b'E');
                (angles[0] - ayanamsa, 0.0)
            }
            BodyId::Rahu | BodyId::Ketu => {
                let node = match settings.nodes {
                    Nodes::Mean => swe::SE_MEAN_NODE,
                    Nodes::True => swe::SE_TRUE_NODE,
                };
                let position = swe.calc_ut(jd_ut, node, PLANET_FLAGS)?;
                let offset = if id == BodyId::Ketu { 180.0 } else { 0.0 };
                (position.longitude - planet_ayanamsa + offset, position.longitude_speed)
            }
            planet => {
                let swiss = planet.swiss_id().expect("every planet has a Swiss Ephemeris number");
                let position = swe.calc_ut(jd_ut, swiss, PLANET_FLAGS)?;
                (position.longitude - planet_ayanamsa, position.longitude_speed)
            }
        };
        let retrograde = speed < 0.0 && !matches!(id, BodyId::Rahu | BodyId::Ketu | BodyId::Lagna);
        bodies.push(Body { id, longitude: normalize(longitude), speed, retrograde, karaka: None });
    }
    assign_karakas(&mut bodies);

    let sidereal_time = (swe.sidereal_time(jd_ut) + birth.longitude_east / 15.0).rem_euclid(24.0);
    let observer = Observer {
        longitude: birth.longitude_east,
        latitude: birth.latitude_north,
        altitude: birth.altitude_m,
        pressure: birth.pressure_mbar,
        temperature: birth.temperature_c,
    };
    let vedic_day = vedic_day(&swe, jd_ut, settings.sunrise, &observer)?;
    let sunrise = vedic_day.sunrise.unwrap_or(0.0);
    let sunset = vedic_day.sunset.unwrap_or(0.0);
    let lunar_month = crate::lunar::calculate(&swe, jd_ut, settings.ayanamsa, birth.calendar == Calendar::Gregorian)?;
    let sun_at_sunrise = match vedic_day.sunrise {
        Some(rise) => Some(sidereal_planet(&swe, rise, swe::SE_SUN, settings.ayanamsa)?),
        None => None,
    };
    let time_upagrahas = time_upagrahas(&swe, &vedic_day, jd_ut, birth, settings.ayanamsa)?;
    Ok(Chart {
        lunar_month,
        sun_at_sunrise,
        time_upagrahas,
        birth: birth.clone(),
        settings: settings.clone(),
        jd_ut,
        ayanamsa,
        planet_ayanamsa,
        sidereal_time,
        bodies,
        vedic_day,
        sunrise_local: local_moment(&swe, sunrise, birth),
        sunset_local: local_moment(&swe, sunset, birth),
        janma_ghatis: (jd_ut - sunrise) * 60.0,
    })
}

/// The 8-karaka scheme: the seven planets and Rahu, by the degrees that they have gone in their sign.
/// Rahu moves backwards, so its degrees are counted from the end of the sign.
fn assign_karakas(bodies: &mut [Body]) {
    let mut candidates: Vec<(usize, f64)> = bodies
        .iter()
        .enumerate()
        .filter_map(|(index, body)| {
            let in_sign = body.longitude.rem_euclid(30.0);
            match body.id {
                BodyId::Lagna | BodyId::Ketu => None,
                BodyId::Rahu => Some((index, 30.0 - in_sign)),
                _ => Some((index, in_sign)),
            }
        })
        .collect();
    candidates.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (karaka, (index, _)) in KARAKAS.iter().zip(candidates) {
        bodies[index].karaka = Some(karaka);
    }
}
