//! Ashtakavarga of the Rasi chart (D-1): the bhinna ashtakavarga of the Lagna and the 7 planets, the sarva
//! ashtakavarga and the three pindas. JHora prints this block as "Ashtakavarga of Rasi Chart:".
//!
//! The tables of benefic places are the classical tables (Brihat Parasara Hora Sastra, ashtakavarga chapter).
//! Where the books give two versions, the version here is the one that JHora's export shows.
//! The test tool compares every number with JHora's export (`tools/parity`).

use crate::chart::{BodyId, Chart};
use crate::zodiac::sign_of;

/// The rows in JHora's order: As, Su, Mo, Ma, Me, Ju, Ve, Sa.
pub const ROWS: [BodyId; 8] = [
    BodyId::Lagna,
    BodyId::Sun,
    BodyId::Moon,
    BodyId::Mars,
    BodyId::Mercury,
    BodyId::Jupiter,
    BodyId::Venus,
    BodyId::Saturn,
];

/// The short row names in JHora's table.
pub const ROW_CODES: [&str; 8] = ["As", "Su", "Mo", "Ma", "Me", "Ju", "Ve", "Sa"];

/// The contributors, in the same order as `ROWS` but with the Lagna last (the classical order of the tables).
const CONTRIBUTORS: [BodyId; 8] = [
    BodyId::Sun,
    BodyId::Moon,
    BodyId::Mars,
    BodyId::Mercury,
    BodyId::Jupiter,
    BodyId::Venus,
    BodyId::Saturn,
    BodyId::Lagna,
];

/// Benefic places (houses counted from the contributor, 1 = the contributor's own sign).
/// Index 1: the row (order of `ROWS`). Index 2: the contributor (order of `CONTRIBUTORS`).
const BENEFIC: [[&[u8]; 8]; 8] = [
    // Lagna
    [
        &[3, 4, 6, 10, 11, 12],
        &[3, 6, 10, 11, 12],
        &[1, 3, 6, 10, 11],
        &[1, 2, 4, 6, 8, 10, 11],
        &[1, 2, 4, 5, 6, 7, 9, 10, 11],
        &[1, 2, 3, 4, 5, 8, 9],
        &[1, 3, 4, 6, 10, 11],
        &[3, 6, 10, 11],
    ],
    // Sun
    [
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[3, 6, 10, 11],
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[3, 5, 6, 9, 10, 11, 12],
        &[5, 6, 9, 11],
        &[6, 7, 12],
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[3, 4, 6, 10, 11, 12],
    ],
    // Moon. JHora uses these variants (measured on the 12 sample charts): from the Moon 9 is benefic, from Mars 9
    // is not, from Jupiter 2 is benefic and 12 is not.
    [
        &[3, 6, 7, 8, 10, 11],
        &[1, 3, 6, 7, 9, 10, 11],
        &[2, 3, 5, 6, 10, 11],
        &[1, 3, 4, 5, 7, 8, 10, 11],
        &[1, 2, 4, 7, 8, 10, 11],
        &[3, 4, 5, 7, 9, 10, 11],
        &[3, 5, 6, 11],
        &[3, 6, 10, 11],
    ],
    // Mars
    [
        &[3, 5, 6, 10, 11],
        &[3, 6, 11],
        &[1, 2, 4, 7, 8, 10, 11],
        &[3, 5, 6, 11],
        &[6, 10, 11, 12],
        &[6, 8, 11, 12],
        &[1, 4, 7, 8, 9, 10, 11],
        &[1, 3, 6, 10, 11],
    ],
    // Mercury
    [
        &[5, 6, 9, 11, 12],
        &[2, 4, 6, 8, 10, 11],
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[1, 3, 5, 6, 9, 10, 11, 12],
        &[6, 8, 11, 12],
        &[1, 2, 3, 4, 5, 8, 9, 11],
        &[1, 2, 4, 7, 8, 9, 10, 11],
        &[1, 2, 4, 6, 8, 10, 11],
    ],
    // Jupiter
    [
        &[1, 2, 3, 4, 7, 8, 9, 10, 11],
        &[2, 5, 7, 9, 11],
        &[1, 2, 4, 7, 8, 10, 11],
        &[1, 2, 4, 5, 6, 9, 10, 11],
        &[1, 2, 3, 4, 7, 8, 10, 11],
        &[2, 5, 6, 9, 10, 11],
        &[3, 5, 6, 12],
        &[1, 2, 4, 5, 6, 7, 9, 10, 11],
    ],
    // Venus. JHora uses this variant (measured on the 12 sample charts): from Mars 4 is benefic, 5 is not.
    [
        &[8, 11, 12],
        &[1, 2, 3, 4, 5, 8, 9, 11, 12],
        &[3, 4, 6, 9, 11, 12],
        &[3, 5, 6, 9, 11],
        &[5, 8, 9, 10, 11],
        &[1, 2, 3, 4, 5, 8, 9, 10, 11],
        &[3, 4, 5, 8, 9, 10, 11],
        &[1, 2, 3, 4, 5, 8, 9, 11],
    ],
    // Saturn
    [
        &[1, 2, 4, 7, 8, 10, 11],
        &[3, 6, 11],
        &[3, 5, 6, 10, 11, 12],
        &[6, 8, 9, 10, 11, 12],
        &[5, 6, 11, 12],
        &[6, 11, 12],
        &[3, 5, 6, 11],
        &[1, 3, 4, 6, 10, 11],
    ],
];

