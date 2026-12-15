//! The other dasas of JHora's complete export: Moola, Ashtottari, Kalachakra, Narayana and Sudasa.
//! Each one has maha dasas and antardasas, as in the export.
//!
//! Every period length is in "true sidereal solar years", as for Vimsottari (`dasa.rs`): a period of `y` years ends
//! when JHora's sidereal Sun has moved `y × 360°` from where it was at the start.
//!
//! ⚠️ The rules were found on the 12 sample charts and corrected on the 300 development charts
//! (`docs/02-jhora-facts.md` §12). They are not 100 % yet, so the screens show these dasas as "approximate".

use serde::Serialize;
use swisseph_sys as swe;

use crate::EngineError;
use crate::chart::{BodyId, Chart, LocalMoment, sidereal_planet};
use crate::dasa::{local, sun_moved};
use crate::ephemeris::{Ephemeris, Swe};
use crate::rasi_strength::{
    Dignity, Strength, degree_in_sign, dignity, is_odd, is_odd_footed, moolatrikona, short_name,
    sign_of_body,
};
use crate::zodiac::{NAKSHATRA_ABBREVIATIONS, NAKSHATRA_SPAN, SIGN_ABBREVIATIONS, sign_of};

/// One period of a dasa, with the name that JHora's export prints (a planet "Jup", a sign "Ar" or a
/// Kalachakra sign with its pada "Pi (Sata1)").
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LabeledPeriod {
    pub label: String,
    /// UT Julian day of the start.
    pub start: f64,
    pub start_local: LocalMoment,
    pub end: f64,
    pub end_local: LocalMoment,
    pub sub_periods: Vec<LabeledPeriod>,
}

/// A calculated dasa: its title line (as in JHora's export) and its maha dasas.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dasa {
    pub title: String,
    pub periods: Vec<LabeledPeriod>,
}

/// A maha dasa before the dates are calculated: its name, its start in years from birth, its length in years and
/// its antardasas (name, length in years).
struct Plan {
    label: String,
    start_years: f64,
    years: f64,
    subs: Vec<(String, f64)>,
}

/// Changes year counts into dates.
fn build(swe: &Swe<'_>, chart: &Chart, plans: Vec<Plan>) -> Result<Vec<LabeledPeriod>, EngineError> {
    let ayanamsa = chart.settings.ayanamsa;
    let birth = chart.jd_ut;
    let sun_at_birth = sidereal_planet(swe, birth, swe::SE_SUN, ayanamsa)?;
    let moment = |years: f64| sun_moved(swe, birth, sun_at_birth, years * 360.0, ayanamsa);
    let mut periods = Vec::with_capacity(plans.len());
    for plan in plans {
        let start = moment(plan.start_years)?;
        let end = moment(plan.start_years + plan.years)?;
        let mut sub_periods = Vec::with_capacity(plan.subs.len());
        let mut sub_years = plan.start_years;
        let mut sub_start = start;
        let count = plan.subs.len();
        for (index, (label, years)) in plan.subs.into_iter().enumerate() {
            sub_years += years;
            let sub_end = if index + 1 == count { end } else { moment(sub_years)? };
            sub_periods.push(LabeledPeriod {
                label,
                start: sub_start,
                start_local: local(swe, sub_start, chart),
                end: sub_end,
                end_local: local(swe, sub_end, chart),
                sub_periods: Vec::new(),
            });
            sub_start = sub_end;
        }
        periods.push(LabeledPeriod {
            label: plan.label,
            start,
            start_local: local(swe, start, chart),
            end,
            end_local: local(swe, end, chart),
            sub_periods,
        });
    }
    Ok(periods)
}

/// All five dasas, with one lock of the library: Moola, Ashtottari, Kalachakra, Sudasa, Narayana.
pub fn all_of(ephemeris: &Ephemeris, chart: &Chart) -> Result<Vec<Dasa>, EngineError> {
    let swe = ephemeris.lock()?;
    Ok(vec![moola(&swe, chart)?, ashtottari(&swe, chart)?, kalachakra(&swe, chart)?, sudasa(&swe, chart)?, narayana(&swe, chart)?])
}

