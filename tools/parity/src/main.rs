//! `parity`: compares the engine with JHora's answer key, field by field.
//!
//! Usage:
//!   parity --set <set folder> --ephe <ephemeris folder> [--show <n>] [--only <field prefix>]
//!
//! A set folder is made by `jhora-oracle` (`charts\`, `exports\`, `manifest.json`).
//! For a development set, the tool prints a table of pass rates and up to `--show` mismatches per field.
//! ⚠️ For a hold-out set (`manifest.json` has `"holdout": true`), it prints ONLY the table of pass rates:
//! no chart names, no values. Why: a fixer who sees the hold-out charts can overfit them.

mod rules;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use jhora_engine::chart::{Settings, calculate};
use jhora_engine::ephemeris::Ephemeris;
use jhora_engine::report::basic_fields;
use rules::Outcome;
use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
    holdout: bool,
}

#[derive(Default)]
struct Tally {
    exact: usize,
    within_one: usize,
    fail: usize,
    /// (chart id, JHora's text, the engine's text)
    examples: Vec<(String, String, String)>,
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("Error: {message}");
            ExitCode::from(2)
        }
    }
}

fn argument(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// The fields of JHora's export, by the field names of `jhora_engine::report`.
fn jhora_fields(export: &answer_key::BasicExport) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    for field in &export.fields {
        fields.insert(field.label.clone(), field.value.clone());
        // Lines with two values, for example "Venus (5 min sign: Aq)" or "Mars (Mahakala: Mars)".
        if let Some((lord, rest)) = field.value.split_once(" (") {
            let rest = rest.trim_end_matches(')');
            if let Some(sign) = rest.strip_prefix("5 min sign: ") {
                fields.insert(format!("{}.lord", field.label), lord.to_string());
                fields.insert(format!("{}.5 min sign", field.label), sign.to_string());
            } else if let Some(mahakala) = rest.strip_prefix("Mahakala: ") {
                fields.insert(format!("{}.lord", field.label), lord.to_string());
                fields.insert(format!("{}.mahakala", field.label), mahakala.to_string());
            }
        }
    }
    for row in &export.bodies {
        let name = row.name();
        fields.insert(format!("{name}.longitude"), row.longitude.clone());
        fields.insert(format!("{name}.nakshatra"), row.nakshatra.clone());
        fields.insert(format!("{name}.pada"), row.pada.clone());
        fields.insert(format!("{name}.rasi"), row.rasi.clone());
        fields.insert(format!("{name}.navamsa"), row.navamsa.clone());
        fields.insert(format!("{name}.retrograde"), if row.retrograde() { "R".into() } else { String::new() });
        fields.insert(format!("{name}.karaka"), row.karaka().unwrap_or("").to_string());
    }
    fields
}

