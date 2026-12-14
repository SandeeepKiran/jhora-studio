//! Regression test: runs the parity tool on the 12 generated charts in `tests/fixtures/generated/dev-001-sample`
//! (JHora's own exports, line 1 replaced). Every VERIFIED field must pass.
//!
//! It needs the Swiss Ephemeris files in the folder `ephe` (run `tools/fetch-ephemeris.ps1`).
//! Without them it prints "NOT RUN". ⚠️ A test that did not run did not pass (`AGENTS.md` §8).
//!
//! Only the fields in `VERIFIED` are checked here. A field with a known gap (for example Sree Lagna) is
//! not in the list; `docs/00-status.md` lists those gaps.

use std::path::Path;
use std::process::Command;

const VERIFIED: &[&str] = &[
    "Date", "Time", "Time Zone", "Place", "Altitude", "Ayanamsa", "Sidereal Time", "Lunar Yr-Mo", "Tithi", "Nakshatra",
    "Yoga", "Hora Lord.lord", "Mahakala Hora.lord", "Kaala Lord.lord", "Lagna.longitude", "Sun.longitude",
    "Moon.longitude", "Mars.longitude", "Mercury.longitude", "Jupiter.longitude", "Venus.longitude", "Saturn.longitude",
    "Rahu.longitude", "Ketu.longitude", "Moon.nakshatra", "Moon.pada", "Lagna.navamsa", "Sun.karaka", "Mercury.retrograde",
    "Dhooma.longitude", "Upaketu.longitude", "Bhrigu Bindu.longitude", "Beeja Sphuta.longitude", "Tithi Sphuta.longitude",
    "Gulika.rasi", "Maandi.rasi", "Vimsottari maha dasa lords",
    // Pass on the sample since JHora's sunrise search is copied (`sun.rs`). Still "approximate" on the screens
    // until the development and hold-out sets are run again.
    "Gulika.longitude", "Maandi.longitude", "Bhava Lagna.longitude", "Hora Lagna.longitude", "Sunrise", "Sunset", "Janma Ghatis",
    // Ashtakavarga of the Rasi chart: every point and every pinda (0.1.2).
    "Ashtakavarga As points", "Ashtakavarga Su points", "Ashtakavarga Mo points", "Ashtakavarga Ma points",
    "Ashtakavarga Me points", "Ashtakavarga Ju points", "Ashtakavarga Ve points", "Ashtakavarga Sa points",
    "Ashtakavarga As pindas", "Ashtakavarga Su pindas", "Ashtakavarga Mo pindas", "Ashtakavarga Ma pindas",
    "Ashtakavarga Me pindas", "Ashtakavarga Ju pindas", "Ashtakavarga Ve pindas", "Ashtakavarga Sa pindas",
    // The other dasas (0.1.4). The rules were found on these 12 charts, so a pass here does not prove them
    // (`docs/00-status.md`). Sudasa antardasa dates are not in the list: they follow the Sree Lagna (1 date is 1 day off).
    "Moola maha dasas", "Moola antardasa starts", "Ashtottari maha dasas", "Ashtottari antardasa starts",
    "Kalachakra.title", "Kalachakra maha dasas", "Kalachakra antardasa starts", "Narayana maha dasas",
    "Narayana antardasa starts", "Sudasa maha dasas",
];

#[test]
fn verified_fields_pass_on_the_committed_sample() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ephe = root.join("ephe");
    if !ephe.join("sepl_18.se1").is_file() {
        println!("NOT RUN: the folder ephe has no Swiss Ephemeris files. Run tools/fetch-ephemeris.ps1.");
        return;
    }
    let set = root.join("tests/fixtures/generated/dev-001-sample");
    let output = Command::new(env!("CARGO_BIN_EXE_parity"))
        .args(["--set", &set.to_string_lossy(), "--ephe", &ephe.to_string_lossy(), "--show", "0"])
        .output()
        .expect("the parity tool starts");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Set: 12 charts"), "unexpected output:\n{text}");
    for field in VERIFIED {
        let line = text
            .lines()
            .find(|l| l.starts_with(&format!("{field} ")) && l[field.len()..].trim_start().starts_with(char::is_numeric))
            .unwrap_or_else(|| panic!("no result line for {field}:\n{text}"));
        let columns: Vec<&str> = line[field.len()..].split_whitespace().collect();
        let failed: usize = columns[2].parse().expect("the Fail column is a number");
        assert_eq!(failed, 0, "{field} failed on the sample: {line}");
    }
}