// ---------------------------------------------------------------------------------------------------------------
// Ashtottari

/// The lords in order, their years (108 in total), and the first nakshatra and the number of nakshatras of each
/// lord, from Ardra. The nakshatras run on, so Rahu has Uttara Bhadrapada to Bharani.
const ASHTOTTARI: [(BodyId, f64, usize, usize); 8] = [
    (BodyId::Sun, 6.0, 5, 4),
    (BodyId::Moon, 15.0, 9, 3),
    (BodyId::Mars, 8.0, 12, 4),
    (BodyId::Mercury, 17.0, 16, 3),
    (BodyId::Saturn, 10.0, 19, 3),
    (BodyId::Jupiter, 19.0, 22, 3),
    (BodyId::Rahu, 12.0, 25, 4),
    (BodyId::Venus, 21.0, 2, 3),
];

/// Ashtottari dasa from the Moon. The passed part of the first maha dasa = the part of the lord's group of
/// nakshatras that the Moon has passed. Antardasas: the lords in order from the maha dasa lord,
/// maha dasa years × antardasa years / 108.
///
/// ⚠️ No sample chart has the Moon in Saturn's group (Purva Ashadha to Sravana). JHora may count Abhijit there.
pub fn ashtottari(swe: &Swe<'_>, chart: &Chart) -> Result<Dasa, EngineError> {
    let moon = chart.body(BodyId::Moon).longitude / NAKSHATRA_SPAN;
    let nakshatra = moon.floor() as usize % 27;
    let (first, passed) = ASHTOTTARI
        .iter()
        .enumerate()
        .find_map(|(index, (_, _, from, count))| {
            let k = (nakshatra + 27 - from) % 27;
            (k < *count).then(|| (index, (k as f64 + moon.fract()) / *count as f64))
        })
        .ok_or_else(|| EngineError::Input("the Moon's nakshatra has no Ashtottari lord".into()))?;
    let mut start_years = -passed * ASHTOTTARI[first].1;
    let mut plans = Vec::new();
    for step in 0..8 {
        let index = (first + step) % 8;
        let (lord, years, _, _) = ASHTOTTARI[index];
        let subs = (0..8)
            .map(|sub| {
                let (sub_lord, sub_years, _, _) = ASHTOTTARI[(index + sub) % 8];
                (short_name(sub_lord).to_string(), years * sub_years / 108.0)
            })
            .collect();
        plans.push(Plan { label: short_name(lord).to_string(), start_years, years, subs });
        start_years += years;
    }
    Ok(Dasa { title: "Ashtottari Dasa (conditional nakshatra dasa)".into(), periods: build(swe, chart, plans)? })
}

// ---------------------------------------------------------------------------------------------------------------
// Moola

/// The Vimsottari years of a planet.
fn vimsottari_years(id: BodyId) -> f64 {
    crate::dasa::VIMSOTTARI.iter().find(|(name, _)| *name == short_name(id)).map_or(0.0, |(_, years)| *years)
}

/// The Moola dasa years of a planet: count the signs from the planet to its moolatrikona sign (0 to 11; in the
/// moolatrikona itself 12). Exalted: one more; debilitated: one less (Rahu and Ketu too). Take the count from the
/// Vimsottari years. A negative result counts without its sign; 0 gives the full Vimsottari years.
pub fn moola_years(chart: &Chart, id: BodyId) -> f64 {
    let sign = sign_of_body(chart, id);
    let mut count = (moolatrikona(id) + 12 - sign) % 12;
    if count == 0 {
        count = 12;
    } else {
        match dignity(chart, id) {
            Dignity::Exalted => count += 1,
            Dignity::Debilitated => count -= 1,
            _ => {}
        }
    }
    let full = vimsottari_years(id);
    let years = (full - count as f64).abs();
    if years == 0.0 { full } else { years }
}

