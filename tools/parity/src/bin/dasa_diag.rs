//! `dasa_diag`: development-set diagnosis of the Moola, Narayana and Sudasa dasas.
//!
//! Usage: `dasa_diag <set folder> <ephemeris folder> <Moola|Narayana|Sudasa> [mode]`
//! - no mode: each chart whose maha dasa order differs from JHora, with the signs and degrees of the bodies.
//! - `--antar`: also the charts whose antardasa signs differ (one line per maha dasa).
//! - `--rows`: one CSV row per maha dasa: the features of the antardasa rule and JHora's start and direction.
//! - `--years`: one CSV row per maha dasa: JHora's length and ours, in years.
//! - `--sud`: Sudasa only: the Sree Lagna sign and the start and direction of each group (`--explain`: rule values).
//! - `--lords`: the two lords of Scorpio and Aquarius, their features and the lord that JHora uses.
//!
//! ⚠️ It refuses a hold-out set. Why: a fixer who sees the hold-out charts can overfit them (`AGENTS.md` §8).
use std::fs;
use std::path::PathBuf;

use jhora_engine::chart::{BodyId, Settings, calculate};
use jhora_engine::ephemeris::Ephemeris;
use jhora_engine::rasi_strength::{Dignity, PLANETS, Strength, dignity, lords, short_name, sign_of_body};

const SIGNS: [&str; 12] = ["Ar", "Ta", "Ge", "Cn", "Le", "Vi", "Li", "Sc", "Sg", "Cp", "Aq", "Pi"];

