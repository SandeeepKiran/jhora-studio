//! Prints candidate values for one chart, to compare by eye with JHora's export.
//! Usage: cargo run -p jhora-engine --example explore -- <ephe folder> <chart.jhd>

use jhora_engine::ephemeris::Ephemeris;
use swisseph_sys as swe;

fn dms(degrees: f64) -> String {
    let d = degrees.rem_euclid(360.0);
    let total = d * 3600.0;
    let deg = (total / 3600.0).floor();
    let min = ((total - deg * 3600.0) / 60.0).floor();
    let sec = total - deg * 3600.0 - min * 60.0;
    format!("{:>3}-{:02}-{:05.2}  ({:.7})", deg as i32, min as i32, sec, d)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ephemeris = Ephemeris::new(&args[0]).unwrap();
    let data = jhd::parse(&std::fs::read_to_string(&args[1]).unwrap()).unwrap();
    let swe = ephemeris.lock().unwrap();
    println!("SE version {}", swe.version());
    let gregorian = data.calendar == jhd::Calendar::Gregorian;
    let jd_local = swe.julday(data.year, data.month, data.day, data.time_hours, gregorian);
    let jd_ut = jd_local - data.zone_hours_east / 24.0;
    println!("jd_ut {jd_ut:.8}  delta_t {:.2} s", swe.delta_t(jd_ut) * 86400.0);

    swe.set_sidereal_mode(swe::SE_SIDM_TRUE_CITRA, 0.0, 0.0);
    let flags = swe::SEFLG_SWIEPH;
    println!("ayanamsa ex_ut (nut)    {}", dms(swe.ayanamsa_ut(jd_ut, flags).unwrap()));
    println!("ayanamsa ex_ut (nonut)  {}", dms(swe.ayanamsa_ut(jd_ut, flags | swe::SEFLG_NONUT).unwrap()));
    let spica = swe.fixed_star_ut("Spica", jd_ut, flags).unwrap();
    println!("Spica apparent - 180    {}", dms(spica.longitude - 180.0));
    let spica_true = swe.fixed_star_ut("Spica", jd_ut, flags | swe::SEFLG_TRUEPOS).unwrap();
    println!("Spica true pos - 180    {}", dms(spica_true.longitude - 180.0));
    let spica_nonut = swe.fixed_star_ut("Spica", jd_ut, flags | swe::SEFLG_NONUT).unwrap();
    println!("Spica nonut - 180       {}", dms(spica_nonut.longitude - 180.0));
    let (eps, eps_mean, nut_long, _) = swe.obliquity_nutation(jd_ut).unwrap();
    println!("obliquity {eps:.6} mean {eps_mean:.6} nutation {:.3}\"", nut_long * 3600.0);

    let names = ["Sun", "Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn"];
    let bodies = [swe::SE_SUN, swe::SE_MOON, swe::SE_MERCURY, swe::SE_VENUS, swe::SE_MARS, swe::SE_JUPITER, swe::SE_SATURN];
    let ayan = swe.ayanamsa_ut(jd_ut, flags).unwrap();
    for (name, body) in names.iter().zip(bodies) {
        let trop = swe.calc_ut(jd_ut, body, flags | swe::SEFLG_SPEED).unwrap();
        let sid = swe.calc_ut(jd_ut, body, flags | swe::SEFLG_SPEED | swe::SEFLG_SIDEREAL).unwrap();
        println!("{name:<8} trop-ayan {}   sid-flag {}", dms(trop.longitude - ayan), dms(sid.longitude));
    }
    let node = swe.calc_ut(jd_ut, swe::SE_MEAN_NODE, flags | swe::SEFLG_SIDEREAL).unwrap();
    println!("MeanNode sid-flag {}", dms(node.longitude));
    let (_, angles) = swe.houses(jd_ut, flags | swe::SEFLG_SIDEREAL, data.latitude_north, data.longitude_east, b'P');
    println!("Lagna sid-flag {}", dms(angles[0]));
    let (_, angles_t) = swe.houses(jd_ut, flags, data.latitude_north, data.longitude_east, b'P');
    println!("Lagna trop-ayan {}", dms(angles_t[0] - ayan));
    let lst = (swe.sidereal_time(jd_ut) + data.longitude_east / 15.0).rem_euclid(24.0);
    println!("LST hours {lst:.6} = {:02}:{:02}:{:05.2}", lst.floor(), ((lst * 60.0) % 60.0).floor(), (lst * 3600.0) % 60.0);
}
