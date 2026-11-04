//! Delta T (ΔT = TT − UT) as JHora 8.0 calculates it.
//!
//! JHora ships Swiss Ephemeris 2.02.01 (2015). Its ΔT differs from the ΔT of Swiss Ephemeris 2.10.03:
//! - the table of measured values ends in 2019, and its values for 2016–2019 are predictions;
//! - after the table, the formula of Stephenson (1997) is used, with a 100-year transition;
//! - before 1633, the polynomials of Espenak & Meeus (2006);
//! - the tidal acceleration of the Moon is the one of JPL DE431 (−25.80″/cy²).
//!
//! Measured: with the ΔT of 2.10.03 the Moon of JHora differs by 8″ in 2028 and by 460″ in 2750.
//!
//! The rules and the table below are the ones of the Swiss Ephemeris 2.02 source code
//! (open source, AGPL; file `swephlib.c`, functions `calc_deltat`, `deltat_aa`, `deltat_espenak_meeus_1620`).

const J2000: f64 = 2_451_545.0;
const TABLE_START: i32 = 1620;
const TABLE_END: i32 = 2019;
/// The tidal acceleration of the Moon in JPL DE431, arc seconds per century².
const TIDAL_DE431: f64 = -25.80;
/// Before this Julian day (1633 AD), the polynomials of Espenak & Meeus are used.
const ESPENAK_MEEUS_END: f64 = 2_317_746.130_902_778;

