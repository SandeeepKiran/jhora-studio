//! Reads and writes the `.jhd` chart files of Jagannatha Hora (JHora).
//!
//! The format is plain ASCII, one value per line, CRLF line ends. Facts (measured with JHora 8.0):
//! - Lines 4–7 (time, time zone, longitude, latitude) are "packed": `whole + (minutes + seconds / 60) / 100`.
//!   So the two digits after the point are minutes, not a decimal fraction.
//! - ⚠️ A NEGATIVE time zone or longitude in the file means EAST. This crate turns them into
//!   "positive = east" values, so no other code must remember the trap.
//! - Line 15 is the calendar: `1` = Gregorian, `0` = Julian.
//! - JHora ignores lines 9 and 10 when it reads a file. Line 5 is the time zone.
//! - JHora also reads short files (7 or 8 lines). The missing values get defaults.
//!
//! This crate does no astrology maths.

use std::fmt;

use serde::{Deserialize, Serialize};

/// The calendar of the date on lines 1–3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Calendar {
    Gregorian,
    Julian,
}

/// The layout of the file. Some sample charts of JHora use an older layout (line 18 is a 9-digit `0`/`1` text).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layout {
    Modern,
    /// Lines 9–18 have a different meaning (not confirmed). Only lines 1–8 are read. The calendar is not known.
    Legacy,
}

/// The birth data of one chart, in plain units. Positive = east and north.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BirthData {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub calendar: Calendar,
    /// Local clock time in decimal hours, as JHora reads it from line 4.
    pub time_hours: f64,
    /// Time zone in hours EAST of GMT. (The file stores the opposite sign.)
    pub zone_hours_east: f64,
    /// Longitude in degrees EAST. (The file stores the opposite sign.)
    pub longitude_east: f64,
    /// Latitude in degrees NORTH.
    pub latitude_north: f64,
    pub altitude_m: f64,
    pub city: String,
    pub country: String,
    pub pressure_mbar: f64,
    pub temperature_c: f64,
    /// Line 11. Always 0 in the files that we know.
    pub line_11: i32,
    /// Line 12: JHora's atlas code (0 = place typed by hand).
    pub atlas_code: i32,
    /// Line 18: 0 = unknown.
    pub gender: i32,
    pub layout: Layout,
}

impl BirthData {
    /// Defaults for the values that a short file does not have. The values are JHora's defaults.
    pub fn new(year: i32, month: u32, day: u32, time_hours: f64) -> Self {
        Self {
            year,
            month,
            day,
            calendar: Calendar::Gregorian,
            time_hours,
            zone_hours_east: 0.0,
            longitude_east: 0.0,
            latitude_north: 0.0,
            altitude_m: 0.0,
            city: "Unknown".into(),
            country: String::new(),
            pressure_mbar: 1013.25,
            temperature_c: 20.0,
            line_11: 0,
            atlas_code: 0,
            gender: 0,
            layout: Layout::Modern,
        }
    }
}

/// The reason why a file cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JhdError {
    /// 1 = the first line.
    pub line: usize,
    pub reason: String,
}

impl fmt::Display for JhdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for JhdError {}

/// Reads the text of a `.jhd` file.
pub fn parse(text: &str) -> Result<BirthData, JhdError> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let line_count = lines.iter().rposition(|l| !l.is_empty()).map_or(0, |last| last + 1);
    if line_count < 7 {
        return Err(JhdError { line: line_count + 1, reason: "the file has fewer than 7 lines".into() });
    }
    let get = |n: usize| lines.get(n - 1).copied().unwrap_or("");
    let number = |n: usize| -> Result<f64, JhdError> {
        get(n).parse::<f64>().map_err(|_| JhdError { line: n, reason: format!("\"{}\" is not a number", get(n)) })
    };
    let integer = |n: usize| -> Result<i32, JhdError> {
        let value = number(n)?;
        if value.fract() != 0.0 {
            return Err(JhdError { line: n, reason: format!("\"{}\" is not a whole number", get(n)) });
        }
        Ok(value as i32)
    };
    let optional = |n: usize| n <= line_count && !get(n).is_empty();

    let month = integer(1)?;
    let day = integer(2)?;
    let year = integer(3)?;
    if !(1..=12).contains(&month) {
        return Err(JhdError { line: 1, reason: format!("month {month} is not from 1 to 12") });
    }
    if !(1..=31).contains(&day) {
        return Err(JhdError { line: 2, reason: format!("day {day} is not from 1 to 31") });
    }

    let mut data = BirthData::new(year, month as u32, day as u32, unpack(number(4)?));
    data.zone_hours_east = -unpack(number(5)?);
    data.longitude_east = -unpack(number(6)?);
    data.latitude_north = unpack(number(7)?);
    if optional(8) {
        data.altitude_m = number(8)?;
    }

    let legacy = optional(18) && get(18).len() > 1;
    if legacy {
        data.layout = Layout::Legacy;
        return Ok(data);
    }
    if optional(11) {
        data.line_11 = integer(11)?;
    }
    if optional(12) {
        data.atlas_code = integer(12)?;
    }
    if line_count >= 13 {
        data.city = get(13).to_string();
    }
    if line_count >= 14 {
        data.country = get(14).to_string();
    }
    if optional(15) {
        data.calendar = match integer(15)? {
            0 => Calendar::Julian,
            1 => Calendar::Gregorian,
            other => return Err(JhdError { line: 15, reason: format!("calendar flag {other} is not 0 or 1") }),
        };
    }
    if optional(16) {
        data.pressure_mbar = number(16)?;
    }
    if optional(17) {
        data.temperature_c = number(17)?;
    }
    if optional(18) {
        data.gender = integer(18)?;
    }
    Ok(data)
}