/// The order of the Moola dasa planets.
/// 1. The start sign is the strongest of the signs of the Lagna, the Sun and the Moon; the Lagna counts as one more
///    body in its sign.
/// 2. First the kendras from the start sign, then the panapharas (odd start sign) or the apoklimas (even start
///    sign), then the other group. In each group the signs go from the strongest to the weakest.
/// 3. In a sign: exalted, then own or moolatrikona, then other, then debilitated planets; then the higher degree.
pub fn moola_order(chart: &Chart) -> Vec<BodyId> {
    let strength = Strength::new(chart);
    let lagna = sign_of(chart.body(BodyId::Lagna).longitude);
    // For the start sign, the Lagna counts as one more body in its sign.
    let with_lagna = |a: usize, b: usize| {
        let count = |s: usize| strength.occupants(s).len() + usize::from(s == lagna);
        count(a).cmp(&count(b)).then_with(|| strength.compare_moola(a, b))
    };
    let stronger = |a: usize, b: usize| if with_lagna(a, b) == std::cmp::Ordering::Less { b } else { a };
    let start = stronger(stronger(lagna, sign_of_body(chart, BodyId::Sun)), sign_of_body(chart, BodyId::Moon));
    let groups: [[usize; 4]; 3] =
        if is_odd(start) { [[0, 3, 6, 9], [1, 4, 7, 10], [2, 5, 8, 11]] } else { [[0, 3, 6, 9], [2, 5, 8, 11], [1, 4, 7, 10]] };
    let mut order = Vec::with_capacity(9);
    for group in groups {
        let mut signs: Vec<usize> =
            group.iter().map(|k| (start + k) % 12).filter(|s| !strength.occupants(*s).is_empty()).collect();
        signs.sort_by(|a, b| strength.compare_moola(*b, *a));
        for sign in signs {
            let mut planets = strength.occupants(sign).to_vec();
            planets.sort_by(|a, b| {
                let key = |id: BodyId| (dignity(chart, id), node_aware_degree(chart, id));
                key(*b).partial_cmp(&key(*a)).unwrap_or(std::cmp::Ordering::Equal)
            });
            order.extend(planets);
        }
    }
    order
}

/// The degree of a body in its sign, counted the way it moves: Rahu and Ketu move backwards, so 30° − degree.
fn node_aware_degree(chart: &Chart, id: BodyId) -> f64 {
    let degree = degree_in_sign(chart, id);
    if matches!(id, BodyId::Rahu | BodyId::Ketu) { 30.0 - degree } else { degree }
}

/// Moola dasa: the 9 planets in [`moola_order`], from birth, each for its [`moola_years`]. Antardasas: the same
/// order from the maha dasa planet, maha dasa years × antardasa years / the total of the 9.
pub fn moola(swe: &Swe<'_>, chart: &Chart) -> Result<Dasa, EngineError> {
    let order = moola_order(chart);
    let years: Vec<f64> = order.iter().map(|id| moola_years(chart, *id)).collect();
    let total: f64 = years.iter().sum();
    let mut start_years = 0.0;
    let mut plans = Vec::new();
    for index in 0..order.len() {
        let subs = (0..order.len())
            .map(|k| {
                let sub = (index + k) % order.len();
                (short_name(order[sub]).to_string(), years[index] * years[sub] / total)
            })
            .collect();
        plans.push(Plan { label: short_name(order[index]).to_string(), start_years, years: years[index], subs });
        start_years += years[index];
    }
    Ok(Dasa { title: "Moola Dasa (dasa showing the root of events - past karma)".into(), periods: build(swe, chart, plans)? })
}

// ---------------------------------------------------------------------------------------------------------------
// Kalachakra

/// The Kalachakra sign of each of the 108 padas repeats every 24 padas: the 12 padas of a savya group of 3
/// nakshatras (Aswini …), then the 12 padas of an apasavya group (Rohini …).
const KALACHAKRA_SIGNS: [usize; 24] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 7, 6, 5, 3, 4, 2, 1, 0, 11, 10, 9, 8];

