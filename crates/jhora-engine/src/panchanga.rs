//! The panchanga of the birth moment: tithi, Vedic weekday, nakshatra, yoga, karana, lunar year and month.
//!
//! Names and lords are JHora's (English export), read from the answer key. The rules:
//! - Tithi = (Moon − Sun) / 12°. Lords repeat Sun … Rahu; the 15th tithi of the bright half (Pournimasya)
//!   has Saturn and the new moon (Amavasya) has Rahu.
//! - Nakshatra of the Moon. Lords: the Vimsottari lords.
//! - Yoga = (Sun + Moon) / 13°20′. Lord of yoga i = Vimsottari lord (i + 7) mod 9.
//! - Karana = half a tithi. Kimstughna first, then Bava … Vishti seven times eight, then Sakuna, Chatushpada, Naga.
//! - Vedic weekday = the weekday of the sunrise that starts the Vedic day.

use serde::Serialize;

use crate::chart::{BodyId, Chart};
use crate::zodiac::{NAKSHATRA_SPAN, normalize};

/// The Vimsottari lords, from Aswini on.
pub const VIMSOTTARI_LORDS: [&str; 9] = ["Ke", "Ve", "Su", "Mo", "Ma", "Ra", "Ju", "Sa", "Me"];

pub const NAKSHATRA_NAMES: [&str; 27] = [
    "Aswini", "Bharani", "Krittika", "Rohini", "Mrigasira", "Aardra", "Punarvasu", "Pushyami", "Aasresha", "Magha",
    "Poorva Phalguni", "Uttara Phalguni", "Hastha", "Chitra", "Swaati", "Visakha", "Anuraadha", "Jyeshtha", "Moola",
    "Poorvashadha", "Uttarashadha", "Sravanam", "Dhanishtha", "Satabhishak", "Poorvabhadra", "Uttarabhadra", "Revati",
];

/// The names of the tithis 1–14 of each half. The 15th is Pournimasya (bright half) or Amavasya (dark half).
pub const TITHI_NAMES: [&str; 14] = [
    "Pratipat", "Dwitiya", "Tritiya", "Chaturthi", "Panchami", "Shashthi", "Sapthami", "Ashtami", "Navami", "Dasami",
    "Ekadasi", "Dwadasi", "Trayodasi", "Chaturdasi",
];

/// Lords of the tithis 1–8, then again from 9.
const TITHI_LORDS: [&str; 8] = ["Su", "Mo", "Ma", "Me", "Ju", "Ve", "Sa", "Ra"];

pub const YOGA_NAMES: [&str; 27] = [
    "Vishkambha", "Priti", "Ayushman", "Soubhagya", "Sobhana", "Atiganda", "Sukarman", "Dhriti", "Soola", "Ganda",
    "Vriddhi", "Dhruva", "Vyaghata", "Harshana", "Vajra", "Siddhi", "Vyatipata", "Variyan", "Parigha", "Siva",
    "Siddha", "Sadhya", "Subha", "Sukla", "Brahma", "Indra", "Vaidhriti",
];

/// The seven movable karanas and their lords.
const MOVABLE_KARANAS: [(&str, &str); 7] =
    [("Bava", "Su"), ("Balava", "Mo"), ("Kaulava", "Ma"), ("Taitula", "Me"), ("Garija", "Ju"), ("Vanija", "Ve"), ("Vishti", "Sa")];

pub const WEEKDAYS: [(&str, &str); 7] = [
    ("Sunday", "Su"),
    ("Monday", "Mo"),
    ("Tuesday", "Ma"),
    ("Wednesday", "Me"),
    ("Thursday", "Ju"),
    ("Friday", "Ve"),
    ("Saturday", "Sa"),
];

/// A value of the panchanga: its name, its lord, and the part of it that is left at birth (0–1).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Limb {
    pub index: usize,
    pub name: String,
    pub lord: Option<&'static str>,
    pub left: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Panchanga {
    pub tithi: Limb,
    pub nakshatra: Limb,
    pub yoga: Limb,
    pub karana: Limb,
    /// 0 = Sunday.
    pub weekday: usize,
}

fn fraction(value: f64, span: f64) -> (usize, f64) {
    let parts = value / span;
    let index = parts.floor();
    (index as usize, parts - index)
}

pub fn calculate(chart: &Chart) -> Panchanga {
    let sun = chart.body(BodyId::Sun).longitude;
    let moon = chart.body(BodyId::Moon).longitude;
    let elongation = normalize(moon - sun);

    let (tithi_index, tithi_done) = fraction(elongation, 12.0);
    let tithi_index = tithi_index.min(29);
    let in_half = tithi_index % 15;
    let (tithi_name, tithi_lord) = match tithi_index {
        14 => ("Pournimasya".to_string(), "Sa"),
        29 => ("Amavasya".to_string(), "Ra"),
        _ => {
            let half = if tithi_index < 15 { "Sukla" } else { "Krishna" };
            (format!("{half} {}", TITHI_NAMES[in_half]), TITHI_LORDS[in_half % 8])
        }
    };
    let tithi = Limb { index: tithi_index, name: tithi_name, lord: Some(tithi_lord), left: 1.0 - tithi_done };

    let (nakshatra_index, nakshatra_done) = fraction(moon, NAKSHATRA_SPAN);
    let nakshatra_index = nakshatra_index.min(26);
    let nakshatra = Limb {
        index: nakshatra_index,
        name: NAKSHATRA_NAMES[nakshatra_index].to_string(),
        lord: Some(VIMSOTTARI_LORDS[nakshatra_index % 9]),
        left: 1.0 - nakshatra_done,
    };

    let (yoga_index, yoga_done) = fraction(normalize(sun + moon), NAKSHATRA_SPAN);
    let yoga_index = yoga_index.min(26);
    let yoga = Limb {
        index: yoga_index,
        name: YOGA_NAMES[yoga_index].to_string(),
        lord: Some(VIMSOTTARI_LORDS[(yoga_index + 7) % 9]),
        left: 1.0 - yoga_done,
    };

    let (karana_index, karana_done) = fraction(elongation, 6.0);
    let karana_index = karana_index.min(59);
    let (karana_name, karana_lord) = match karana_index {
        0 => ("Kimstughna", None),
        57 => ("Sakuna", None),
        58 => ("Chatushpada", None),
        59 => ("Naga", None),
        k => {
            let (name, lord) = MOVABLE_KARANAS[(k - 1) % 7];
            (name, Some(lord))
        }
    };
    let karana = Limb { index: karana_index, name: karana_name.to_string(), lord: karana_lord, left: 1.0 - karana_done };

    Panchanga { tithi, nakshatra, yoga, karana, weekday: weekday_of(chart) }
}

/// The weekday of the local date of the sunrise (0 = Sunday).
fn weekday_of(chart: &Chart) -> usize {
    let sunrise_local_jd = chart.vedic_day.sunrise.unwrap_or(0.0) + chart.birth.zone_hours_east / 24.0;
    // The civil day of a Julian day starts at JD x.5. JD 2451544.5 (1 January 2000) was a Saturday (6).
    ((sunrise_local_jd + 0.5).floor() as i64 + 1).rem_euclid(7) as usize
}
