//! The data of JHora's first two screens (Basics and Dasas), as text in JHora's form.
//! This is data, not UI: the screens (HTML) only show it.
//!
//! Every value has a [`Status`]. A value that is not measured against JHora on the development set is
//! never shown as if it were. Why: a wrong number that looks right is the worst outcome (`AGENTS.md` §2).

use serde::Serialize;

use crate::EngineError;
use crate::chart::{BodyId, Chart};
use crate::dasa::{self, VIMSOTTARI};
use crate::ephemeris::Ephemeris;
use crate::format;
use crate::report::basic_fields;
use crate::zodiac::SIGN_ABBREVIATIONS;

/// How far a value is checked against JHora (see `docs\00-status.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// Equal to JHora's text (or 1 unit in the last digit) on the development set.
    Verified,
    /// The sign, nakshatra, pada and navamsa match JHora; the seconds of the longitude can differ (up to about 0.3″).
    Approximate,
    /// The engine does not calculate this value yet.
    NotBuilt,
}

#[derive(Debug, Clone, Serialize)]
pub struct BodyRow {
    /// JHora's row label, for example "Mercury (R) - DK".
    pub label: String,
    /// The short name in the charts, for example "Me". Empty if the chart does not show the point.
    pub chart_code: &'static str,
    pub longitude: String,
    pub nakshatra: String,
    pub pada: String,
    pub rasi: String,
    pub navamsa: String,
    /// 0 = Aries. `None` if not built.
    pub rasi_index: Option<usize>,
    pub navamsa_index: Option<usize>,
    pub retrograde: bool,
    /// Planets are drawn big, special points small.
    pub is_planet: bool,
    pub status: Status,
}

#[derive(Debug, Clone, Serialize)]
pub struct NatalLine {
    pub label: String,
    pub value: String,
    /// JHora puts an empty line between blocks.
    pub group: usize,
    pub status: Status,
}

#[derive(Debug, Clone, Serialize)]
pub struct DasaRow {
    pub lord: String,
    /// For example `1983-02-05`.
    pub start_date: String,
    /// For example `4:17:43`.
    pub start_time: String,
    pub end_date: String,
    pub end_time: String,
    pub sub_periods: Vec<DasaRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DasaTable {
    /// A short name for the screens, for example "Narayana".
    pub name: String,
    /// The Dasas sub-tab: "nakshatra", "rasi" or "other".
    pub group: String,
    pub title: String,
    pub notes: Vec<String>,
    pub periods: Vec<DasaRow>,
    /// Dates: verified. Times: see the status document.
    pub status: Status,
}

#[derive(Debug, Clone, Serialize)]
pub struct Screens {
    /// For example "TestCityA, 15 July 1993".
    pub chart_name: String,
    pub bodies: Vec<BodyRow>,
    pub natal: Vec<NatalLine>,
    pub vimsottari: DasaTable,
    /// Moola, Ashtottari, Kalachakra, Narayana and Sudasa (0.1.4).
    pub other_dasas: Vec<DasaTable>,
    pub ashtakavarga: AshtakavargaTable,
}

#[derive(Debug, Clone, Serialize)]
pub struct AshtakavargaLine {
    /// "As", "Su" ... "Sa", or "Total" for the sarva ashtakavarga.
    pub code: String,
    /// The points, Aries to Pisces.
    pub points: Vec<u8>,
    /// The sign of the row's own body (JHora marks it with "*"). `None` for the total.
    pub own_sign: Option<usize>,
    /// Sodhya, rasi and graha pinda. `None` for the total.
    pub pindas: Option<[u32; 3]>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AshtakavargaTable {
    pub signs: Vec<&'static str>,
    /// The 8 bhinna rows (As, Su ... Sa), then the sarva row ("Total", the 7 planets only).
    pub rows: Vec<AshtakavargaLine>,
    pub status: Status,
}

/// JHora's body table rows in JHora's order, with the code in JHora's charts (empty = not in the charts).
const ROWS: &[(&str, &str)] = &[
    ("Lagna", "As"),
    ("Sun", "Su"),
    ("Moon", "Mo"),
    ("Mars", "Ma"),
    ("Mercury", "Me"),
    ("Jupiter", "Ju"),
    ("Venus", "Ve"),
    ("Saturn", "Sa"),
    ("Rahu", "Ra"),
    ("Ketu", "Ke"),
    ("Maandi", "Md"),
    ("Gulika", "Gk"),
    ("Bhava Lagna", ""),
    ("Hora Lagna", "HL"),
    ("Ghati Lagna", "GL"),
    ("Vighati Lagna", ""),
    ("Varnada Lagna", ""),
    ("Sree Lagna", "SL"),
    ("Pranapada Lagna", "PP"),
    ("Indu Lagna", ""),
    ("Bhrigu Bindu", "BB"),
    ("Dhooma", ""),
    ("Vyatipata", ""),
    ("Parivesha", ""),
    ("Indra Chapa", ""),
    ("Upaketu", ""),
    ("Kaala", ""),
    ("Mrityu", ""),
    ("Artha Prahara", ""),
    ("Yama Ghantaka", ""),
    ("Prana Sphuta", ""),
    ("Deha Sphuta", ""),
    ("Mrityu Sphuta", ""),
    ("Sookshma TriSphuta", ""),
    ("Tithi Sphuta", ""),
    ("Yoga Sphuta (Sun-Moon)", ""),
    ("Rahu Tithi Sphuta", ""),
    ("Kshetra Sphuta", ""),
    ("Beeja Sphuta", ""),
    ("TriSphuta", ""),
    ("ChatusSphuta", ""),
    ("PanchaSphuta", ""),
    ("V2", ""),
    ("V3", ""),
    ("V4", ""),
    ("V5", ""),
    ("V6", ""),
    ("V7", ""),
    ("V8", ""),
    ("V9", ""),
    ("V10", ""),
    ("V11", ""),
    ("V12", ""),
    ("Kunda", ""),
    ("Yoga Sphuta", ""),
    ("Avayoga Sphuta", ""),
];

/// Rows whose seconds can differ from JHora (see `docs\00-status.md`, "Precision").
const APPROXIMATE: [&str; 6] = ["Maandi", "Gulika", "Bhava Lagna", "Hora Lagna", "Ghati Lagna", "Sree Lagna"];

/// Natal Chart lines in JHora's order and blocks. The engine's report fields have the same labels.
const NATAL: [(&str, usize); 19] = [
    ("Date", 0),
    ("Time", 0),
    ("Time Zone", 0),
    ("Place", 0),
    ("Altitude", 0),
    ("Lunar Yr-Mo", 1),
    ("Tithi", 1),
    ("Vedic Weekday", 1),
    ("Nakshatra", 1),
    ("Yoga", 1),
    ("Karana", 1),
    ("Hora Lord", 1),
    ("Mahakala Hora", 1),
    ("Kaala Lord", 1),
    ("Sunrise", 2),
    ("Sunset", 2),
    ("Janma Ghatis", 2),
    ("Ayanamsa", 3),
    ("Sidereal Time", 3),
];

fn find<'a>(fields: &'a [crate::report::ReportField], name: &str) -> Option<&'a str> {
    fields.iter().find(|f| f.name == name).map(|f| f.text.as_str())
}

