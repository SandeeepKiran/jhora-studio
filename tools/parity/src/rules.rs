//! The pass rules. Written before the first comparison (maintainer's decision, 2026-11-04):
//! - Names, signs, nakshatras, padas, dates and other words: the same text.
//! - Counts (ashtakavarga points and pindas): the same text only (added 2026-12-14; stricter, not wider).
//! - Numbers (longitudes to 0.01″, percentages, times): the same text, or 1 unit in the last printed digit.
//! - Every result also says if the text is exactly the same, so the exact-match rate is reported separately.
//!
//! ⚠️ Never widen a rule to make a test pass (`AGENTS.md` §8).

/// The result of one comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Exact,
    /// Not the same text, but within 1 unit of the last printed digit.
    WithinOne,
    Fail,
}

/// Compares JHora's text (`expected`) with the engine's text (`actual`) for the field `name`.
pub fn compare(name: &str, expected: &str, actual: &str) -> Outcome {
    if expected == actual {
        return Outcome::Exact;
    }
    // Ashtakavarga points and pindas are counts, not measurements: only the same text passes.
    if name.starts_with("Ashtakavarga.") {
        return Outcome::Fail;
    }
    let within_one = if name.ends_with(".longitude") {
        circular_within_one(answer_key::parse_longitude(expected), answer_key::parse_longitude(actual), 360 * 3600 * 100)
    } else if name == "Ayanamsa" {
        circular_within_one(parse_ayanamsa(expected), parse_ayanamsa(actual), 360 * 3600 * 100)
    } else if matches!(name, "Sidereal Time" | "Sunrise" | "Sunset") {
        let (time_a, rest_a) = split_clock(expected);
        let (time_b, rest_b) = split_clock(actual);
        rest_a == rest_b && circular_within_one(time_a, time_b, 86_400)
    } else {
        numbers_within_one(expected, actual)
    };
    if within_one { Outcome::WithinOne } else { Outcome::Fail }
}

fn circular_within_one(a: Option<i64>, b: Option<i64>, circle: i64) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            let diff = (a - b).rem_euclid(circle);
            diff.min(circle - diff) <= 1
        }
        _ => false,
    }
}

/// `23-42-06.50` as hundredths of an arc second.
fn parse_ayanamsa(text: &str) -> Option<i64> {
    let mut parts = text.split('-');
    let degrees: i64 = parts.next()?.parse().ok()?;
    let minutes: i64 = parts.next()?.parse().ok()?;
    let (whole, part) = parts.next()?.split_once('.')?;
    if parts.next().is_some() || part.len() != 2 {
        return None;
    }
    Some(((degrees * 60 + minutes) * 60 + whole.parse::<i64>().ok()?) * 100 + part.parse::<i64>().ok()?)
}

/// `6:34:56 (November 24)` as (seconds, the rest of the text).
fn split_clock(text: &str) -> (Option<i64>, &str) {
    let (clock, rest) = text.split_once(' ').unwrap_or((text, ""));
    let parts: Vec<&str> = clock.split(':').collect();
    let seconds = match parts.as_slice() {
        [h, m, s] => (|| Some(h.parse::<i64>().ok()? * 3600 + m.parse::<i64>().ok()? * 60 + s.parse::<i64>().ok()?))(),
        _ => None,
    };
    (seconds, rest)
}

/// A token of a text: a number with its count of decimals, or other characters.
#[derive(Debug, PartialEq)]
enum Token {
    Number { units: i64, decimals: usize },
    Other(String),
}

fn tokens(text: &str) -> Vec<Token> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index].is_ascii_digit() {
            let start = index;
            while index < chars.len() && chars[index].is_ascii_digit() {
                index += 1;
            }
            let mut decimals = 0;
            if index + 1 < chars.len() && chars[index] == '.' && chars[index + 1].is_ascii_digit() {
                index += 1;
                while index < chars.len() && chars[index].is_ascii_digit() {
                    index += 1;
                    decimals += 1;
                }
            }
            let digits: String = chars[start..index].iter().filter(|c| c.is_ascii_digit()).collect();
            match digits.parse::<i64>() {
                Ok(units) => out.push(Token::Number { units, decimals }),
                Err(_) => out.push(Token::Other(digits)),
            }
        } else {
            let start = index;
            while index < chars.len() && !chars[index].is_ascii_digit() {
                index += 1;
            }
            out.push(Token::Other(chars[start..index].iter().collect()));
        }
    }
    out
}

/// All words are the same, and every number with decimals differs by 1 unit of its last digit or less.
/// A whole number in a text (a day, a year, a pada) is a word: it must be the same.
fn numbers_within_one(expected: &str, actual: &str) -> bool {
    let (a, b) = (tokens(expected), tokens(actual));
    a.len() == b.len()
        && a.iter().zip(&b).all(|pair| match pair {
            (Token::Number { units: x, decimals: dx }, Token::Number { units: y, decimals: dy }) => {
                dx == dy && if *dx == 0 { x == y } else { (x - y).abs() <= 1 }
            }
            (x, y) => x == y,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longitudes_carry_over_minutes_and_signs() {
        assert_eq!(compare("Sun.longitude", "29 Pi 59' 59.99\"", "0 Ar 00' 00.00\""), Outcome::WithinOne);
        assert_eq!(compare("Sun.longitude", "16 Sg 52' 52.77\"", "16 Sg 52' 52.79\""), Outcome::Fail);
        assert_eq!(compare("Sun.longitude", "16 Sg 52' 52.77\"", "16 Sg 52' 52.77\""), Outcome::Exact);
    }

    #[test]
    fn percentages_and_words() {
        assert_eq!(compare("Tithi", "Sukla Panchami (Ju) (86.67% left)", "Sukla Panchami (Ju) (86.68% left)"), Outcome::WithinOne);
        assert_eq!(compare("Tithi", "Sukla Panchami (Ju) (86.67% left)", "Sukla Shashthi (Ju) (86.67% left)"), Outcome::Fail);
        assert_eq!(compare("Nakshatra", "Dhanishtha (Ma) (1.39% left)", "Dhanishtha (Ma) (1.4% left)"), Outcome::Fail);
    }

    #[test]
    fn clocks_and_ayanamsa() {
        assert_eq!(compare("Sunrise", "6:59:59", "7:00:00"), Outcome::WithinOne);
        assert_eq!(compare("Sunrise", "17:30:00 (November 24)", "17:30:01 (November 24)"), Outcome::WithinOne);
        assert_eq!(compare("Sunrise", "6:34:56", "6:34:58"), Outcome::Fail);
        assert_eq!(compare("Ayanamsa", "23-42-06.50", "23-42-06.49"), Outcome::WithinOne);
        assert_eq!(compare("Ayanamsa", "359-59-59.99", "0-00-00.00"), Outcome::WithinOne);
    }

    #[test]
    fn a_date_is_words() {
        // A date or a year is a whole number: a difference of 1 is a different day, so it must fail.
        assert_eq!(compare("Date", "January 1, 1990", "January 2, 1990"), Outcome::Fail);
        assert_eq!(compare("Pada", "2", "3"), Outcome::Fail);
    }
}