fn run() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let set = PathBuf::from(argument(&args, "--set").ok_or("--set is missing")?);
    let ephe = PathBuf::from(argument(&args, "--ephe").ok_or("--ephe is missing")?);
    let show: usize = argument(&args, "--show").and_then(|n| n.parse().ok()).unwrap_or(3);
    let only = argument(&args, "--only");
    let manifest: Manifest = serde_json::from_slice(&fs::read(set.join("manifest.json")).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let holdout = manifest.holdout;
    let mut ephemeris = Ephemeris::new(&ephe).map_err(|e| e.to_string())?;
    if args.iter().any(|a| a == "--current-models") {
        ephemeris = ephemeris.with_compatibility(jhora_engine::ephemeris::Compatibility::Current);
    }
    let settings = Settings::default();

    let table = args.iter().any(|a| a == "--table") && !holdout;
    if table {
        println!("{:<10} {:>6} {:>5} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8}", "chart", "year", "cal", "Ayan", "Sun", "Moon", "Mars", "Saturn", "Rahu", "Lagna");
    }
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    // JHora fields that the engine does not give yet, with the number of charts that have them.
    let mut not_built: BTreeMap<String, usize> = BTreeMap::new();
    let mut charts = 0usize;
    let mut engine_errors: Vec<(String, String)> = Vec::new();
    for (id, chart_path, export_path) in charts_with_exports(&set)? {
        let birth = jhd::parse(&fs::read_to_string(&chart_path).map_err(|e| e.to_string())?).map_err(|e| format!("{id}: {e}"))?;
        let export_text = fs::read_to_string(&export_path).map_err(|e| e.to_string())?;
        let export = answer_key::parse_basic(&export_text).map_err(|e| format!("{id}: the export cannot be read: {e}"))?;
        let expected = jhora_fields(&export);
        charts += 1;
        let chart = match calculate(&ephemeris, &birth, &settings) {
            Ok(chart) => chart,
            Err(error) => {
                engine_errors.push((id.clone(), error.to_string()));
                continue;
            }
        };
        if table {
            print_row(&id, &birth, &chart, &expected);
        }
        if args.iter().any(|a| a == "--hora-table") && !holdout {
            let day = &chart.vedic_day;
            if let (Some(rise), Some(set), Some(next)) = (day.sunrise, day.sunset, day.next_sunrise) {
                let t = chart.jd_ut;
                let equal = 24.0 * (t - rise) / (next - rise);
                let (is_day, part) = if t < set { (true, (t - rise) / (set - rise)) } else { (false, (t - set) / (next - set)) };
                let weekday = jhora_engine::panchanga::calculate(&chart).weekday;
                // Local mean time (hours) and the civil weekday of the LMT date.
                let lmt_jd = t + birth.longitude_east / 360.0;
                let lmt_hours = ((lmt_jd + 0.5).fract()) * 24.0;
                let lmt_weekday = ((lmt_jd + 0.5).floor() as i64 + 1).rem_euclid(7);
                let sixteen = 16.0 * (t - rise) / (next - rise);
                let lat_jd = {
                    let swe = ephemeris.lock().map_err(|e| e.to_string())?;
                    lmt_jd + swe.equation_of_time(t).map_err(|e| e.to_string())?
                };
                let lat_hours = ((lat_jd + 0.5).fract()) * 24.0;
                let lat_weekday = ((lat_jd + 0.5).floor() as i64 + 1).rem_euclid(7);
                print!("{id}\tlat={lat_hours:.4}\tlatwd={lat_weekday}\t");
                println!(
                    "{id}\twd={weekday}\tday={}\teq={equal:.4}\tpart={part:.4}\tlmt={lmt_hours:.4}\tlmtwd={lmt_weekday}\tsixteen={sixteen:.4}\tH={}\tM={}\tK={}",
                    is_day as u8,
                    expected.get("Hora Lord").map_or("", String::as_str),
                    expected.get("Mahakala Hora").map_or("", String::as_str),
                    expected.get("Kaala Lord").map_or("", String::as_str)
                );
            }
        }
        if args.iter().any(|a| a == "--sun-table") && !holdout {
            let seconds = |text: Option<&String>| -> Option<f64> {
                let clock = text?.split(' ').next()?;
                let p: Vec<f64> = clock.split(':').filter_map(|x| x.parse().ok()).collect();
                (p.len() == 3).then(|| p[0] * 3600.0 + p[1] * 60.0 + p[2])
            };
            let ours = |m: &jhora_engine::chart::LocalMoment| m.hours * 3600.0;
            let diff = |a: Option<f64>, b: f64| a.map_or(f64::NAN, |a| ((b - a + 43_200.0).rem_euclid(86_400.0)) - 43_200.0);
            // JHora's sunrise from its Janma Ghatis (4 decimals = ±0.04 s), minus ours, in seconds.
            let from_ghatis = expected
                .get("Janma Ghatis")
                .and_then(|g| g.parse::<f64>().ok())
                .map_or(f64::NAN, |g| ((chart.jd_ut - g / 60.0) - chart.vedic_day.sunrise.unwrap_or(0.0)) * 86_400.0);
            println!(
                "{id:<10} lat {:>7.2} alt {:>5.0} year {:>6}  rise {:>7.2}  set {:>7.2}  ghatirise {:>8.3}",
                birth.latitude_north,
                birth.altitude_m,
                birth.year,
                diff(seconds(expected.get("Sunrise")), ours(&chart.sunrise_local)),
                diff(seconds(expected.get("Sunset")), ours(&chart.sunset_local)),
                from_ghatis
            );
        }
        let mut engine_fields = basic_fields(&chart);
        let mut expected = expected;
        if let Some(table) = answer_key::parse_dasa(&export_text, "Vimsottari Dasa") {
            let ours = jhora_engine::dasa::vimsottari_of(&ephemeris, &chart).map_err(|e| e.to_string())?;
            for (i, (theirs, mine)) in table.iter().zip(&ours).enumerate() {
                let md = i + 1;
                expected.insert(format!("Vimsottari.MD{md}.lord"), theirs.lord.clone());
                engine_fields.push(jhora_engine::report::ReportField {
                    name: format!("Vimsottari.MD{md}.lord"),
                    text: jhora_engine::dasa::VIMSOTTARI[mine.lord].0.to_string(),
                });
                for (j, ((lord, date), sub)) in theirs.sub_periods.iter().zip(&mine.sub_periods).enumerate() {
                    let key = format!("Vimsottari.MD{md}.AD{}", j + 1);
                    expected.insert(key.clone(), format!("{lord} {date}"));
                    let text = format!("{} {}", jhora_engine::dasa::VIMSOTTARI[sub.lord].0, jhora_engine::dasa::date_text(&sub.start_local));
                    engine_fields.push(jhora_engine::report::ReportField { name: key, text });
                }
            }
        }
        // The other dasas: one field per maha dasa name and per antardasa ("name date").
        let more = jhora_engine::more_dasas::all_of(&ephemeris, &chart).map_err(|e| e.to_string())?;
        for (key, dasa) in ["Moola", "Ashtottari", "Kalachakra", "Sudasa", "Narayana"].iter().zip(&more) {
            let title_start = if *key == "Sudasa" { "Sudasa (".to_string() } else { format!("{key} Dasa") };
            let Some(table) = answer_key::parse_dasa(&export_text, &title_start) else { continue };
            if let Some(line) = export_text.lines().find(|l| l.starts_with(&title_start)) {
                expected.insert(format!("{key}.title"), line.trim_end().trim_end_matches(':').to_string());
                engine_fields.push(jhora_engine::report::ReportField { name: format!("{key}.title"), text: dasa.title.clone() });
            }
            for (i, theirs) in table.iter().enumerate() {
                let md = i + 1;
                expected.insert(format!("{key}.MD{md}.lord"), theirs.lord.clone());
                let mine = dasa.periods.get(i);
                engine_fields.push(jhora_engine::report::ReportField {
                    name: format!("{key}.MD{md}.lord"),
                    text: mine.map_or("(none)".to_string(), |p| p.label.clone()),
                });
                for (j, (lord, date)) in theirs.sub_periods.iter().enumerate() {
                    let name = format!("{key}.MD{md}.AD{}", j + 1);
                    expected.insert(name.clone(), format!("{lord} {date}"));
                    let text = mine.and_then(|p| p.sub_periods.get(j)).map_or("(none)".to_string(), |sub| {
                        format!("{} {}", sub.label, jhora_engine::dasa::date_text(&sub.start_local))
                    });
                    engine_fields.push(jhora_engine::report::ReportField { name, text });
                }
            }
        }
        let jhora_ashtakavarga = answer_key::parse_ashtakavarga(&export_text);
        if !jhora_ashtakavarga.is_empty() {
            expected.extend(jhora_ashtakavarga);
            let ours = jhora_engine::ashtakavarga::calculate(&chart);
            for (name, text) in jhora_engine::ashtakavarga::report_fields(&ours) {
                engine_fields.push(jhora_engine::report::ReportField { name, text });
            }
        }
        for name in expected.keys() {
            let composite = expected.contains_key(&format!("{name}.lord"));
            if !composite && !engine_fields.iter().any(|f| &f.name == name) {
                *not_built.entry(generic_name(name)).or_default() += 1;
            }
        }
        for field in engine_fields {
            if only.as_ref().is_some_and(|prefix| !field.name.starts_with(prefix.as_str())) {
                continue;
            }
            let tally = tallies.entry(field.name.clone()).or_default();
            let Some(jhora_text) = expected.get(&field.name) else {
                tally.fail += 1;
                tally.examples.push((id.clone(), "(not in the export)".into(), field.text));
                continue;
            };
            match rules::compare(&field.name, jhora_text, &field.text) {
                Outcome::Exact => tally.exact += 1,
                Outcome::WithinOne => tally.within_one += 1,
                Outcome::Fail => {
                    tally.fail += 1;
                    tally.examples.push((id.clone(), jhora_text.clone(), field.text));
                }
            }
        }
    }

    // The 90 dasa fields of a chart are shown as two summary rows, so the table stays short.
    let mut grouped: BTreeMap<String, Tally> = BTreeMap::new();
    for (name, tally) in tallies {
        let group = if let Some(rest) = name.strip_prefix("Ashtakavarga.") {
            // One summary row for each ashtakavarga row: its 12 signs, and its 3 pindas.
            let (row, column) = rest.split_once('.').unwrap_or((rest, ""));
            if column.ends_with("Pinda") { format!("Ashtakavarga {row} pindas") } else { format!("Ashtakavarga {row} points") }
        } else if name.starts_with("Vimsottari.") {
            if name.ends_with(".lord") { "Vimsottari maha dasa lords".to_string() } else { "Vimsottari antardasa starts".to_string() }
        } else if let Some(key) = ["Moola", "Ashtottari", "Kalachakra", "Narayana", "Sudasa"].iter().find(|k| name.starts_with(&format!("{k}.MD"))) {
            if name.ends_with(".lord") { format!("{key} maha dasas") } else { format!("{key} antardasa starts") }
        } else {
            name
        };
        let target = grouped.entry(group).or_default();
        target.exact += tally.exact;
        target.within_one += tally.within_one;
        target.fail += tally.fail;
        target.examples.extend(tally.examples);
    }
    let tallies = grouped;
    println!("Set: {} charts{}", charts, if holdout { " (HOLD-OUT: pass rates only)" } else { "" });
    println!("{:<28} {:>7} {:>7} {:>7} {:>7}", "Field", "Pass %", "Exact %", "Fail", "Total");
    let mut all_pass = engine_errors.is_empty();
    for (name, tally) in &tallies {
        let total = tally.exact + tally.within_one + tally.fail;
        let pass = tally.exact + tally.within_one;
        all_pass &= tally.fail == 0;
        println!(
            "{name:<28} {:>7.2} {:>7.2} {:>7} {:>7}",
            100.0 * pass as f64 / total.max(1) as f64,
            100.0 * tally.exact as f64 / total.max(1) as f64,
            tally.fail,
            total
        );
    }
    if !engine_errors.is_empty() {
        println!("Engine errors: {} charts", engine_errors.len());
    }
    if only.is_none() && !not_built.is_empty() {
        println!("Not built yet (JHora has these fields; the engine does not calculate them):");
        let names: Vec<String> = not_built.iter().map(|(name, count)| format!("{name} ({count})")).collect();
        for chunk in names.chunks(6) {
            println!("  {}", chunk.join(", "));
        }
    }
    if !holdout {
        for (name, tally) in &tallies {
            for (id, expected, actual) in tally.examples.iter().take(show) {
                println!("  {name}  {id}: JHora \"{expected}\"  engine \"{actual}\"");
            }
        }
        for (id, error) in engine_errors.iter().take(show) {
            println!("  engine error  {id}: {error}");
        }
    }
    Ok(all_pass)
}