/// ΔT in seconds, 1 January of each year 1620–2019 (Swiss Ephemeris 2.02).
const TABLE: [f64; (TABLE_END - TABLE_START + 1) as usize] = [
    // 1620
    124.00, 119.00, 115.00, 110.00, 106.00, 102.00, 98.00, 95.00, 91.00, 88.00,
    // 1630
    85.00, 82.00, 79.00, 77.00, 74.00, 72.00, 70.00, 67.00, 65.00, 63.00,
    // 1640
    62.00, 60.00, 58.00, 57.00, 55.00, 54.00, 53.00, 51.00, 50.00, 49.00,
    // 1650
    48.00, 47.00, 46.00, 45.00, 44.00, 43.00, 42.00, 41.00, 40.00, 38.00,
    // 1660
    37.00, 36.00, 35.00, 34.00, 33.00, 32.00, 31.00, 30.00, 28.00, 27.00,
    // 1670
    26.00, 25.00, 24.00, 23.00, 22.00, 21.00, 20.00, 19.00, 18.00, 17.00,
    // 1680
    16.00, 15.00, 14.00, 14.00, 13.00, 12.00, 12.00, 11.00, 11.00, 10.00,
    // 1690
    10.00, 10.00, 9.00, 9.00, 9.00, 9.00, 9.00, 9.00, 9.00, 9.00,
    // 1700
    9.00, 9.00, 9.00, 9.00, 9.00, 9.00, 9.00, 9.00, 10.00, 10.00,
    // 1710
    10.00, 10.00, 10.00, 10.00, 10.00, 10.00, 10.00, 11.00, 11.00, 11.00,
    // 1720
    11.00, 11.00, 11.00, 11.00, 11.00, 11.00, 11.00, 11.00, 11.00, 11.00,
    // 1730
    11.00, 11.00, 11.00, 11.00, 12.00, 12.00, 12.00, 12.00, 12.00, 12.00,
    // 1740
    12.00, 12.00, 12.00, 12.00, 13.00, 13.00, 13.00, 13.00, 13.00, 13.00,
    // 1750
    13.00, 14.00, 14.00, 14.00, 14.00, 14.00, 14.00, 14.00, 15.00, 15.00,
    // 1760
    15.00, 15.00, 15.00, 15.00, 15.00, 16.00, 16.00, 16.00, 16.00, 16.00,
    // 1770
    16.00, 16.00, 16.00, 16.00, 16.00, 17.00, 17.00, 17.00, 17.00, 17.00,
    // 1780
    17.00, 17.00, 17.00, 17.00, 17.00, 17.00, 17.00, 17.00, 17.00, 17.00,
    // 1790
    17.00, 17.00, 16.00, 16.00, 16.00, 16.00, 15.00, 15.00, 14.00, 14.00,
    // 1800
    13.70, 13.40, 13.10, 12.90, 12.70, 12.60, 12.50, 12.50, 12.50, 12.50,
    // 1810
    12.50, 12.50, 12.50, 12.50, 12.50, 12.50, 12.50, 12.40, 12.30, 12.20,
    // 1820
    12.00, 11.70, 11.40, 11.10, 10.60, 10.20, 9.60, 9.10, 8.60, 8.00,
    // 1830
    7.50, 7.00, 6.60, 6.30, 6.00, 5.80, 5.70, 5.60, 5.60, 5.60,
    // 1840
    5.70, 5.80, 5.90, 6.10, 6.20, 6.30, 6.50, 6.60, 6.80, 6.90,
    // 1850
    7.10, 7.20, 7.30, 7.40, 7.50, 7.60, 7.70, 7.70, 7.80, 7.80,
    // 1860
    7.88, 7.82, 7.54, 6.97, 6.40, 6.02, 5.41, 4.10, 2.92, 1.82,
    // 1870
    1.61, 0.10, -1.02, -1.28, -2.69, -3.24, -3.64, -4.54, -4.71, -5.11,
    // 1880
    -5.40, -5.42, -5.20, -5.46, -5.46, -5.79, -5.63, -5.64, -5.80, -5.66,
    // 1890
    -5.87, -6.01, -6.19, -6.64, -6.44, -6.47, -6.09, -5.76, -4.66, -3.74,
    // 1900
    -2.72, -1.54, -0.02, 1.24, 2.64, 3.86, 5.37, 6.14, 7.75, 9.13,
    // 1910
    10.46, 11.53, 13.36, 14.65, 16.01, 17.20, 18.24, 19.06, 20.25, 20.95,
    // 1920
    21.16, 22.25, 22.41, 23.03, 23.49, 23.62, 23.86, 24.49, 24.34, 24.08,
    // 1930
    24.02, 24.00, 23.87, 23.95, 23.86, 23.93, 23.73, 23.92, 23.96, 24.02,
    // 1940
    24.33, 24.83, 25.30, 25.70, 26.24, 26.77, 27.28, 27.78, 28.25, 28.71,
    // 1950
    29.15, 29.57, 29.97, 30.36, 30.72, 31.07, 31.35, 31.68, 32.18, 32.68,
    // 1960
    33.15, 33.59, 34.00, 34.47, 35.03, 35.73, 36.54, 37.43, 38.29, 39.20,
    // 1970
    40.18, 41.17, 42.23, 43.37, 44.49, 45.48, 46.46, 47.52, 48.53, 49.59,
    // 1980
    50.54, 51.38, 52.17, 52.96, 53.79, 54.34, 54.87, 55.32, 55.82, 56.30,
    // 1990
    56.86, 57.57, 58.31, 59.12, 59.98, 60.78, 61.63, 62.30, 62.97, 63.47,
    // 2000
    63.83, 64.09, 64.30, 64.47, 64.57, 64.69, 64.85, 65.15, 65.46, 65.78,
    // 2010 (2016–2019 are predictions made in 2015)
    66.07, 66.32, 66.60, 66.907, 67.281, 67.644, 68.01, 68.50, 69.00, 69.50,
];

/// ΔT in days for a UT Julian day, as JHora 8.0 calculates it.
pub fn jhora_delta_t_days(jd_ut: f64) -> f64 {
    let seconds = if jd_ut < ESPENAK_MEEUS_END { espenak_meeus(jd_ut) } else { from_table(jd_ut) };
    seconds / 86_400.0
}

/// The correction of the table values for the tidal acceleration of the ephemeris (before 1955 only).
fn adjust_for_tidal_acceleration(seconds: f64, year: f64) -> f64 {
    if year < 1955.0 {
        let b = year - 1955.0;
        seconds - 0.000_091 * (TIDAL_DE431 + 26.0) * b * b
    } else {
        seconds
    }
}