/// Rasi gunakara (sign multipliers), Aries to Pisces.
const SIGN_MULTIPLIER: [u32; 12] = [7, 10, 8, 4, 10, 5, 7, 8, 9, 5, 11, 12];

/// Graha gunakara (planet multipliers), Sun to Saturn.
const PLANET_MULTIPLIER: [u32; 7] = [5, 5, 8, 5, 10, 7, 5];

/// The pairs of signs that have the same lord: Mars, Venus, Mercury, Jupiter, Saturn.
const SAME_LORD: [(usize, usize); 5] = [(0, 7), (1, 6), (2, 5), (8, 11), (9, 10)];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AshtakavargaRow {
    /// "As", "Su", ... "Sa".
    pub code: &'static str,
    /// The points in each sign, Aries to Pisces.
    pub points: [u8; 12],
    /// The sign of the row's own body (JHora marks it with "*").
    pub own_sign: usize,
    pub sodhya_pinda: u32,
    pub rasi_pinda: u32,
    pub graha_pinda: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ashtakavarga {
    /// The 8 bhinna ashtakavarga rows in JHora's order (As, Su ... Sa).
    pub rows: Vec<AshtakavargaRow>,
    /// The sarva ashtakavarga: the sum of the 7 planet rows (the Lagna row is not in it).
    pub sarva: [u8; 12],
}

/// Calculates the ashtakavarga of the Rasi chart.
pub fn calculate(chart: &Chart) -> Ashtakavarga {
    let sign = |id: BodyId| sign_of(chart.body(id).longitude);
    let planet_signs: Vec<usize> = ROWS[1..].iter().map(|id| sign(*id)).collect();
    let mut rows = Vec::new();
    for (row, id) in ROWS.iter().enumerate() {
        let mut points = [0u8; 12];
        for (contributor, from) in CONTRIBUTORS.iter().enumerate() {
            let start = sign(*from);
            for house in BENEFIC[row][contributor] {
                points[(start + *house as usize - 1) % 12] += 1;
            }
        }
        let (rasi_pinda, graha_pinda) = pindas(&points, &planet_signs);
        rows.push(AshtakavargaRow {
            code: ROW_CODES[row],
            points,
            own_sign: sign(*id),
            sodhya_pinda: rasi_pinda + graha_pinda,
            rasi_pinda,
            graha_pinda,
        });
    }
    let mut sarva = [0u8; 12];
    for row in &rows[1..] {
        for (total, value) in sarva.iter_mut().zip(row.points) {
            *total += value;
        }
    }
    Ashtakavarga { rows, sarva }
}

/// (rasi pinda, graha pinda) of one row. `planet_signs`: the signs of the Sun ... Saturn.
fn pindas(points: &[u8; 12], planet_signs: &[usize]) -> (u32, u32) {
    let reduced = ekadhipatya_reduction(&trikona_reduction(points), planet_signs);
    let rasi = reduced.iter().zip(SIGN_MULTIPLIER).map(|(p, m)| u32::from(*p) * m).sum();
    let graha = planet_signs.iter().zip(PLANET_MULTIPLIER).map(|(s, m)| u32::from(reduced[*s]) * m).sum();
    (rasi, graha)
}

/// Trikona sodhana: in each group of 3 trine signs, subtract the smallest value from each of the 3.
fn trikona_reduction(points: &[u8; 12]) -> [u8; 12] {
    let mut reduced = *points;
    for first in 0..4 {
        let group = [first, first + 4, first + 8];
        let smallest = group.iter().map(|s| points[*s]).min().unwrap_or(0);
        for sign in group {
            reduced[sign] -= smallest;
        }
    }
    reduced
}

/// Ekadhipatya sodhana: the reduction of the two signs of Mars, Venus, Mercury, Jupiter and Saturn.
fn ekadhipatya_reduction(points: &[u8; 12], planet_signs: &[usize]) -> [u8; 12] {
    let mut reduced = *points;
    let occupied = |sign: usize| planet_signs.contains(&sign);
    for (a, b) in SAME_LORD {
        let (pa, pb) = (points[a], points[b]);
        // A sign with 0 after the trikona reduction stops this reduction. Both occupied: no reduction.
        if pa == 0 || pb == 0 || (occupied(a) && occupied(b)) {
            continue;
        }
        match (occupied(a), occupied(b)) {
            // One sign is occupied: the empty sign becomes 0 if it has less than (or the same as) the occupied
            // sign; else it gets the value of the occupied sign.
            (true, false) => reduced[b] = if pb <= pa { 0 } else { pa },
            (false, true) => reduced[a] = if pa <= pb { 0 } else { pb },
            // No sign is occupied: equal values both become 0; else the bigger gets the value of the smaller.
            _ => {
                if pa == pb {
                    reduced[a] = 0;
                    reduced[b] = 0;
                } else {
                    let smaller = pa.min(pb);
                    reduced[a] = smaller;
                    reduced[b] = smaller;
                }
            }
        }
    }
    reduced
}

/// The block as JHora's text (without the title line), for the test tool: one field for each value.
/// Names: `Ashtakavarga.<row>.<sign>` (for example `Ashtakavarga.Su.Ar`) and `Ashtakavarga.<row>.<pinda>`.
pub fn report_fields(ashtakavarga: &Ashtakavarga) -> Vec<(String, String)> {
    let mut fields = Vec::new();
    for row in &ashtakavarga.rows {
        for (sign, value) in row.points.iter().enumerate() {
            fields.push((format!("Ashtakavarga.{}.{}", row.code, crate::zodiac::SIGN_ABBREVIATIONS[sign]), value.to_string()));
        }
        fields.push((format!("Ashtakavarga.{}.Sodhya Pinda", row.code), row.sodhya_pinda.to_string()));
        fields.push((format!("Ashtakavarga.{}.Rasi Pinda", row.code), row.rasi_pinda.to_string()));
        fields.push((format!("Ashtakavarga.{}.Graha Pinda", row.code), row.graha_pinda.to_string()));
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_classical_totals() {
        // Each table gives the classical total of points: As 49, Su 48, Mo 49, Ma 39, Me 54, Ju 56, Ve 52, Sa 39.
        let totals: Vec<usize> = BENEFIC.iter().map(|row| row.iter().map(|c| c.len()).sum()).collect();
        assert_eq!(totals, vec![49, 48, 49, 39, 54, 56, 52, 39]);
    }

    #[test]
    fn trikona_reduction_subtracts_the_smallest() {
        let points = [5, 5, 2, 4, 4, 4, 4, 6, 3, 6, 3, 3];
        // Groups: Ar Le Sg = 5 4 3 → 2 1 0; Ta Vi Cp = 5 4 6 → 1 0 2; Ge Li Aq = 2 4 3 → 0 2 1; Cn Sc Pi = 4 6 3 → 1 3 0.
        assert_eq!(trikona_reduction(&points), [2, 1, 0, 1, 1, 0, 2, 3, 0, 2, 1, 0]);
    }
}
