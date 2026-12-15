//! Reads the text that JHora puts on the clipboard with "Edit > Copy basic calculations" (32982)
//! and "Copy complete calculations" (32983). This text is the answer key of Jhora Studio.
//!
//! This crate keeps every value as JHora's own text. It does no astrology maths and has no Windows code.
//! The reader of the basic part follows the export reader of the sister project Jhora Kundli.

use std::fmt;

use serde::Serialize;

/// The part of an export above the ASCII charts: title, "Label: value" lines and the body table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BasicExport {
    /// The first title line, for example "Natal Chart".
    pub title: String,
    /// The "Label: value" lines above the body table, in JHora's order.
    pub fields: Vec<Field>,
    /// The rows of the body table, in JHora's order.
    pub bodies: Vec<BodyRow>,
}

/// One "Label: value" line of the export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Field {
    pub label: String,
    /// JHora's text. A continuation line (for example the city line of "Place") is added after a line break.
    pub value: String,
}

/// One row of the body table. Each value is JHora's text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BodyRow {
    /// For example "Mercury (R) - DK": the body, the retrograde mark and the chara karaka.
    pub label: String,
    pub longitude: String,
    pub nakshatra: String,
    pub pada: String,
    pub rasi: String,
    pub navamsa: String,
}

impl BodyRow {
    /// The body name without the retrograde mark and the chara karaka, for example "Mercury".
    pub fn name(&self) -> &str {
        let without_karaka = self.label.split(" - ").next().unwrap_or(&self.label);
        without_karaka.trim_end_matches(" (R)").trim()
    }

    pub fn retrograde(&self) -> bool {
        self.label.split(" - ").next().is_some_and(|b| b.ends_with(" (R)"))
    }

    /// The chara karaka, for example "AK". `None` if the row has none.
    pub fn karaka(&self) -> Option<&str> {
        self.label.split_once(" - ").map(|(_, k)| k.trim())
    }
}

/// The reason why the text is not an export that this crate can read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// The line number in the export (1 = the first line).
    pub line: usize,
    pub reason: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for ParseError {}

impl BasicExport {
    /// Returns the value of the first field with this label.
    pub fn field(&self, label: &str) -> Option<&str> {
        self.fields.iter().find(|f| f.label == label).map(|f| f.value.as_str())
    }

    /// Returns the first body row with this name (without the retrograde mark and karaka).
    pub fn body(&self, name: &str) -> Option<&BodyRow> {
        self.bodies.iter().find(|b| b.name() == name)
    }
}

const BODY_COLUMNS: [&str; 6] = ["Body", "Longitude", "Nakshatra", "Pada", "Rasi", "Navamsa"];

/// Reads the basic part of an export (basic or complete).
///
/// Line 1 is the path of the `.jhd` file. It is not read, because it can contain private data.
/// If one line is not in the expected form, the result is an error. Why: a wrong value that looks right is the worst outcome.
pub fn parse_basic(text: &str) -> Result<BasicExport, ParseError> {
    let lines: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let mut index = 1;
    while index < lines.len() && lines[index].trim().is_empty() {
        index += 1;
    }
    let title = lines
        .get(index)
        .map(|l| l.trim().to_string())
        .filter(|t| !t.is_empty())
        .ok_or_else(|| error(index, "the title line is missing"))?;
    index += 1;

    let mut fields: Vec<Field> = Vec::new();
    let header_index = loop {
        let Some(line) = lines.get(index) else {
            return Err(error(index, "the body table is missing"));
        };
        if is_body_header(line) {
            break index;
        }
        if line.trim().is_empty() {
            // An empty line ends a block of fields. Nothing to keep.
        } else if line.starts_with(char::is_whitespace) {
            let last = fields.last_mut().ok_or_else(|| error(index, "a continuation line comes before the first field"))?;
            last.value.push('\n');
            last.value.push_str(line.trim());
        } else {
            let (label, value) = line.split_once(':').ok_or_else(|| error(index, "the line has no \"Label:\" part"))?;
            fields.push(Field { label: label.trim().to_string(), value: value.trim().to_string() });
        }
        index += 1;
    };

    let starts = column_starts(lines[header_index]).ok_or_else(|| error(header_index, "the body table header is not in the expected form"))?;
    let mut index = header_index + 1;
    while index < lines.len() && lines[index].trim().is_empty() {
        index += 1;
    }
    let mut bodies = Vec::new();
    while index < lines.len() && !lines[index].trim().is_empty() {
        bodies.push(parse_body_row(lines[index], &starts).map_err(|reason| error(index, &reason))?);
        index += 1;
    }
    if bodies.is_empty() {
        return Err(error(index, "the body table has no rows"));
    }
    Ok(BasicExport { title, fields, bodies })
}