/// From 1633: Bessel interpolation (4th order) in the table. After the table: Stephenson (1997).
fn from_table(jd: f64) -> f64 {
    let year = 2000.0 + (jd - J2000) / 365.2425;
    let size = TABLE.len() as i64;
    if year <= f64::from(TABLE_END) {
        let floor = year.floor();
        let iy = floor as i64 - i64::from(TABLE_START);
        let at = |i: i64| TABLE[i as usize];
        let p = year - floor;
        let interpolate = || -> f64 {
            let mut answer = at(iy);
            if iy + 1 >= size {
                return answer;
            }
            answer += p * (at(iy + 1) - at(iy));
            if iy - 1 < 0 || iy + 2 >= size {
                return answer;
            }
            let mut d = [0.0f64; 5];
            for (k, slot) in (iy - 2..).zip(d.iter_mut()) {
                *slot = if k < 0 || k + 1 >= size { 0.0 } else { at(k + 1) - at(k) };
            }
            for i in 0..4 {
                d[i] = d[i + 1] - d[i];
            }
            let mut b = 0.25 * p * (p - 1.0);
            answer += b * (d[1] + d[2]);
            if iy + 2 >= size {
                return answer;
            }
            for i in 0..3 {
                d[i] = d[i + 1] - d[i];
            }
            b = 2.0 * b / 3.0;
            answer += (p - 0.5) * b * d[1];
            if iy - 2 < 0 || iy + 3 > size {
                return answer;
            }
            for i in 0..2 {
                d[i] = d[i + 1] - d[i];
            }
            b = 0.125 * b * (p + 1.0) * (p - 2.0);
            answer + b * (d[0] + d[1])
        };
        return adjust_for_tidal_acceleration(interpolate(), year);
    }
    // After the table: Stephenson (1997), with a transition over 100 years from the last table value.
    let b = 0.01 * (year - 1820.0);
    let mut answer = -20.0 + 31.0 * b * b;
    let end = f64::from(TABLE_END);
    if year <= end + 100.0 {
        let b2 = 0.01 * (end - 1820.0);
        let formula_at_end = -20.0 + 31.0 * b2 * b2;
        let gap = formula_at_end - TABLE[TABLE.len() - 1];
        answer += gap * (year - (end + 100.0)) * 0.01;
    }
    answer
}

/// Before 1633: the polynomials of Espenak & Meeus (2006); before −500 the long-term formula of Morrison & Stephenson.
fn espenak_meeus(jd: f64) -> f64 {
    let y = 2000.0 + (jd - J2000) / 365.2425;
    let answer = if y < -500.0 {
        let u = (y - 1820.0) / 100.0;
        -20.0 + 32.0 * u * u
    } else if y < 500.0 {
        let u = y / 100.0;
        (((((0.009_031_652_1 * u + 0.022_174_192) * u - 0.179_845_2) * u - 5.952_053) * u + 33.783_11) * u - 1014.41) * u + 10583.6
    } else if y < 1600.0 {
        let u = (y - 1000.0) / 100.0;
        (((((0.008_357_207_3 * u - 0.005_050_998) * u - 0.850_346_3) * u + 0.319_781) * u + 71.234_72) * u - 556.01) * u + 1574.2
    } else {
        let u = y - 1600.0;
        120.0 - 0.9808 * u - 0.01532 * u * u + u * u * u / 7129.0
    };
    adjust_for_tidal_acceleration(answer, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seconds_at_year(year: f64) -> f64 {
        jhora_delta_t_days(J2000 + (year - 2000.0) * 365.2425) * 86_400.0
    }

    #[test]
    fn table_values_at_the_start_of_a_year() {
        // At the start of a year the interpolation gives the table value (after 1955: no tidal correction).
        assert!((seconds_at_year(1990.0) - 56.86).abs() < 0.005);
        assert!((seconds_at_year(2019.0) - 69.50).abs() < 0.005);
    }

    #[test]
    fn continuous_at_the_end_of_the_table() {
        let before = seconds_at_year(2018.999);
        let after = seconds_at_year(2019.001);
        assert!((before - after).abs() < 0.01, "{before} {after}");
    }

    #[test]
    fn small_step_at_1633() {
        // The polynomial and the table do not meet exactly; the original code has the same small step.
        let before = jhora_delta_t_days(ESPENAK_MEEUS_END - 0.001) * 86_400.0;
        let after = jhora_delta_t_days(ESPENAK_MEEUS_END + 0.001) * 86_400.0;
        assert!((before - after).abs() < 3.0, "{before} {after}");
    }
}
