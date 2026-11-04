//! The engine's values as JHora's text, one named field for each value.
//! The test tool reads the same fields from JHora's export and compares them one by one.
//!
//! Field names: the label of JHora's line (for example `Ayanamsa`), or `<body>.<column>` for the
//! body table (for example `Sun.longitude`, `Sun.nakshatra`, `Sun.retrograde`, `Sun.karaka`).

use crate::chart::{Chart, LocalMoment};
use crate::format;
use crate::panchanga::{self, Limb, WEEKDAYS};
use crate::{special, time_lords};
use crate::zodiac::{NAKSHATRA_ABBREVIATIONS, SIGN_ABBREVIATIONS, nakshatra_of, navamsa_of, sign_of};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportField {
    pub name: String,
    pub text: String,
}

fn field(name: impl Into<String>, text: impl Into<String>) -> ReportField {
    ReportField { name: name.into(), text: text.into() }
}

/// For example `Sukla Panchami (Ju) (86.67% left)`. A lord that the engine does not know yet is `?`.
fn limb(limb: &Limb) -> String {
    format!("{} ({}) ({:.2}% left)", limb.name, limb.lord.unwrap_or("?"), limb.left * 100.0)
}

/// A sunrise or sunset: the clock time, and the date in brackets if it is not the birth date.
fn sun_event(chart: &Chart, moment: &LocalMoment) -> String {
    let birth = &chart.birth;
    let clock = format::clock(moment.hours);
    if (moment.year, moment.month, moment.day) == (birth.year, birth.month, birth.day) {
        clock
    } else {
        format!("{clock} ({} {})", format::MONTHS[moment.month as usize - 1], moment.day)
    }
}

/// The fields of JHora's basic export that the engine calculates now.
pub fn basic_fields(chart: &Chart) -> Vec<ReportField> {
    let birth = &chart.birth;
    let panchanga = panchanga::calculate(chart);
    let mut fields = vec![
        field("Date", format::date(birth.year, birth.month, birth.day)),
        field("Time", format::clock(birth.time_hours)),
        field("Time Zone", format::time_zone(birth.zone_hours_east)),
        field("Place", format::place(birth.longitude_east, birth.latitude_north, &birth.city, &birth.country)),
        field("Altitude", format::altitude(birth.altitude_m)),
        field("Lunar Yr-Mo", chart.lunar_month.text()),
        field("Tithi", limb(&panchanga.tithi)),
        field("Vedic Weekday", format!("{} ({})", WEEKDAYS[panchanga.weekday].0, WEEKDAYS[panchanga.weekday].1)),
        field("Nakshatra", limb(&panchanga.nakshatra)),
        field("Yoga", limb(&panchanga.yoga)),
        field("Karana", limb(&panchanga.karana)),
        field("Sunrise", sun_event(chart, &chart.sunrise_local)),
        field("Sunset", sun_event(chart, &chart.sunset_local)),
        field("Janma Ghatis", format!("{:.4}", chart.janma_ghatis)),
        field("Ayanamsa", format::ayanamsa(chart.ayanamsa)),
        field("Sidereal Time", format::clock(chart.sidereal_time)),
    ];
    // JHora prints e.g. "Hora Lord: Venus (5 min sign: Aq)". Only the lords are built; see time_lords.rs.
    if let Some(lords) = time_lords::calculate(chart, panchanga.weekday) {
        fields.push(field("Hora Lord.lord", lords.hora));
        fields.push(field("Mahakala Hora.lord", lords.mahakala_hora));
        fields.push(field("Kaala Lord.lord", lords.kaala));
    }
    for body in &chart.bodies {
        push_row(&mut fields, body.id.name(), body.longitude, body.retrograde, body.karaka.unwrap_or(""));
    }
    for point in special::calculate(chart, chart.sun_at_sunrise) {
        push_row(&mut fields, point.name, point.longitude, false, "");
    }
    for (name, longitude) in &chart.time_upagrahas {
        push_row(&mut fields, name, *longitude, false, "");
    }
    fields
}

/// The columns of one row of the body table.
fn push_row(fields: &mut Vec<ReportField>, name: &str, longitude: f64, retrograde: bool, karaka: &str) {
    let (nakshatra, pada) = nakshatra_of(longitude);
    fields.push(field(format!("{name}.longitude"), format::body_longitude(longitude)));
    fields.push(field(format!("{name}.nakshatra"), NAKSHATRA_ABBREVIATIONS[nakshatra]));
    fields.push(field(format!("{name}.pada"), pada.to_string()));
    fields.push(field(format!("{name}.rasi"), SIGN_ABBREVIATIONS[sign_of(longitude)]));
    fields.push(field(format!("{name}.navamsa"), SIGN_ABBREVIATIONS[navamsa_of(longitude)]));
    fields.push(field(format!("{name}.retrograde"), if retrograde { "R" } else { "" }));
    fields.push(field(format!("{name}.karaka"), karaka));
}
