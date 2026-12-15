//! Planet dignity and the strength of signs, as JHora uses them in its graha and rasi dasas
//! (Moola, Narayana and Sudasa dasa).
//!
//! ⚠️ These rules were found on the 12 sample charts only (`docs/02-jhora-facts.md` §12). Each rule decided at
//! least one comparison in the sample, but rules that no sample chart needed may be missing.
//!
//! The stronger of two signs (the first rule that differs decides):
//! 1. The sign with more planets (Rahu and Ketu count).
//! 2. The sign with more aspects from Jupiter, Mercury and its lords (both lords for Scorpio and Aquarius).
//!    A planet in the sign also counts. The aspects are the rasi aspects (rasi drishti).
//! 3. The sign with more exalted planets. Then (rule 3b) the sign with fewer debilitated planets (measured on the
//!    development set).
//! 4. The sign whose (stronger) lord is in a sign of the other oddity.
//! 5. The sign whose (stronger) lord has the higher degree in its sign.
//!
//! The stronger lord of Scorpio (Mars, Ketu) and Aquarius (Saturn, Rahu): if only one lord is in the sign, the
//! other lord. Else the lord in the stronger sign (rules 1 to 5, with the simple lord rule below in rule 4 and 5).

use crate::chart::{BodyId, Chart};
use crate::zodiac::sign_of;

/// The 9 dasa planets in JHora's order, with the short names of JHora's dasa tables.
pub const PLANETS: [(BodyId, &str); 9] = [
    (BodyId::Sun, "Sun"),
    (BodyId::Moon, "Moon"),
    (BodyId::Mars, "Mars"),
    (BodyId::Mercury, "Merc"),
    (BodyId::Jupiter, "Jup"),
    (BodyId::Venus, "Ven"),
    (BodyId::Saturn, "Sat"),
    (BodyId::Rahu, "Rah"),
    (BodyId::Ketu, "Ket"),
];

/// The short name of a dasa planet, for example "Merc".
pub fn short_name(id: BodyId) -> &'static str {
    PLANETS.iter().find(|(p, _)| *p == id).map_or("?", |(_, name)| name)
}

/// The lord of each sign (Scorpio and Aquarius: the first lord; see [`lords`]).
const LORD: [BodyId; 12] = [
    BodyId::Mars,
    BodyId::Venus,
    BodyId::Mercury,
    BodyId::Moon,
    BodyId::Sun,
    BodyId::Mercury,
    BodyId::Venus,
    BodyId::Mars,
    BodyId::Jupiter,
    BodyId::Saturn,
    BodyId::Saturn,
    BodyId::Jupiter,
];

/// The lords of a sign. Scorpio: Mars and Ketu. Aquarius: Saturn and Rahu.
pub fn lords(sign: usize) -> Vec<BodyId> {
    match sign {
        7 => vec![BodyId::Mars, BodyId::Ketu],
        10 => vec![BodyId::Saturn, BodyId::Rahu],
        _ => vec![LORD[sign]],
    }
}

/// The exaltation sign of the 7 planets. `None` for Rahu and Ketu: [`dignity`] gives them their own table.
pub fn exaltation(id: BodyId) -> Option<usize> {
    match id {
        BodyId::Sun => Some(0),
        BodyId::Moon => Some(1),
        BodyId::Mars => Some(9),
        BodyId::Mercury => Some(5),
        BodyId::Jupiter => Some(3),
        BodyId::Venus => Some(11),
        BodyId::Saturn => Some(6),
        _ => None,
    }
}

/// The moolatrikona sign. Rahu: Aquarius, Ketu: Scorpio.
pub fn moolatrikona(id: BodyId) -> usize {
    match id {
        BodyId::Sun => 4,
        BodyId::Moon => 1,
        BodyId::Mars => 0,
        BodyId::Mercury => 5,
        BodyId::Jupiter => 8,
        BodyId::Venus => 6,
        BodyId::Saturn | BodyId::Rahu => 10,
        BodyId::Ketu => 7,
        BodyId::Lagna => 0,
    }
}