fn error(index: usize, reason: &str) -> ParseError {
    ParseError { line: index + 1, reason: reason.to_string() }
}

fn is_body_header(line: &str) -> bool {
    line.split_whitespace().eq(BODY_COLUMNS)
}

/// Returns the character position where each column title starts.
fn column_starts(header: &str) -> Option<[usize; 6]> {
    let chars: Vec<char> = header.chars().collect();
    let mut starts = [0usize; 6];
    let mut from = 0;
    for (slot, title) in starts.iter_mut().zip(BODY_COLUMNS) {
        let title: Vec<char> = title.chars().collect();
        let found = (from..chars.len()).find(|&i| chars[i..].starts_with(&title))?;
        *slot = found;
        from = found + title.len();
    }
    Some(starts)
}

/// Cuts a row at the column positions of the header, then checks the form of each value.
/// The longitude is right-aligned, so it ends before the "Nakshatra" column.
fn parse_body_row(line: &str, starts: &[usize; 6]) -> Result<BodyRow, String> {
    let chars: Vec<char> = line.chars().collect();
    let cell = |from: usize, to: Option<usize>| -> String {
        let end = to.unwrap_or(chars.len()).min(chars.len());
        let begin = from.min(end);
        chars[begin..end].iter().collect::<String>().trim().to_string()
    };
    let row = BodyRow {
        label: cell(0, Some(starts[1])),
        longitude: cell(starts[1], Some(starts[2])),
        nakshatra: cell(starts[2], Some(starts[3])),
        pada: cell(starts[3], Some(starts[4])),
        rasi: cell(starts[4], Some(starts[5])),
        navamsa: cell(starts[5], None),
    };
    if row.label.is_empty() {
        return Err("the body name is empty".into());
    }
    if parse_longitude(&row.longitude).is_none() {
        return Err(format!("\"{}\" is not a longitude in the form 16 Pi 29' 49.94\"", row.longitude));
    }
    if row.nakshatra.is_empty() || row.nakshatra.contains(' ') {
        return Err(format!("\"{}\" is not a nakshatra abbreviation", row.nakshatra));
    }
    if !(row.pada.len() == 1 && row.pada.chars().all(|c| ('1'..='4').contains(&c))) {
        return Err(format!("\"{}\" is not a pada from 1 to 4", row.pada));
    }
    if sign_index(&row.rasi).is_none() || sign_index(&row.navamsa).is_none() {
        return Err(format!("\"{}\" or \"{}\" is not a sign abbreviation", row.rasi, row.navamsa));
    }
    Ok(row)
}

/// One maha dasa of a dasa table of the complete export: its lord and its sub-periods (lord, start date).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DasaPeriod {
    pub lord: String,
    pub sub_periods: Vec<(String, String)>,
}

