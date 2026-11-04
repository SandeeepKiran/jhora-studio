//! Text in the form that JHora prints. The screens show the same text, so a user can compare it with JHora.

use crate::zodiac::{SIGN_ABBREVIATIONS, normalize};

/// How JHora turns a value into its last printed digit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Nearest,
    Down,
}

/// The rule that JHora uses for longitudes and the ayanamsa (hundredths of an arc second).
/// Measured on the development set: see `docs\02-jhora-facts.md`.
pub const ANGLE_ROUNDING: Rounding = Rounding::Nearest;

fn to_units(value: f64, units_per_one: f64, rounding: Rounding) -> i64 {
    let scaled = value * units_per_one;
    match rounding {
        Rounding::Nearest => scaled.round() as i64,
        Rounding::Down => scaled.floor() as i64,
    }
}

/// A longitude of the body table, for example `16 Pi 29' 49.94"`.
pub fn body_longitude(longitude: f64) -> String {
    let full_circle = 360 * 3600 * 100;
    let units = to_units(normalize(longitude), 3600.0 * 100.0, ANGLE_ROUNDING).rem_euclid(full_circle);
    let hundredths = units % 100;
    let seconds = (units / 100) % 60;
    let minutes = (units / 6000) % 60;
    let degrees_total = units / 360_000;
    let sign = (degrees_total / 30) as usize;
    let degrees = degrees_total % 30;
    format!("{degrees} {} {minutes:02}' {seconds:02}.{hundredths:02}\"", SIGN_ABBREVIATIONS[sign])
}

/// The ayanamsa line, for example `23-42-06.50`. JHora prints values below 0 as 360 minus the value.
pub fn ayanamsa(degrees: f64) -> String {
    let full_circle = 360 * 3600 * 100;
    let units = to_units(normalize(degrees), 3600.0 * 100.0, ANGLE_ROUNDING).rem_euclid(full_circle);
    let hundredths = units % 100;
    let seconds = (units / 100) % 60;
    let minutes = (units / 6000) % 60;
    let whole = units / 360_000;
    format!("{whole}-{minutes:02}-{seconds:02}.{hundredths:02}")
}

/// A clock time from hours, for example `6:34:56` (no leading zero on the hour), rounded to the second.
pub fn clock(hours: f64) -> String {
    let seconds = (hours * 3600.0).round() as i64;
    let seconds = seconds.rem_euclid(86_400);
    format!("{}:{:02}:{:02}", seconds / 3600, (seconds / 60) % 60, seconds % 60)
}

pub const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// For example `January 1, 1990`. Years before 1 AD keep JHora's numbering (`0`, `-100`).
pub fn date(year: i32, month: u32, day: u32) -> String {
    format!("{} {day}, {year}", MONTHS[(month as usize).clamp(1, 12) - 1])
}

/// For example `5:30:00 (East of GMT)`. JHora's file stores east as negative, so 0 counts as west.
pub fn time_zone(hours_east: f64) -> String {
    let side = if hours_east > 0.0 { "East" } else { "West" };
    format!("{} ({side} of GMT)", clock(hours_east.abs()))
}

/// Degrees, minutes and seconds (rounded to the second), for example (80, 16, 43).
fn whole_seconds(degrees: f64) -> (i64, i64, i64) {
    let total = (degrees.abs() * 3600.0).round() as i64;
    (total / 3600, (total / 60) % 60, total % 60)
}

/// For example `80 E 16' 43", 13 N 05' 16"`, then the city line.
pub fn place(longitude_east: f64, latitude_north: f64, city: &str, country: &str) -> String {
    let (lon_d, lon_m, lon_s) = whole_seconds(longitude_east);
    let (lat_d, lat_m, lat_s) = whole_seconds(latitude_north);
    let east_west = if longitude_east > 0.0 { "E" } else { "W" };
    let north_south = if latitude_north >= 0.0 { "N" } else { "S" };
    let city_line = if country.is_empty() { city.to_string() } else { format!("{city}, {country}") };
    format!("{lon_d} {east_west} {lon_m:02}' {lon_s:02}\", {lat_d} {north_south} {lat_m:02}' {lat_s:02}\"\n{city_line}")
}

pub fn altitude(metres: f64) -> String {
    format!("{metres:.2} meters")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_like_jhora() {
        let lagna = 330.0 + 16.0 + 29.0 / 60.0 + 49.94 / 3600.0;
        assert_eq!(body_longitude(lagna), "16 Pi 29' 49.94\"");
        assert_eq!(body_longitude(306.0 + 28.0 / 60.0 + 51.84 / 3600.0), "6 Aq 28' 51.84\"");
        assert_eq!(ayanamsa(23.0 + 42.0 / 60.0 + 6.5 / 3600.0), "23-42-06.50");
        assert_eq!(ayanamsa(-(5.0 + 20.0 / 60.0 + 2.48 / 3600.0)), "354-39-57.52");
        assert_eq!(clock(6.0 + 34.0 / 60.0 + 56.0 / 3600.0), "6:34:56");
    }
}
