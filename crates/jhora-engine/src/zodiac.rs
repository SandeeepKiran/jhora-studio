//! Signs, nakshatras and the navamsa, with the names that JHora prints (English export).

/// The 12 signs, as JHora abbreviates them. 0 = Aries.
pub const SIGN_ABBREVIATIONS: [&str; 12] = ["Ar", "Ta", "Ge", "Cn", "Le", "Vi", "Li", "Sc", "Sg", "Cp", "Aq", "Pi"];

/// The 27 nakshatras, as JHora abbreviates them in the body table. 0 = Aswini.
pub const NAKSHATRA_ABBREVIATIONS: [&str; 27] = [
    "Aswi", "Bhar", "Krit", "Rohi", "Mrig", "Ardr", "Puna", "Push", "Asre", "Magh", "PPha", "UPha", "Hast", "Chit",
    "Swat", "Visa", "Anu", "Jye", "Mool", "PSha", "USha", "Srav", "Dhan", "Sata", "PBha", "UBha", "Reva",
];

/// One nakshatra = 13° 20′.
pub const NAKSHATRA_SPAN: f64 = 360.0 / 27.0;

/// Normalizes an angle to `[0, 360)`.
pub fn normalize(degrees: f64) -> f64 {
    let value = degrees.rem_euclid(360.0);
    // rem_euclid can give 360.0 for a value very close below 0.
    if value >= 360.0 { 0.0 } else { value }
}

/// The sign of a longitude. 0 = Aries.
pub fn sign_of(longitude: f64) -> usize {
    ((normalize(longitude) / 30.0).floor() as usize).min(11)
}

/// The nakshatra (0 = Aswini) and pada (1–4) of a longitude.
pub fn nakshatra_of(longitude: f64) -> (usize, u8) {
    let quarters = (normalize(longitude) / (NAKSHATRA_SPAN / 4.0)).floor() as usize;
    let quarters = quarters.min(27 * 4 - 1);
    (quarters / 4, (quarters % 4) as u8 + 1)
}

/// The navamsa (D-9) sign of a longitude. Each sign has 9 parts of 3° 20′; the parts run on through the zodiac.
pub fn navamsa_of(longitude: f64) -> usize {
    let part = (normalize(longitude) / (30.0 / 9.0)).floor() as usize;
    part.min(107) % 12
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_positions() {
        // 16 Pi 29' 49.94" (a fake chart): UBha 4, navamsa Sc.
        let lagna = 330.0 + 16.0 + 29.0 / 60.0 + 49.94 / 3600.0;
        assert_eq!(sign_of(lagna), 11);
        assert_eq!(nakshatra_of(lagna), (25, 4));
        assert_eq!(navamsa_of(lagna), 7);
        assert_eq!(nakshatra_of(0.0), (0, 1));
        assert_eq!(nakshatra_of(359.999_999), (26, 4));
        assert_eq!(navamsa_of(359.999_999), 11);
    }
}