/// Reads a dasa table of the complete export, for example the one under "Vimsottari Dasa ():".
/// `title_start` is the start of its title line. `None` if the export has no such table.
///
/// The form: a line that starts with the maha dasa lord, then pairs "lord YYYY-MM-DD" (also on the
/// indented lines after it). The first sub-period of each maha dasa starts at the maha dasa start.
pub fn parse_dasa(text: &str, title_start: &str) -> Option<Vec<DasaPeriod>> {
    let lines: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let title = lines.iter().position(|l| l.starts_with(title_start))?;
    let mut periods: Vec<DasaPeriod> = Vec::new();
    for line in lines.iter().skip(title + 1) {
        if line.trim().is_empty() {
            if periods.is_empty() {
                continue;
            }
            break;
        }
        // A Kalachakra name has two words, for example "Pi (Sata1)": join them.
        let mut words: Vec<String> = Vec::new();
        for word in line.split_whitespace() {
            match words.last_mut() {
                Some(last) if word.starts_with('(') => {
                    last.push(' ');
                    last.push_str(word);
                }
                _ => words.push(word.to_string()),
            }
        }
        if !line.starts_with(char::is_whitespace) {
            let lord = words.remove(0);
            periods.push(DasaPeriod { lord, sub_periods: Vec::new() });
        }
        let current = periods.last_mut()?;
        for pair in words.chunks(2) {
            if let [lord, date] = pair {
                current.sub_periods.push((lord.clone(), date.clone()));
            }
        }
    }
    Some(periods)
}