fn own_signs(id: BodyId) -> &'static [usize] {
    match id {
        BodyId::Sun => &[4],
        BodyId::Moon => &[3],
        BodyId::Mars => &[0, 7],
        BodyId::Mercury => &[2, 5],
        BodyId::Jupiter => &[8, 11],
        BodyId::Venus => &[1, 6],
        BodyId::Saturn => &[9, 10],
        BodyId::Rahu => &[10],
        BodyId::Ketu => &[7],
        BodyId::Lagna => &[],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dignity {
    Debilitated,
    Neutral,
    /// Moolatrikona or own sign.
    Own,
    Exalted,
}

pub fn dignity(chart: &Chart, id: BodyId) -> Dignity {
    let sign = sign_of(chart.body(id).longitude);
    // Rahu and Ketu: exalted in Gemini and Sagittarius, own signs Aquarius and Virgo, Scorpio and Pisces
    // (measured on the development set).
    let node = match id {
        BodyId::Rahu => Some((2, &[10usize, 5][..])),
        BodyId::Ketu => Some((8, &[7usize, 11][..])),
        _ => None,
    };
    if let Some((exalted, own)) = node {
        return if sign == exalted {
            Dignity::Exalted
        } else if sign == (exalted + 6) % 12 {
            Dignity::Debilitated
        } else if own.contains(&sign) {
            Dignity::Own
        } else {
            Dignity::Neutral
        };
    }
    if let Some(exalted) = exaltation(id) {
        if sign == exalted {
            return Dignity::Exalted;
        }
        if sign == (exalted + 6) % 12 {
            return Dignity::Debilitated;
        }
    }
    if sign == moolatrikona(id) || own_signs(id).contains(&sign) { Dignity::Own } else { Dignity::Neutral }
}

pub fn sign_of_body(chart: &Chart, id: BodyId) -> usize {
    sign_of(chart.body(id).longitude)
}

/// The degree of a body in its sign, `[0, 30)`.
pub fn degree_in_sign(chart: &Chart, id: BodyId) -> f64 {
    chart.body(id).longitude.rem_euclid(30.0)
}

/// The degree of a body in its sign as it moves: Rahu and Ketu move backwards, so 30° − degree.
pub fn node_degree(chart: &Chart, id: BodyId) -> f64 {
    let degree = degree_in_sign(chart, id);
    if matches!(id, BodyId::Rahu | BodyId::Ketu) { 30.0 - degree } else { degree }
}

/// An odd sign: Aries, Gemini … (index 0, 2 …).
pub fn is_odd(sign: usize) -> bool {
    sign.is_multiple_of(2)
}

/// The odd-footed signs: Aries, Taurus, Gemini, Libra, Scorpio, Sagittarius.
pub fn is_odd_footed(sign: usize) -> bool {
    matches!(sign, 0 | 1 | 2 | 6 | 7 | 8)
}

/// Rasi drishti: movable signs aspect the fixed signs except the next sign; fixed signs aspect the movable
/// signs except the sign before; dual signs aspect the other dual signs.
pub fn aspects(from: usize, to: usize) -> bool {
    match (from % 3, to % 3) {
        (0, 1) => to != (from + 1) % 12,
        (1, 0) => to != (from + 11) % 12,
        (2, 2) => from != to,
        _ => false,
    }
}

/// The planets in each sign, in [`PLANETS`] order.
pub fn occupants(chart: &Chart) -> [Vec<BodyId>; 12] {
    let mut signs: [Vec<BodyId>; 12] = Default::default();
    for (id, _) in PLANETS {
        signs[sign_of_body(chart, id)].push(id);
    }
    signs
}

/// Compares the strength of signs. Build it once per chart.
pub struct Strength<'a> {
    chart: &'a Chart,
    occupants: [Vec<BodyId>; 12],
}

/// The values of rules 1, 2, 3, 3b (negative count), 4 and 5, in order. A greater value is stronger.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct SignKey(usize, usize, usize, i64, bool, f64);

impl<'a> Strength<'a> {
    pub fn new(chart: &'a Chart) -> Self {
        Self { chart, occupants: occupants(chart) }
    }

    pub fn occupants(&self, sign: usize) -> &[BodyId] {
        &self.occupants[sign]
    }

    pub fn contains(&self, sign: usize, id: BodyId) -> bool {
        self.occupants[sign].contains(&id)
    }

    fn sees(&self, id: BodyId, sign: usize) -> bool {
        let at = sign_of_body(self.chart, id);
        at == sign || aspects(at, sign)
    }