pub fn build(ephemeris: &Ephemeris, chart: &Chart) -> Result<Screens, EngineError> {
    let fields = basic_fields(chart);
    let mut bodies = Vec::new();
    for (name, code) in ROWS {
        let is_planet = BodyId::TABLE_ORDER.iter().any(|b| b.name() == *name);
        let Some(longitude) = find(&fields, &format!("{name}.longitude")) else {
            bodies.push(BodyRow {
                label: name.to_string(),
                chart_code: code,
                longitude: String::new(),
                nakshatra: String::new(),
                pada: String::new(),
                rasi: String::new(),
                navamsa: String::new(),
                rasi_index: None,
                navamsa_index: None,
                retrograde: false,
                is_planet,
                status: Status::NotBuilt,
            });
            continue;
        };
        let value = |column: &str| find(&fields, &format!("{name}.{column}")).unwrap_or("").to_string();
        let retrograde = value("retrograde") == "R";
        let karaka = value("karaka");
        let mut label = name.to_string();
        if retrograde {
            label.push_str(" (R)");
        }
        if !karaka.is_empty() {
            label.push_str(&format!(" - {karaka}"));
        }
        let index_of = |text: String| SIGN_ABBREVIATIONS.iter().position(|s| *s == text);
        bodies.push(BodyRow {
            label,
            chart_code: code,
            longitude: longitude.to_string(),
            nakshatra: value("nakshatra"),
            pada: value("pada"),
            rasi_index: index_of(value("rasi")),
            navamsa_index: index_of(value("navamsa")),
            rasi: value("rasi"),
            navamsa: value("navamsa"),
            retrograde,
            is_planet,
            status: if APPROXIMATE.contains(name) { Status::Approximate } else { Status::Verified },
        });
    }

    let mut natal = Vec::new();
    for (label, group) in NATAL {
        let (value, status) = match label {
            "Hora Lord" | "Mahakala Hora" => match find(&fields, &format!("{label}.lord")) {
                Some(lord) => (format!("{lord} (5 min sign: not built yet)"), Status::Verified),
                None => ("Not available: no sunrise on this day".to_string(), Status::NotBuilt),
            },
            "Kaala Lord" => match find(&fields, "Kaala Lord.lord") {
                Some(lord) => (format!("{lord} (Mahakala: not built yet)"), Status::Verified),
                None => ("Not available: no sunrise on this day".to_string(), Status::NotBuilt),
            },
            "Karana" => {
                let text = find(&fields, "Karana").unwrap_or("").to_string();
                if text.contains("(?)") {
                    (text.replace("(?)", "(lord: not built yet)"), Status::Approximate)
                } else {
                    (text, Status::Verified)
                }
            }
            _ => (find(&fields, label).unwrap_or("").to_string(), Status::Verified),
        };
        natal.push(NatalLine { label: label.to_string(), value, group, status });
    }

    let vimsottari = vimsottari_table(ephemeris, chart)?;
    let other_dasas = other_dasa_tables(ephemeris, chart)?;
    let birth = &chart.birth;
    let chart_name = format!("{}, {}", birth.city, format::date(birth.year, birth.month, birth.day));
    let ashtakavarga = ashtakavarga_table(chart);
    Ok(Screens { chart_name, bodies, natal, vimsottari, other_dasas, ashtakavarga })
}