/// For the "not built" list: the body-table fields of one body are shown as one name, for example "Maandi.*".
fn generic_name(name: &str) -> String {
    match name.split_once('.') {
        Some((body, column)) if ["longitude", "nakshatra", "pada", "rasi", "navamsa", "retrograde", "karaka"].contains(&column) => {
            format!("{body}.*")
        }
        _ => name.to_string(),
    }
}

/// One line of the diagnosis table: engine minus JHora, in arc seconds.
fn print_row(id: &str, birth: &jhd::BirthData, chart: &jhora_engine::chart::Chart, expected: &BTreeMap<String, String>) {
    use jhora_engine::chart::BodyId;
    let circle = 360.0 * 3600.0;
    let diff = |ours: f64, theirs: Option<i64>| -> String {
        match theirs {
            Some(units) => {
                let d = (ours * 3600.0 - units as f64 / 100.0).rem_euclid(circle);
                let d = if d > circle / 2.0 { d - circle } else { d };
                format!("{d:>8.2}")
            }
            None => format!("{:>8}", "?"),
        }
    };
    let ayanamsa_units = expected.get("Ayanamsa").and_then(|t| {
        let mut p = t.split('-');
        let d: i64 = p.next()?.parse().ok()?;
        let m: i64 = p.next()?.parse().ok()?;
        let (s, h) = p.next()?.split_once('.')?;
        Some(((d * 60 + m) * 60 + s.parse::<i64>().ok()?) * 100 + h.parse::<i64>().ok()?)
    });
    let body = |b: BodyId| diff(chart.body(b).longitude, expected.get(&format!("{}.longitude", b.name())).and_then(|t| answer_key::parse_longitude(t)));
    println!(
        "{id:<10} {:>6} {:>5} {} {} {} {} {} {} {}",
        birth.year,
        if birth.calendar == jhd::Calendar::Julian { "Jul" } else { "Greg" },
        diff(jhora_engine::zodiac::normalize(chart.ayanamsa), ayanamsa_units),
        body(BodyId::Sun),
        body(BodyId::Moon),
        body(BodyId::Mars),
        body(BodyId::Saturn),
        body(BodyId::Rahu),
        body(BodyId::Lagna)
    );
}

/// (id, `.jhd` path, export path) for every chart that has a complete export. Sorted by id.
fn charts_with_exports(set: &Path) -> Result<Vec<(String, PathBuf, PathBuf)>, String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(set.join("charts")).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let Some(id) = path.file_stem().map(|s| s.to_string_lossy().to_string()) else { continue };
        let export = set.join("exports").join(format!("{id}.complete.txt"));
        if export.is_file() {
            out.push((id, path, export));
        }
    }
    out.sort();
    Ok(out)
}
