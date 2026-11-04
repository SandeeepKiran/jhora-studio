//! Prints Spica (true position, no nutation) minus 180° for some years, from one ephemeris folder.
//! Usage: cargo run -p jhora-engine --example spica -- <ephe folder>

use jhora_engine::ephemeris::Ephemeris;
use swisseph_sys as swe;

fn main() {
    let folder = std::env::args().nth(1).expect("give the ephemeris folder");
    let ephemeris = Ephemeris::new(&folder).unwrap();
    let swe = ephemeris.lock().unwrap();
    for year in [-2378, -634, 1000, 1684, 1990, 2000, 2857] {
        let jd = swe.julday(year, 1, 1, 12.0, year > 1582);
        let flags = swe::SEFLG_SWIEPH | swe::SEFLG_TRUEPOS | swe::SEFLG_NONUT;
        let spica = swe.fixed_star_ut("Spica", jd, flags).unwrap();
        println!("{year:>6}  {:.8}", spica.longitude - 180.0);
    }
}