    fn key(&self, sign: usize, nested: bool) -> SignKey {
        let mut aspect_count = [BodyId::Jupiter, BodyId::Mercury].iter().filter(|p| self.sees(**p, sign)).count();
        aspect_count += lords(sign).iter().filter(|p| self.sees(**p, sign)).count();
        let exalted = self.occupants[sign].iter().filter(|p| dignity(self.chart, **p) == Dignity::Exalted).count();
        let lord = self.lord_of(sign, nested);
        let lord_sign = sign_of_body(self.chart, lord);
        let debilitated = self.occupants[sign].iter().filter(|p| dignity(self.chart, **p) == Dignity::Debilitated).count();
        SignKey(self.occupants[sign].len(), aspect_count, exalted, -(debilitated as i64), is_odd(sign) != is_odd(lord_sign), degree_in_sign(self.chart, lord))
    }

    fn lord_of(&self, sign: usize, nested: bool) -> BodyId {
        let candidates = lords(sign);
        if candidates.len() == 1 {
            return candidates[0];
        }
        let (a, b) = (candidates[0], candidates[1]);
        let (sign_a, sign_b) = (sign_of_body(self.chart, a), sign_of_body(self.chart, b));
        // Only one lord in the sign: the other lord is stronger.
        if (sign_a == sign) != (sign_b == sign) {
            return if sign_a == sign { b } else { a };
        }
        let a_wins = if nested {
            let simple = |id: BodyId, at: usize| {
                (self.occupants[at].len(), dignity(self.chart, id) == Dignity::Exalted, node_degree(self.chart, id))
            };
            simple(a, sign_a).partial_cmp(&simple(b, sign_b)) != Some(std::cmp::Ordering::Less)
        } else {
            self.key(sign_a, true).partial_cmp(&self.key(sign_b, true)) != Some(std::cmp::Ordering::Less)
        };
        if a_wins { a } else { b }
    }

    /// The rule values of a sign, for diagnosis.
    pub fn explain(&self, sign: usize) -> String {
        format!("{:?}", self.key(sign, false))
    }

    /// The stronger lord of a sign (see the module notes).
    pub fn lord(&self, sign: usize) -> BodyId {
        self.lord_of(sign, false)
    }

    /// The order of strength of two signs. `Greater` = `a` is stronger.
    pub fn compare(&self, a: usize, b: usize) -> std::cmp::Ordering {
        self.key(a, false).partial_cmp(&self.key(b, false)).unwrap_or(std::cmp::Ordering::Equal)
    }

    /// The order of strength of two signs for Moola dasa: as [`Self::compare`], but rules 3 and 3b (exalted and
    /// debilitated planets) come before rule 2 (aspects). Measured on the development set.
    pub fn compare_moola(&self, a: usize, b: usize) -> std::cmp::Ordering {
        let reorder = |k: SignKey| (k.0, k.2, k.3, k.1, k.4, k.5);
        reorder(self.key(a, false)).partial_cmp(&reorder(self.key(b, false))).unwrap_or(std::cmp::Ordering::Equal)
    }

    /// The stronger of two signs. `a` if they are equal.
    pub fn stronger(&self, a: usize, b: usize) -> usize {
        if self.compare(a, b) == std::cmp::Ordering::Less { b } else { a }
    }

    /// The strongest sign of a list. The first one if some are equal.
    pub fn strongest(&self, signs: &[usize]) -> usize {
        let mut best = signs[0];
        for &sign in &signs[1..] {
            if self.compare(sign, best) == std::cmp::Ordering::Greater {
                best = sign;
            }
        }
        best
    }

    /// Sorts signs from the strongest to the weakest. Equal signs keep their order.
    pub fn sort(&self, signs: &mut [usize]) {
        signs.sort_by(|a, b| self.compare(*b, *a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rasi_aspects() {
        // Aries aspects Leo, Scorpio, Aquarius, not Taurus.
        let from_aries: Vec<usize> = (0..12).filter(|s| aspects(0, *s)).collect();
        assert_eq!(from_aries, vec![4, 7, 10]);
        // Taurus aspects Cancer, Libra, Capricorn, not Aries.
        let from_taurus: Vec<usize> = (0..12).filter(|s| aspects(1, *s)).collect();
        assert_eq!(from_taurus, vec![3, 6, 9]);
        // Gemini aspects Virgo, Sagittarius, Pisces.
        let from_gemini: Vec<usize> = (0..12).filter(|s| aspects(2, *s)).collect();
        assert_eq!(from_gemini, vec![5, 8, 11]);
    }
}