/// Writes a `.jhd` file in the modern 18-line layout, with CRLF line ends.
pub fn write(data: &BirthData) -> String {
    let zone_file = -data.zone_hours_east;
    let lines = [
        data.month.to_string(),
        data.day.to_string(),
        data.year.to_string(),
        format!("{:.6}", pack(data.time_hours)),
        format!("{:.6}", pack(zone_file)),
        format!("{:.6}", pack(-data.longitude_east)),
        format!("{:.6}", pack(data.latitude_north)),
        format!("{:.6}", data.altitude_m),
        format!("{zone_file:.6}"),
        format!("{zone_file:.6}"),
        data.line_11.to_string(),
        data.atlas_code.to_string(),
        data.city.clone(),
        data.country.clone(),
        match data.calendar {
            Calendar::Gregorian => "1".to_string(),
            Calendar::Julian => "0".to_string(),
        },
        format!("{:.6}", data.pressure_mbar),
        format!("{:.6}", data.temperature_c),
        data.gender.to_string(),
    ];
    let mut text = lines.join("\r\n");
    text.push_str("\r\n");
    text
}

/// Turns a packed value (`whole + minutes / 100`) into decimal units. The sign applies to the whole value.
pub fn unpack(packed: f64) -> f64 {
    let sign = if packed.is_sign_negative() { -1.0 } else { 1.0 };
    let magnitude = packed.abs();
    let whole = magnitude.trunc();
    let minutes = (magnitude - whole) * 100.0;
    sign * (whole + minutes / 60.0)
}

/// Turns decimal units into a packed value. The opposite of [`unpack`].
pub fn pack(decimal: f64) -> f64 {
    let sign = if decimal.is_sign_negative() { -1.0 } else { 1.0 };
    let magnitude = decimal.abs();
    let whole = magnitude.trunc();
    let minutes = (magnitude - whole) * 60.0;
    sign * (whole + minutes / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAKE: &str = "7\r\n15\r\n1993\r\n9.307500\r\n-5.300000\r\n-77.355000\r\n12.582500\r\n0.000000\r\n-5.500000\r\n-5.500000\r\n0\r\n0\r\nTestCityA\r\nTestLand\r\n1\r\n1013.250000\r\n20.000000\r\n0\r\n";

    #[test]
    fn reads_the_modern_layout() {
        let data = parse(FAKE).unwrap();
        assert_eq!((data.year, data.month, data.day), (1993, 7, 15));
        assert!((data.time_hours - (9.0 + 30.0 / 60.0 + 45.0 / 3600.0)).abs() < 1e-9);
        assert!((data.zone_hours_east - 5.5).abs() < 1e-9);
        assert!((data.longitude_east - (77.0 + 35.0 / 60.0 + 30.0 / 3600.0)).abs() < 1e-9);
        assert!((data.latitude_north - (12.0 + 58.0 / 60.0 + 15.0 / 3600.0)).abs() < 1e-9);
        assert_eq!(data.calendar, Calendar::Gregorian);
        assert_eq!(data.city, "TestCityA");
        assert_eq!(data.layout, Layout::Modern);
    }

    #[test]
    fn negative_means_east_and_survives_a_round_trip() {
        let data = parse(FAKE).unwrap();
        let again = parse(&write(&data)).unwrap();
        assert_eq!(write(&data), write(&again));
        assert_eq!(write(&data), FAKE);
    }

    #[test]
    fn a_zone_below_one_hour_keeps_its_sign() {
        // -0.300000 is 0:30 EAST of GMT.
        assert!((unpack(-0.3) + 0.5).abs() < 1e-12);
        let mut data = parse(FAKE).unwrap();
        data.zone_hours_east = 0.5;
        assert!(write(&data).contains("\r\n-0.300000\r\n"));
    }

    #[test]
    fn reads_a_short_file_with_defaults() {
        let data = parse("1\r\n1\r\n1990\r\n12.000000\r\n-5.300000\r\n-80.167100\r\n13.052680\r\n").unwrap();
        assert_eq!(data.calendar, Calendar::Gregorian);
        assert_eq!(data.pressure_mbar, 1013.25);
        assert!((data.longitude_east - 80.2785).abs() < 1e-9);
    }

    #[test]
    fn reads_the_julian_flag() {
        let text = FAKE.replace("TestLand\r\n1\r\n", "TestLand\r\n0\r\n");
        assert_eq!(parse(&text).unwrap().calendar, Calendar::Julian);
    }

    #[test]
    fn refuses_a_bad_month() {
        let error = parse(&FAKE.replacen("7", "13", 1)).unwrap_err();
        assert_eq!(error.line, 1);
    }
}