/// The Kalachakra years of each sign, Aries to Pisces.
const KALACHAKRA_YEARS: [f64; 12] = [7.0, 16.0, 9.0, 21.0, 5.0, 9.0, 16.0, 7.0, 10.0, 4.0, 4.0, 10.0];

fn kalachakra_label(pada: usize) -> String {
    let sign = KALACHAKRA_SIGNS[pada % 24];
    format!("{} ({}{})", SIGN_ABBREVIATIONS[sign], NAKSHATRA_ABBREVIATIONS[pada / 4], pada % 4 + 1)
}

/// The 9 padas whose signs are the antardasas of the maha dasa of pada `pada`, in order.
/// Savya pada (place `j` < 12 in its group of 24): the block `j` of 9 padas, forwards.
/// Apasavya pada: the block (19 − j) mod 12, backwards.
fn kalachakra_block(pada: usize) -> Vec<usize> {
    let j = pada % 24;
    if j < 12 { (0..9).map(|k| 9 * j + k).collect() } else { (0..9).rev().map(|k| 9 * ((31 - j) % 12) + k).collect() }
}

/// Kalachakra dasa from the Moon of D-1. Maha dasas: the signs of the 9 padas from the Moon's pada. The passed
/// part of the first maha dasa = the part of the pada that the Moon has passed. Antardasas: the signs of the
/// pada's block ([`kalachakra_block`]), maha dasa years × sign years / the total of the block.
pub fn kalachakra(swe: &Swe<'_>, chart: &Chart) -> Result<Dasa, EngineError> {
    let moon = chart.body(BodyId::Moon).longitude / (NAKSHATRA_SPAN / 4.0);
    let first = (moon.floor() as usize).min(107);
    let passed = moon - first as f64;
    let mut start_years = -passed * KALACHAKRA_YEARS[KALACHAKRA_SIGNS[first % 24]];
    let mut plans = Vec::new();
    for step in 0..9 {
        let pada = (first + step) % 108;
        let years = KALACHAKRA_YEARS[KALACHAKRA_SIGNS[pada % 24]];
        let block = kalachakra_block(pada);
        let total: f64 = block.iter().map(|p| KALACHAKRA_YEARS[KALACHAKRA_SIGNS[p % 24]]).sum();
        let subs =
            block.iter().map(|p| (kalachakra_label(*p), years * KALACHAKRA_YEARS[KALACHAKRA_SIGNS[p % 24]] / total)).collect();
        plans.push(Plan { label: kalachakra_label(pada), start_years, years, subs });
        start_years += years;
    }
    let mut own_block = kalachakra_block(first);
    own_block.sort_unstable();
    // The paramayush that JHora prints = the total of the 9 maha dasas.
    let paramayush: f64 = plans.iter().map(|plan| plan.years).sum();
    let title = format!(
        "Kalachakra Dasa (From Moon of D-1, {}, Paramayush: {} yr, Deha: {}, Jiva: {})",
        if first % 24 < 12 { "Savya" } else { "Apasavya" },
        paramayush,
        SIGN_ABBREVIATIONS[KALACHAKRA_SIGNS[own_block[0] % 24]],
        SIGN_ABBREVIATIONS[KALACHAKRA_SIGNS[own_block[8] % 24]]
    );
    Ok(Dasa { title, periods: build(swe, chart, plans)? })
}

// ---------------------------------------------------------------------------------------------------------------
// Narayana and Sudasa (rasi dasas)

