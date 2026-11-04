//! Tries combinations of Swiss Ephemeris flags for each planet. Prints the tropical longitude minus a target.
//! Usage: cargo run -p jhora-engine --example flags -- <ephe folder> <chart.jhd> <ayanamsa d m s> <Sun..Saturn sidereal "deg" values>

use jhora_engine::ephemeris::Ephemeris;
use swisseph_sys as swe;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ephemeris = Ephemeris::new(&args[0]).unwrap();
    let data = jhd::parse(&std::fs::read_to_string(&args[1]).unwrap()).unwrap();
    let ayanamsa: f64 = args[2].parse().unwrap();
    let targets: Vec<f64> = args[3..].iter().map(|a| a.parse::<f64>().unwrap() + ayanamsa).collect();
    let swe = ephemeris.lock().unwrap();
    let gregorian = data.calendar == jhd::Calendar::Gregorian;
    let jd_ut = swe.julday(data.year, data.month, data.day, data.time_hours, gregorian) - data.zone_hours_east / 24.0;
    let bodies = [swe::SE_SUN, swe::SE_MOON, swe::SE_MARS, swe::SE_MERCURY, swe::SE_JUPITER, swe::SE_VENUS, swe::SE_SATURN];
    let names = ["Su", "Mo", "Ma", "Me", "Ju", "Ve", "Sa"];
    let combos: [(&str, i32); 8] = [
        ("apparent", 0),
        ("nonut", swe::SEFLG_NONUT),
        ("truepos", swe::SEFLG_TRUEPOS),
        ("noaberr", swe::SEFLG_NOABERR),
        ("nogdefl", swe::SEFLG_NOGDEFL),
        ("noaberr+nogdefl", swe::SEFLG_NOABERR | swe::SEFLG_NOGDEFL),
        ("truepos+nonut", swe::SEFLG_TRUEPOS | swe::SEFLG_NONUT),
        ("j2000", swe::SEFLG_J2000 | swe::SEFLG_NONUT),
    ];
    print!("{:<18}", "flags");
    for name in names {
        print!("{name:>10}");
    }
    println!();
    for (label, extra) in combos {
        print!("{label:<18}");
        for (i, body) in bodies.iter().enumerate() {
            let p = swe.calc_ut(jd_ut, *body, swe::SEFLG_SWIEPH | extra).unwrap();
            let diff = ((p.longitude - targets[i] + 540.0).rem_euclid(360.0) - 180.0) * 3600.0;
            print!("{diff:>10.2}");
        }
        println!();
    }
    // Same, but at the UT time used as if it were ET (no Delta T).
    print!("{:<18}", "jd_ut as ET");
    for (i, body) in bodies.iter().enumerate() {
        let mut xx = [0.0; 6];
        let mut serr = [0 as std::os::raw::c_char; 256];
        unsafe { swe::swe_calc(jd_ut, *body, swe::SEFLG_SWIEPH, xx.as_mut_ptr(), serr.as_mut_ptr()) };
        let diff = ((xx[0] - targets[i] + 540.0).rem_euclid(360.0) - 180.0) * 3600.0;
        print!("{diff:>10.2}");
    }
    println!();
}