/// Reads the block "Ashtakavarga of Rasi Chart:" of the complete export as named fields, with JHora's text:
/// `Ashtakavarga.<row>.<sign>` (for example `Ashtakavarga.Su.Ar` = `4`, without the "*" mark) and
/// `Ashtakavarga.<row>.<pinda>` (`Sodhya Pinda`, `Rasi Pinda`, `Graha Pinda`). Empty if the export has no such block.
pub fn parse_ashtakavarga(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let Some(title) = lines.iter().position(|l| l.starts_with("Ashtakavarga of Rasi Chart:")) else {
        return Vec::new();
    };
    let mut fields = Vec::new();
    let mut pinda_names: Vec<&str> = Vec::new();
    let mut blank_lines = 0;
    for line in lines.iter().skip(title + 1) {
        if line.trim().is_empty() {
            blank_lines += 1;
            if blank_lines > 2 {
                break;
            }
            continue;
        }
        if line.contains("Pinda") {
            pinda_names = ["Sodhya Pinda", "Rasi Pinda", "Graha Pinda"].into_iter().filter(|n| line.contains(n)).collect();
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((row, values)) = words.split_first() else { continue };
        if !["As", "Su", "Mo", "Ma", "Me", "Ju", "Ve", "Sa"].contains(row) {
            continue;
        }
        if values.len() == 12 && pinda_names.is_empty() {
            for (sign, value) in SIGNS.iter().zip(values) {
                fields.push((format!("Ashtakavarga.{row}.{sign}"), value.trim_end_matches('*').to_string()));
            }
        } else if values.len() == pinda_names.len() {
            for (name, value) in pinda_names.iter().zip(values) {
                fields.push((format!("Ashtakavarga.{row}.{name}"), value.to_string()));
            }
        }
    }
    fields
}

pub const SIGNS: [&str; 12] = ["Ar", "Ta", "Ge", "Cn", "Le", "Vi", "Li", "Sc", "Sg", "Cp", "Aq", "Pi"];

/// 0 = Aries.
pub fn sign_index(text: &str) -> Option<usize> {
    SIGNS.iter().position(|s| *s == text)
}

/// Reads a body-table longitude, for example `16 Pi 29' 49.94"`, as hundredths of an arc second
/// from 0° Aries. Why integers: the comparison of "one unit in the last printed digit" must be exact.
pub fn parse_longitude(text: &str) -> Option<i64> {
    let parts: Vec<&str> = text.split(' ').collect();
    let [degrees, sign, minutes, seconds] = parts.as_slice() else {
        return None;
    };
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let minutes = minutes.strip_suffix('\'').filter(|m| m.len() == 2 && digits(m))?;
    let (whole, part) = seconds.strip_suffix('"').and_then(|s| s.split_once('.'))?;
    if !(whole.len() == 2 && digits(whole) && part.len() == 2 && digits(part) && (1..=2).contains(&degrees.len()) && digits(degrees)) {
        return None;
    }
    let sign = sign_index(sign)? as i64;
    let degrees: i64 = degrees.parse().ok()?;
    let minutes: i64 = minutes.parse().ok()?;
    let whole: i64 = whole.parse().ok()?;
    let part: i64 = part.parse().ok()?;
    if degrees >= 30 || minutes >= 60 || whole >= 60 {
        return None;
    }
    Some(((sign * 30 + degrees) * 3600 + minutes * 60 + whole) * 100 + part)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "<chart path>\r\n\r\nNatal Chart\r\n\r\nDate:          January 1, 1990\r\nTime:          12:00:00\r\nPlace:         80 E 16' 43\", 13 N 05' 16\"\r\n               TestChennai, India\r\n\r\nAyanamsa:      23-42-06.50\r\nSidereal Time: 18:33:44\r\n\r\nBody                    Longitude        Nakshatra Pada Rasi Navamsa\r\n\r\nLagna                   16 Pi 29' 49.94\" UBha      4    Pi   Sc\r\nMercury (R) - DK         2 Cp 01' 44.14\" USha      2    Cp   Cp\r\nKetu                    24 Cn 44' 31.29\" Asre      3    Cn   Aq\r\n\r\nChara karaka Planet  Meaning of portfolio\r\n";

    #[test]
    fn reads_fields_and_bodies() {
        let export = parse_basic(SAMPLE).unwrap();
        assert_eq!(export.title, "Natal Chart");
        assert_eq!(export.field("Place"), Some("80 E 16' 43\", 13 N 05' 16\"\nTestChennai, India"));
        assert_eq!(export.field("Ayanamsa"), Some("23-42-06.50"));
        let mercury = export.body("Mercury").unwrap();
        assert!(mercury.retrograde());
        assert_eq!(mercury.karaka(), Some("DK"));
        assert_eq!(mercury.longitude, "2 Cp 01' 44.14\"");
        assert_eq!(export.body("Ketu").unwrap().karaka(), None);
        assert_eq!(export.bodies.len(), 3);
    }

    #[test]
    fn reads_a_longitude_as_hundredths_of_a_second() {
        assert_eq!(parse_longitude("16 Pi 29' 49.94\""), Some(((11 * 30 + 16) * 3600 + 29 * 60 + 49) * 100 + 94));
        assert_eq!(parse_longitude("0 Ar 00' 00.00\""), Some(0));
        assert_eq!(parse_longitude("16 Pi 29' 49.9\""), None);
        assert_eq!(parse_longitude("31 Pi 29' 49.94\""), None);
    }

    #[test]
    fn reads_the_ashtakavarga_block() {
        let text = "Ashtakavarga of Rasi Chart:\r\n\r\n      Ar  Ta  Ge  Cn  Le  Vi  Li  Sc  Sg  Cp  Aq  Pi\r\nAs   5   5   2*  4   4   4   4   6   3   6   3   3 \r\n\r\n      Sodhya Pinda  Rasi Pinda  Graha Pinda\r\nAs           143          85           58\r\n\r\nPlanet  Shadbala\r\n";
        let fields = parse_ashtakavarga(text);
        assert_eq!(fields.len(), 15);
        assert_eq!(fields[2], ("Ashtakavarga.As.Ge".to_string(), "2".to_string()));
        assert_eq!(fields[12], ("Ashtakavarga.As.Sodhya Pinda".to_string(), "143".to_string()));
        assert_eq!(fields[14], ("Ashtakavarga.As.Graha Pinda".to_string(), "58".to_string()));
    }
}