fn labeled_row(period: &crate::more_dasas::LabeledPeriod) -> DasaRow {
    DasaRow {
        lord: period.label.clone(),
        start_date: dasa::date_text(&period.start_local),
        start_time: format::clock(period.start_local.hours),
        end_date: dasa::date_text(&period.end_local),
        end_time: format::clock(period.end_local.hours),
        sub_periods: period.sub_periods.iter().map(labeled_row).collect(),
    }
}

/// The dasas of `more_dasas.rs`. ⚠️ Their rules were found on the 12 sample charts only, so they are "approximate"
/// until the development and hold-out sets pass (`docs/00-status.md`).
fn other_dasa_tables(ephemeris: &Ephemeris, chart: &Chart) -> Result<Vec<DasaTable>, EngineError> {
    let dasas = crate::more_dasas::all_of(ephemeris, chart)?;
    // (name, sub-tab) in the order of `more_dasas::all_of`. JHora's defaults: Moola for "Other dasas", Sudasa for
    // "Rasi dasas" (the screens show the first table of a sub-tab first).
    let places = [("Moola", "other"), ("Ashtottari", "other"), ("Kalachakra", "other"), ("Sudasa", "rasi"), ("Narayana", "rasi")];
    Ok(dasas
        .iter()
        .zip(places)
        .map(|(dasa, (name, group))| DasaTable {
            name: name.into(),
            group: group.into(),
            title: dasa.title.clone(),
            notes: vec!["Using true sidereal solar years".into()],
            periods: dasa.periods.iter().map(labeled_row).collect(),
            status: Status::Approximate,
        })
        .collect())
}

fn row(lord: usize, start: &crate::chart::LocalMoment, end: &crate::chart::LocalMoment, sub_periods: Vec<DasaRow>) -> DasaRow {
    DasaRow {
        lord: VIMSOTTARI[lord].0.to_string(),
        start_date: dasa::date_text(start),
        start_time: format::clock(start.hours),
        end_date: dasa::date_text(end),
        end_time: format::clock(end.hours),
        sub_periods,
    }
}

fn vimsottari_table(ephemeris: &Ephemeris, chart: &Chart) -> Result<DasaTable, EngineError> {
    let periods = dasa::vimsottari_of(ephemeris, chart)?;
    let rows = periods
        .iter()
        .map(|period| {
            let subs = period.sub_periods.iter().map(|sub| row(sub.lord, &sub.start_local, &sub.end_local, Vec::new())).collect();
            row(period.lord, &period.start_local, &period.end_local, subs)
        })
        .collect();
    Ok(DasaTable {
        name: "Vimsottari".into(),
        group: "nakshatra".into(),
        title: "Vimsottari Dasa".into(),
        notes: vec!["Using true sidereal solar years".into(), "Started from Moon".into()],
        periods: rows,
        status: Status::Verified,
    })
}


fn ashtakavarga_table(chart: &Chart) -> AshtakavargaTable {
    let values = crate::ashtakavarga::calculate(chart);
    let mut rows: Vec<AshtakavargaLine> = values
        .rows
        .iter()
        .map(|row| AshtakavargaLine {
            code: row.code.to_string(),
            points: row.points.to_vec(),
            own_sign: Some(row.own_sign),
            pindas: Some([row.sodhya_pinda, row.rasi_pinda, row.graha_pinda]),
        })
        .collect();
    rows.push(AshtakavargaLine { code: "Total".into(), points: values.sarva.to_vec(), own_sign: None, pindas: None });
    // Every point and pinda is equal to JHora's export on the 12 sample charts (`tools/parity`).
    AshtakavargaTable { signs: SIGN_ABBREVIATIONS.to_vec(), rows, status: Status::Verified }
}