/// The years of a sign in Narayana dasa and Sudasa: count the signs from the sign to its stronger lord, forwards for
/// an odd-footed sign, backwards else, minus one. The lord in the sign: 12. Exalted lord: one more; debilitated
/// lord: one less. (A count of 0 years is possible; JHora shows it.)
pub fn rasi_years(chart: &Chart, strength: &Strength<'_>, sign: usize) -> f64 {
    let lord = strength.lord(sign);
    let at = sign_of_body(chart, lord);
    let count = if is_odd_footed(sign) { (at + 12 - sign) % 12 } else { (sign + 12 - at) % 12 };
    if count == 0 {
        return 12.0;
    }
    let count = match dignity(chart, lord) {
        Dignity::Exalted => count + 1,
        Dignity::Debilitated => count - 1,
        _ => count,
    };
    count as f64
}

/// The 12 antardasa signs of a rasi dasa sign: from `start`, forwards or backwards.
fn twelve_from(start: usize, forwards: bool) -> Vec<usize> {
    (0..12).map(|k| if forwards { (start + k) % 12 } else { (start + 12 - k) % 12 }).collect()
}

/// The antardasa direction: Saturn in `ruler` (the stronger of the dasa sign and its 7th): forwards. Else forwards
/// for an odd `start`, reversed when Ketu is in `ruler`.
fn antardasa_forwards(strength: &Strength<'_>, ruler: usize, start: usize) -> bool {
    if strength.contains(ruler, BodyId::Saturn) {
        return true;
    }
    is_odd(start) != strength.contains(ruler, BodyId::Ketu)
}

/// The order of the Narayana dasa signs from the stronger of the Lagna and the 7th.
/// Movable sign: every sign. Fixed sign: every 6th sign. Dual sign: the trines (1, 5, 9, 10, 2, 6, 7, 11, 3, 4, 8, 12).
/// Forwards when the 9th sign from the start sign is odd-footed. Saturn in the start sign: every sign, forwards.
/// Ketu in the start sign: the other direction.
pub fn narayana_order(chart: &Chart) -> Vec<usize> {
    let strength = Strength::new(chart);
    let lagna = sign_of(chart.body(BodyId::Lagna).longitude);
    let start = strength.stronger(lagna, (lagna + 6) % 12);
    let mut forwards = is_odd_footed((start + 8) % 12);
    let steps: Vec<usize> = if strength.contains(start, BodyId::Saturn) {
        forwards = true;
        (0..12).collect()
    } else {
        match start % 3 {
            0 => (0..12).collect(),
            1 => (0..12).map(|k| (5 * k) % 12).collect(),
            _ => vec![0, 4, 8, 9, 1, 5, 6, 10, 2, 3, 7, 11],
        }
    };
    if strength.contains(start, BodyId::Ketu) {
        forwards = !forwards;
    }
    steps.into_iter().map(|k| if forwards { (start + k) % 12 } else { (start + 12 - k) % 12 }).collect()
}

/// Narayana dasa of D-1, from birth. Antardasas: 12 equal parts, from the sign of the stronger lord of the stronger
/// of the dasa sign and its 7th; direction from [`antardasa_forwards`].
pub fn narayana(swe: &Swe<'_>, chart: &Chart) -> Result<Dasa, EngineError> {
    let strength = Strength::new(chart);
    let mut start_years = 0.0;
    let mut plans = Vec::new();
    for sign in narayana_order(chart) {
        let years = rasi_years(chart, &strength, sign);
        let ruler = strength.stronger(sign, (sign + 6) % 12);
        let first = sign_of_body(chart, strength.lord(ruler));
        let subs = twelve_from(first, antardasa_forwards(&strength, ruler, first))
            .into_iter()
            .map(|s| (SIGN_ABBREVIATIONS[s].to_string(), years / 12.0))
            .collect();
        plans.push(Plan { label: SIGN_ABBREVIATIONS[sign].to_string(), start_years, years, subs });
        start_years += years;
    }
    Ok(Dasa { title: "Narayana Dasa of D-1 chart (a versatile phalita rasi dasa)".into(), periods: build(swe, chart, plans)? })
}

/// The Sree Lagna (`special.rs`).
fn sree_lagna(chart: &Chart) -> f64 {
    crate::special::calculate(chart, chart.sun_at_sunrise)
        .into_iter()
        .find(|p| p.name == "Sree Lagna")
        .map_or(0.0, |p| p.longitude)
}