fn sign_index(text: &str) -> Option<usize> {
    SIGNS.iter().position(|s| *s == text)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("Usage: dasa_diag <set folder> <ephemeris folder> <Moola|Narayana|Sudasa> [mode]");
        std::process::exit(2);
    }
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let set = PathBuf::from(&args[0]);
    let ephemeris = Ephemeris::new(PathBuf::from(&args[1])).expect("the ephemeris folder cannot be read");
    let which = args[2].as_str();
    let manifest = fs::read_to_string(set.join("manifest.json")).expect("manifest.json is missing");
    if manifest.replace(' ', "").contains("\"holdout\":true") {
        eprintln!("This is a hold-out set. dasa_diag works on development sets only.");
        std::process::exit(2);
    }
    let (index, title) = match which {
        "Moola" => (0, "Moola Dasa"),
        "Sudasa" => (3, "Sudasa ("),
        _ => (4, "Narayana Dasa"),
    };
    let mut paths: Vec<PathBuf> = fs::read_dir(set.join("charts"))
        .expect("the charts folder cannot be read")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "jhd"))
        .collect();
    paths.sort();
    let (mut differ, mut total) = (0, 0);
    for chart_path in paths {
        let id = chart_path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let Ok(text) = fs::read_to_string(set.join("exports").join(format!("{id}.complete.txt"))) else { continue };
        let Ok(birth) = jhd::parse(&fs::read_to_string(&chart_path).unwrap_or_default()) else { continue };
        let Ok(chart) = calculate(&ephemeris, &birth, &Settings::default()) else { continue };
        let Ok(more) = jhora_engine::more_dasas::all_of(&ephemeris, &chart) else { continue };
        let Some(table) = answer_key::parse_dasa(&text, title) else { continue };
        let mine = &more[index].periods;
        let theirs: Vec<String> = table.iter().map(|p| p.lord.clone()).collect();
        let ours: Vec<String> = mine.iter().map(|p| p.label.clone()).collect();
        total += 1;
        let strength = Strength::new(&chart);
        let place = |b: BodyId| SIGNS[sign_of_body(&chart, b)];

        if has("--rows") {
            for (t, o) in table.iter().zip(mine) {
                let Some(sign) = sign_index(&t.lord) else { continue };
                if t.sub_periods.len() < 2 {
                    continue;
                }
                let (Some(first), Some(second)) = (sign_index(&t.sub_periods[0].0), sign_index(&t.sub_periods[1].0)) else { continue };
                let seventh = (sign + 6) % 12;
                let has_body = |s: usize, b: BodyId| u8::from(strength.contains(s, b));
                let ruler = strength.stronger(sign, seventh);
                println!(
                    "ROW,{id},{},{},{},{},{},{},{},{},{},{},{}",
                    t.lord,
                    ruler == sign,
                    has_body(sign, BodyId::Saturn),
                    has_body(seventh, BodyId::Saturn),
                    has_body(sign, BodyId::Ketu),
                    has_body(seventh, BodyId::Ketu),
                    SIGNS[first],
                    u8::from(second == (first + 1) % 12),
                    o.sub_periods.first().map_or("", |x| x.label.as_str()),
                    strength.occupants(sign).len(),
                    strength.occupants(seventh).len()
                );
            }
            continue;
        }
        if has("--years") {
            // JHora prints dates only: the length is the difference of two start dates (AD dates only).
            let year = |t: &str| -> Option<f64> {
                let p: Vec<f64> = t.split('-').filter_map(|x| x.parse().ok()).collect();
                (p.len() == 3).then(|| p[0] + (p[1] - 1.0) / 12.0 + (p[2] - 1.0) / 365.25)
            };
            for i in 0..table.len().saturating_sub(1).min(mine.len()) {
                let (Some(a), Some(b)) = (year(&table[i].sub_periods[0].1), year(&table[i + 1].sub_periods[0].1)) else { continue };
                let name = &table[i].lord;
                let feature = if let Some(sign) = sign_index(name) {
                    let lord = strength.lord(sign);
                    format!("{},{},{},{:?}", short_name(lord), place(lord), strength.occupants(sign).len(), dignity(&chart, lord))
                } else if let Some((p, _)) = PLANETS.iter().find(|(_, n)| n == name) {
                    format!("{},{},0,{:?}", name, place(*p), dignity(&chart, *p))
                } else {
                    continue;
                };
                let ours_years = (mine[i].end - mine[i].start) / 365.2422;
                println!("YR,{id},{name},{:.0},{:.0},{feature},{}", b - a, ours_years, u8::from(mine[i].label == *name));
            }
            continue;
        }
        if has("--sud") {
            let sree = jhora_engine::special::calculate(&chart, chart.sun_at_sunrise)
                .into_iter()
                .find(|p| p.name == "Sree Lagna")
                .map_or(0.0, |p| p.longitude);
            let sree_sign = jhora_engine::zodiac::sign_of(sree);
            let j: Vec<usize> = theirs.iter().filter_map(|t| sign_index(t)).collect();
            let o: Vec<usize> = ours.iter().filter_map(|t| sign_index(t)).collect();
            let mut line = format!(
                "SUD,{id},{},{:.2},{}{}",
                SIGNS[sree_sign],
                sree.rem_euclid(30.0),
                u8::from(sign_of_body(&chart, BodyId::Saturn) == sree_sign),
                u8::from(sign_of_body(&chart, BodyId::Ketu) == sree_sign)
            );
            for g in 0..3 {
                if j.len() < 4 * g + 2 || o.len() < 4 * g + 2 {
                    continue;
                }
                let forwards = |v: &[usize]| u8::from((v[4 * g + 1] + 12 - v[4 * g]) % 12 == 3);
                line += &format!(",{},{},{},{}", SIGNS[j[4 * g]], forwards(&j), SIGNS[o[4 * g]], forwards(&o));
            }
            println!("{line}");
            if has("--explain") {
                for g in 0..3 {
                    for k in 0..4 {
                        let s = (sree_sign + g + 3 * k) % 12;
                        println!("  g{g} {} {}", SIGNS[s], strength.explain(s));
                    }
                }
            }
            continue;
        }
        if has("--lords") {
            let mut seen = std::collections::BTreeSet::new();
            for t in &table {
                let (Some(sign), Some(first)) = (sign_index(&t.lord), t.sub_periods.first().and_then(|s| sign_index(&s.0))) else { continue };
                for dual in [7usize, 10] {
                    if (sign != dual && (sign + 6) % 12 != dual) || !seen.insert(dual) {
                        continue;
                    }
                    let both = lords(dual);
                    let at: Vec<usize> = both.iter().map(|l| sign_of_body(&chart, *l)).collect();
                    let pick = if at[0] == first && at[1] != first {
                        "A"
                    } else if at[1] == first && at[0] != first {
                        "B"
                    } else {
                        "?"
                    };
                    let feature = |i: usize| {
                        format!(
                            "{},{},{},{},{:.3},{}",
                            SIGNS[at[i]],
                            strength.occupants(at[i]).len(),
                            u8::from(dignity(&chart, both[i]) == Dignity::Exalted),
                            at[i] % 3,
                            chart.body(both[i]).longitude.rem_euclid(30.0),
                            u8::from(at[i] == dual)
                        )
                    };
                    println!(
                        "LORD,{id},{},{pick},{},{},{},{}",
                        SIGNS[dual],
                        feature(0),
                        feature(1),
                        strength.compare(at[0], at[1]) as i8,
                        place(strength.lord(dual))
                    );
                }
            }
            continue;
        }

        let n = theirs.len().min(ours.len());
        let maha_differs = theirs[..n] != ours[..n];
        let antar_differs = table
            .iter()
            .zip(mine)
            .any(|(t, o)| t.sub_periods.iter().map(|s| &s.0).ne(o.sub_periods.iter().map(|s| &s.label)));
        if !maha_differs && !(has("--antar") && antar_differs) {
            continue;
        }
        differ += 1;
        let bodies: Vec<String> = PLANETS
            .iter()
            .map(|(p, _)| format!("{}:{}{:.0}", short_name(*p), place(*p), chart.body(*p).longitude.rem_euclid(30.0)))
            .collect();
        println!("{id} L:{} {}", place(BodyId::Lagna), bodies.join(" "));
        println!("  JH {}", theirs.join(" "));
        println!("  US {}", ours.join(" "));
        if !maha_differs {
            for (t, o) in table.iter().zip(mine) {
                let a: Vec<&str> = t.sub_periods.iter().map(|s| s.0.as_str()).collect();
                let b: Vec<&str> = o.sub_periods.iter().map(|s| s.label.as_str()).collect();
                if a != b {
                    println!("  {}: JH {} | US {}", t.lord, a.join(" "), b.join(" "));
                }
            }
        }
    }
    eprintln!("{differ} of {total} charts differ");
}