/// The order of the Sudasa signs. The groups: the kendras, the panapharas and the apoklimas from the Sree Lagna.
/// Each group starts at its strongest sign and goes on in steps of 3 signs: forwards for an odd Sree Lagna sign,
/// backwards else; Saturn in the Sree Lagna sign: forwards; else Ketu there reverses the direction.
pub fn sudasa_order(chart: &Chart) -> Vec<usize> {
    let strength = Strength::new(chart);
    let sree = sign_of(sree_lagna(chart));
    // Saturn in the Sree Lagna sign: forwards. Else Ketu there: reversed. (Measured on the development set.)
    let forwards = if strength.contains(sree, BodyId::Saturn) {
        true
    } else {
        is_odd(sree) != strength.contains(sree, BodyId::Ketu)
    };
    let mut order = Vec::with_capacity(12);
    for group in 0..3 {
        let signs: Vec<usize> = (0..4).map(|k| (sree + group + 3 * k) % 12).collect();
        let first = strength.strongest(&signs);
        order.extend((0..4).map(|k| if forwards { (first + 3 * k) % 12 } else { (first + 12 - 3 * k) % 12 }));
    }
    order
}

/// Sudasa. The first dasa starts at birth; its length is the part of its years that the Sree Lagna has not
/// passed in its sign. Antardasas: 12 equal parts from the stronger of the dasa sign and its 7th; direction from
/// [`antardasa_forwards`].
pub fn sudasa(swe: &Swe<'_>, chart: &Chart) -> Result<Dasa, EngineError> {
    let strength = Strength::new(chart);
    let left = 1.0 - sree_lagna(chart).rem_euclid(30.0) / 30.0;
    let mut start_years = 0.0;
    let mut plans = Vec::new();
    for (index, sign) in sudasa_order(chart).into_iter().enumerate() {
        let full = rasi_years(chart, &strength, sign);
        let years = if index == 0 { full * left } else { full };
        let ruler = strength.stronger(sign, (sign + 6) % 12);
        let subs = twelve_from(ruler, antardasa_forwards(&strength, ruler, ruler))
            .into_iter()
            .map(|s| (SIGN_ABBREVIATIONS[s].to_string(), years / 12.0))
            .collect();
        plans.push(Plan { label: SIGN_ABBREVIATIONS[sign].to_string(), start_years, years, subs });
        start_years += years;
    }
    Ok(Dasa { title: "Sudasa (phalita dasa showing Lakshmi's blessings)".into(), periods: build(swe, chart, plans)? })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kalachakra_blocks() {
        // Satabhisha 1 (pada 92, apasavya): Revati 4 back to Purva Bhadrapada 4.
        assert_eq!(kalachakra_block(92), (99..108).rev().collect::<Vec<_>>());
        // Purva Bhadrapada 1 (pada 96, savya): Aswini 1 to Krittika 1.
        assert_eq!(kalachakra_block(96), (0..9).collect::<Vec<_>>());
        assert_eq!(kalachakra_label(92), "Pi (Sata1)");
        // Every block of a savya pada adds up to the paramayush of the classic table (Aswini 1: 100 years).
        let total: f64 = kalachakra_block(0).iter().map(|p| KALACHAKRA_YEARS[KALACHAKRA_SIGNS[p % 24]]).sum();
        assert_eq!(total, 100.0);
    }

    #[test]
    fn ashtottari_covers_every_nakshatra() {
        for nakshatra in 0..27 {
            let owners = ASHTOTTARI.iter().filter(|(_, _, from, count)| (nakshatra + 27 - from) % 27 < *count).count();
            assert_eq!(owners, 1, "nakshatra {nakshatra}");
        }
        assert_eq!(ASHTOTTARI.iter().map(|(_, years, _, _)| years).sum::<f64>(), 108.0);
    }
}
