# 02: How JHora calculates (measured)

**Updated:** 2026-11-04 · JHora 8.0, clean default settings (`AutoUpdateOn=0`), English, North Indian.
Every rule here was found by measurement against JHora's own text export, on 300 generated (fake) charts,
and then confirmed on 200 hold-out charts that were not used for fixing. Never on JHora's code.

**[M]** = measured on the answer key. **[S]** = from the open-source Swiss Ephemeris code (AGPL), which JHora ships. **[R]** = reasoned or derived, not measured.

## 1. Time

- JHora ships Swiss Ephemeris **2.02.01** (2015). Studio uses 2.10.03 with the astronomical models of 2.02.01
  (`swe_set_astro_models("SE2.02.01")`) and **JHora's own ΔT** (`crates/jhora-engine/src/delta_t.rs`). [M, S]
- ΔT of 2.02: a table of yearly values for 1620–2019 (the values for 2016–2019 are predictions made in 2015);
  Bessel interpolation with the year = (JD − J2000) / 365.2425; before 1633 the polynomials of Espenak & Meeus
  (2006); after 2019 the formula of Stephenson (1997) with a 100-year transition; tidal acceleration of DE431
  (−25.80″/cy²), applied before 1955 only. [S]
- Without this ΔT, the Moon differs from JHora by 8″ in 2028 and by about 460″ in 2750. [M]
- Years before 1 AD: JHora uses astronomical numbering (year 0 = 1 BC). It prints "January 1, 0" and "-100". [M]
- `.jhd` line 15 = 0: the date is in the Julian calendar. [M]

## 2. Ephemeris files

- JHora's 100 `.se1` files are **byte-identical** to the official Swiss Ephemeris files that are built on
  JPL **DE431** (official repository, commit `ad0935c2`). `tools/fetch-ephemeris.ps1` downloads them. [M]
- The 2026 files (DE441) give other Moon positions for old dates. Do not use them for JHora parity. [M]

## 3. Positions

- Planets and nodes: **true (geometric) positions, mean equinox of date** (Swiss Ephemeris flags
  `SEFLG_TRUEPOS | SEFLG_NONUT`), minus the ayanamsa at the birth moment in TT. JHora setting `TruePositions=1`. [M]
- Rahu = the mean node (`TrueNodes=0`), no nutation. Ketu = Rahu + 180°. [M]
- Lagna = the ascendant of date **with** nutation (true obliquity, apparent sidereal time), minus the printed ayanamsa. [M]
- Sidereal Time = local **apparent** sidereal time, rounded to the second. [M]
- Retrograde mark "(R)": the planet's speed is negative. Never on Rahu and Ketu. [M]
- Chara karakas: 8-karaka scheme (Sun … Saturn and Rahu), by the degrees in the sign; Rahu counts from the end
  of its sign. Order: AK, AmK, BK, MK, PiK, PK, GK, DK. [M]

## 4. Ayanamsa ("True Lahiri/Chitrapaksha", JHora's default)

- Ayanamsa = the **true position of Spica, mean equinox of date (no nutation), minus 180°**. [M]
- Spica data: the Swiss Ephemeris star catalogue of **11 Jan 2006** (file `fixstars.cat` that JHora ships):
  RA 13h25m11.5793s, Dec −11°09′40.759″, proper motion −0.2833 s/cy and −3.173″/cy, parallax 0.01244″,
  radial velocity 1 km/s. The newer values move the ayanamsa by about 0.26 mas per year. [M]
- ⚠️ Swiss Ephemeris 2.10 has the NEWER Spica values built in and ignores the star file for every name that starts
  with "Spica". So Studio's star file calls the 2006 star "JhoraSpica" (`crates/jhora-engine/data/sefstars.txt`). [S, M]
- ⚠️ The ayanamsa that JHora **prints**, and the one that it takes from the **Lagna**, uses the UT moment as if it were
  TT (ΔT is not added). The planets use the correct TT. Difference: 0.09″ in 2378 BC (ΔT ≈ 15.7 h), 0.0001″ today. [M]

## 5. Sunrise and sunset

- `SunriseDefinition=0` = "The center of Sun's disk is truly on the eastern horizon". [M, JHora's own option text]
- Rule: the Sun's **true position of date (with nutation)**, the centre of the disc at true altitude 0 for the observer
  (geocentric altitude minus the Sun's horizontal parallax 8.794″/distance), no refraction, observer's height ignored. [M]
- Measured with JHora's Janma Ghatis (±0.04 s): JHora minus Studio = −0.002 s on average, largest 0.08 s. [M]
- The search (measured 2026-12-14 on the 11 sample charts with a sunrise, through Bhava, Hora and Ghati Lagna, which
  magnify the sunrise 15–75 times): JHora uses the Swiss Ephemeris rise function in its old "slow method": the Sun's
  altitude every 2 hours from the start moment, then 20 halvings of the 2-hour interval with the event; the answer is
  the midpoint of the 20th interval (2 h / 2¹⁹ = 0.0137 s). So JHora's sunrise is up to 0.0069 s off the true moment,
  and the error depends only on the start moment modulo 0.0137 s. These starts reproduce JHora to 0.0003 s: sunrise
  from the birth + 0.0069 s (minus whole half days); sunset from that sunrise; next sunrise from the birth. [M]
  Without this, the time-based lagnas, Gulika and Maandi are off by 0.02–0.6″.
- The Vedic day starts at sunrise. A birth before sunrise belongs to the previous Vedic day; JHora then prints the date
  of that sunrise and sunset in brackets, for example `6:42:43 (January 30)`. [M]
- Polar day or night: JHora prints Julian day 0 plus the time zone (for example `17:30:00 (November 24)`), and Janma
  Ghatis becomes huge. Studio does the same. In 1 of 18 polar charts JHora printed another value (not explained). [M]
- Janma Ghatis = (birth − sunrise) × 60, 4 decimals. [M]

## 6. Panchanga

- Tithi = (Moon − Sun) / 12°. Names "Sukla …", "Krishna …", "Pournimasya", "Amavasya". Lords Sun, Moon, Mars,
  Mercury, Jupiter, Venus, Saturn, Rahu, repeated; Pournimasya = Saturn, Amavasya = Rahu. [M]
- Nakshatra of the Moon; lords = Vimsottari lords. Yoga = (Sun + Moon) / 13°20′; lord of yoga *i* = Vimsottari lord
  (*i* + 7) mod 9. "% left" = the part not yet passed, 2 decimals. [M]
- Karana = half a tithi: Kimstughna, then Bava, Balava, Kaulava, Taitula, Garija, Vanija, Vishti (8 times), then
  Sakuna, Chatushpada, Naga. Movable karanas have fixed lords. ⚠️ The lords of the 4 fixed karanas change from chart to
  chart: rule not found yet. [M]
- Vedic weekday = the weekday of the sunrise of the Vedic day. [M]
- Lunar month (amanta): named by the sidereal sign of the Sun at the new moon that starts it (Pisces → Chaitra).
  No sign change during the month → "Adhika"; the month after it → "Nija". [M]
- Lunar year: the 60-year cycle, index = (year in which Chaitra began − 1987) mod 60. Spellings in `lunar.rs`. [M]
- Hora lord: 24 equal horas from sunrise to next sunrise; Chaldean order from the weekday lord. [M]
- Mahakala hora lord: horas of exactly 1 hour from **6 am local mean time**; Chaldean order from the weekday lord
  of that 6-am day. [M]
- Kaala lord: day (sunrise–sunset) and night (sunset–sunrise) in 8 equal parts each; lords in the cycle Sun, Mars,
  Jupiter, Mercury, Venus, Saturn, Moon, Rahu; the day starts at the weekday lord, the night 4 places later. [M]
- ⚠️ Not found yet: the "5 min sign" of the horas (always counted forward from one of the two signs of the hora lord,
  but which one is not known), and the "Mahakala" lord on the Kaala line (best rule found: 78 %). [M]

## 7. Special points of the body table

| Point | Rule | Status |
|---|---|---|
| Dhooma, Vyatipata, Parivesha, Indra Chapa, Upaketu | Sun + 133°20′; 360° − Dhooma; + 180°; 360° − Parivesha; + 16°40′ | ✅ exact |
| Bhrigu Bindu | Rahu + half the arc from Rahu to the Moon | ✅ |
| Tithi Sphuta, Yoga Sphuta (Sun-Moon), Rahu Tithi Sphuta | Moon − Sun; Sun + Moon; Rahu − Sun | ✅ |
| Yoga Sphuta, Avayoga Sphuta | Sun + Moon + 93°20′; + 186°40′ more | ✅ |
| Beeja, Kshetra Sphuta | Sun + Venus + Jupiter; Moon + Mars + Jupiter | ✅ |
| Gulika, Maandi | Lagna at the start (Gulika) and the middle (Maandi) of Saturn's part of the day or night (8 parts; day lords from the weekday lord in weekday order, night lords from the 5th) | ✅ on the sample (11 of 11) with JHora's sunrise search (§5); dev and hold-out not run again yet |
| Bhava, Hora, Ghati Lagna | Sun at sunrise + 6°, 12°, 30° for each ghati after sunrise | ✅ Bhava, Hora on the sample (11 of 11); ⚠️ Ghati 9 of 11 (2 charts 0.02″ off) |
| Sree Lagna | Lagna + (part of the Moon's nakshatra passed) × 360° | ⚠️ sign 100 %, seconds differ (JHora's Moon) |
| Kaala, Mrityu, Artha Prahara, Yama Ghantaka | Not the Gulika rule for their planets. Not found yet | ❌ |
| Others (Vighati, Varnada, Pranapada, Indu Lagna, Prana/Deha/Mrityu Sphuta, Tri/Chatus/Pancha Sphuta, V2–V12, Kunda) | Not built yet | ❌ |

Why the ⚠️ rows differ in the seconds: they magnify tiny differences.
- Sree Lagna moves 27 times faster than the Moon, so 0.003″ in the Moon becomes 0.08″. On the 12 sample charts,
  Sree Lagna shows that JHora's internal Moon differs from Studio's by −0.0035″ to +0.0025″ (as if the Moon were
  computed up to 0.0064 s earlier or later). JHora's printed Moon (0.01″) agrees with that internal Moon on all 12
  charts. Not the cause (tested): JHora's printed (rounded) Moon or Lagna, 32-bit floats for the time, the Moon,
  the fraction or the degrees in the nakshatra, the speed flag, ΔT taken at TT, and a bisection rounding of the birth
  time from midnight, J2000 or TT. The rule is not found yet.
- Ghati Lagna moves 75″ per second of time. The 2 charts that still fail are 0.015″ off, which is 0.0002 s of time.

## 8. Vimsottari dasa

- "Using true sidereal solar years": a year = the time in which JHora's sidereal Sun moves 360°. A period of *y* years
  ends when the Sun has moved *y* × 360° after the period started. [M]
- Balance: the part of the Moon's nakshatra that the Moon has passed is the part of the first maha dasa that has passed. [M]
- The export lists 9 maha dasas from the one that runs at birth, each with 9 antardasas, start dates only. [M]
- Result: maha dasa lords 100 %; antardasa start dates 24 296 of 24 300 (development) and 16 200 of 16 200 (hold-out). [M]
- ⚠️ Times (JHora's screen only): Studio's times are 2–4 s later than JHora's on the one chart checked (reference picture). [M]

## 9. Text formats

- Longitude `16 Pi 29' 49.94"` (degrees without leading zero, rounded to 0.01″). Ayanamsa `23-42-06.50`; below 0 it is
  printed as 360° minus the value (`354-39-57.52`). Clock times `6:34:56` (no leading zero, rounded to the second). [M]
- Time zone `5:30:00 (East of GMT)`; zone 0 is printed as West. Place `80 E 16' 43", 13 N 05' 16"` then `City, Country`. [M]
- Dasa dates `1983-02-05`, local date in the calendar of the chart. [M]

## 10. Remaining small differences (inside the pass rule)

- Moon: 0.01″ in about 16 % of charts (both signs, all eras). Cause not found (TT→TDB is off in both versions). [M]
- Lagna and ayanamsa: 0.01″ in 1–2 % of charts (rounding at the last digit). [M]

## 11. Ashtakavarga of the Rasi chart (0.1.2; measured on the 12 committed sample charts only)

- Export block "Ashtakavarga of Rasi Chart:": rows As, Su, Mo, Ma, Me, Ju, Ve, Sa; columns Ar … Pi. "*" marks the sign
  of the row's own body. Then the table "Sodhya Pinda, Rasi Pinda, Graha Pinda" for the same 8 rows. [M]
- The export has no sarva row. Studio's "Total" row is the sum of the 7 planet rows (337 points). [R]
- Benefic places: the classical tables, with these 4 entries that JHora uses (found by a search on the sample): [M]
  - Moon's row: from the Moon 1 3 6 7 9 10 11; from Mars 2 3 5 6 10 11; from Jupiter 1 2 4 7 8 10 11.
  - Venus's row: from Mars 3 4 6 9 11 12.
  - The totals stay the classical ones: As 49, Su 48, Mo 49, Ma 39, Me 54, Ju 56, Ve 52, Sa 39.
- Pindas (all 288 values on the sample match with the first rules tried): [M]
  - Trikona reduction: in each group of 3 trine signs, subtract the smallest value from each.
  - Ekadhipatya reduction for the 5 sign pairs of one lord. A pair with a 0 after the trikona reduction, or with a
    planet (Sun … Saturn) in both signs: no change. A planet in one sign: the empty sign becomes 0 if its value is the
    same or less, else it gets the value of the occupied sign. No planet in either sign: equal values both become 0;
    else both get the smaller value.
  - Rasi pinda = Σ points × sign multiplier (Ar 7, Ta 10, Ge 8, Cn 4, Le 10, Vi 5, Li 7, Sc 8, Sg 9, Cp 5, Aq 11, Pi 12).
    Graha pinda = Σ over Sun … Saturn of the points in the planet's sign × (Su 5, Mo 5, Ma 8, Me 5, Ju 10, Ve 7, Sa 5).
    Sodhya pinda = rasi pinda + graha pinda. The Lagna is not a planet in these rules.
- ⚠️ The 4 table entries were fitted on the same 12 charts. Confirm them on the development and hold-out sets. [R]

## 12. Moola, Ashtottari, Kalachakra, Narayana and Sudasa dasa (0.1.4; corrected in 0.1.5 on the development set)

The complete export has these 5 tables after Vimsottari, each with maha dasas and antardasas (no deeper levels). All
lengths use true sidereal solar years (§8). On the sample, every maha dasa and antardasa name and date is the same as
JHora's, except 1 Sudasa antardasa date (1 day; see Sudasa). Code: `more_dasas.rs`, `rasi_strength.rs`. [M]
0.1.5: the rules marked "(0.1.5)" were found on the 300 development charts with `tools/parity` bin `dasa_diag`
(it refuses a hold-out set). Hold-out results (maha / antar): Moola 97.9 / 97.4 %, Narayana 98.8 / 92.0 %, Sudasa
96.7 / 91.2 %, Ashtottari 100 / 100 %, Kalachakra 100 / 99.97 %. The open gaps are listed at the end of this section. [M]

**Strength of signs** (Moola, Narayana, Sudasa). The first rule that differs decides: [M]
1. More planets in the sign (Rahu and Ketu count).
2. More of Jupiter, Mercury and the sign's lords (both lords for Sc and Aq) in the sign or aspecting it (rasi drishti).
3. More exalted planets in the sign.
3b. Fewer debilitated planets in the sign (0.1.5).
4. The stronger lord is in a sign of the other oddity.
5. The stronger lord has the higher degree in its sign.
- Stronger lord of Sc (Mars, Ketu) and Aq (Saturn, Rahu): if only one lord is in the sign, the other one. Else the lord
  in the stronger sign by rules 1–5. (Found from 3 charts; the Aq case of `d001-0037` decides it.)
- Equal signs: the first one in the order of the calculation wins (for example the Sun's sign before the Moon's).
- Dignity of Rahu and Ketu (0.1.5; for these rules, the Moola order and the years): Rahu exalted in Ge, debilitated in
  Sg, own in Aq and Vi; Ketu exalted in Sg, debilitated in Ge, own in Sc and Pi.

**Ashtottari** ("conditional nakshatra dasa"; JHora prints it for every chart). [M]
- Lords and years: Sun 6, Moon 15, Mars 8, Merc 17, Sat 10, Jup 19, Rah 12, Ven 21 (108). Nakshatras from Ardra: Sun 4,
  Moon 3, Mars 4, Merc 3, Sat 3, Jup 3, Rah 4, Ven 3 (no Abhijit).
- Passed part of the first maha dasa = the passed part of the lord's group of nakshatras (by nakshatra count).
- Antardasas: from the maha dasa lord, in order; maha dasa years × antardasa years / 108. 8 maha dasas are printed.
- ⚠️ No sample chart has the Moon in Saturn's group (PSha, USha, Srav), where JHora could count Abhijit.

**Moola** ("root of events"). [M]
- Start sign: the strongest of the Lagna's, the Sun's and the Moon's sign (JHora's settings use all three). For this
  choice only, the Lagna counts as one more body in its sign (0.1.5). Groups: the kendras from it, then the panapharas
  (odd start sign) or the apoklimas (even start sign), then the third group. In each group: signs from the strongest,
  with rule 3 (exalted) and 3b (debilitated) before rule 2 (0.1.5). In a sign: exalted, then own or moolatrikona, then
  other, then debilitated planets; then the higher degree (Rahu, Ketu: 30° − degree, because they move backwards;
  0.1.5).
- Years: n = signs from the planet to its moolatrikona (0–11; Rahu Aq, Ketu Sc). n = 0 → 12; else exalted +1,
  debilitated −1 (Rahu and Ketu too, with their dignity above; 0.1.5). Years = |Vimsottari years − n|; 0 → the full Vimsottari years.
- From birth, no balance. Antardasas: the same order from the maha dasa planet; maha dasa years × antardasa years /
  the total of the 9. 9 maha dasas are printed.

**Kalachakra** ("From Moon of D-1"). [M]
- Each of the 108 padas has a sign. The pattern repeats every 24 padas: savya group (Aswini, Bharani, Krittika …)
  Ar Ta Ge Cn Le Vi Li Sc Sg Cp Aq Pi; apasavya group (Rohini, Mrigasira, Ardra …) Sc Li Vi Cn Le Ge Ta Ar Pi Aq Cp Sg.
- Years: Ar 7, Ta 16, Ge 9, Cn 21, Le 5, Vi 9, Li 16, Sc 7, Sg 10, Cp 4, Aq 4, Pi 10.
- Maha dasas: the 9 padas from the Moon's pada, each with its sign ("Pi (Sata1)"). The passed part of the first maha
  dasa = the passed part of the Moon's pada.
- Antardasas of the maha dasa of pada p (place j = p mod 24): savya (j < 12): padas 9j … 9j+8, forwards; apasavya:
  block b = (19 − j) mod 12, padas 9b+8 … 9b, backwards. Length: maha dasa years × sign years / the block total.
- Title: Savya or Apasavya = the Moon's pada. Paramayush = the total of the 9 maha dasas. Deha and Jiva = the signs of the
  lowest and highest pada of the Moon's block.

**Narayana** (D-1). [M]
- Start sign: the stronger of the Lagna and the 7th. Order: movable start: every sign; fixed: every 6th; dual: 1, 5, 9,
  10, 2, 6, 7, 11, 3, 4, 8, 12. Forwards if the 9th from the start is odd-footed (Ar Ta Ge Li Sc Sg). Saturn in the start
  sign: every sign, forwards. Ketu in the start sign: the other direction.
- Years: signs from the sign to its stronger lord (forwards for an odd-footed sign, else backwards), minus 1. Lord in the
  sign: 12. Exalted lord +1, debilitated lord −1. 0 years is possible; JHora prints it. From birth, no balance.
- Antardasas: 12 equal parts. Start: the sign of the stronger lord of R, R = the stronger of the dasa sign and its 7th.
  Direction: Saturn in R: forwards. Else forwards for an odd start sign, reversed when Ketu is in R.
- Only the first cycle (12 maha dasas) is printed; the second cycle is not measured.

**Sudasa**. [M]
- Groups: the kendras, panapharas and apoklimas from the Sree Lagna's sign. Each group starts at its strongest sign and
  goes on in steps of 3 signs: forwards for an odd Sree Lagna sign, else backwards. Saturn in the Sree Lagna's sign:
  forwards. Else Ketu there: the other direction (0.1.5; 300 of 300 development charts).
- Years: as Narayana. The first dasa starts at birth and lasts (1 − Sree Lagna degree / 30) × its years.
- Antardasas: 12 equal parts of the (first: shortened) dasa, from R = the stronger of the dasa sign and its 7th.
  Direction as Narayana, with R as the start sign.
- The 1 failed date (`d001-0049`, 1941-12-14 against 12-15): Studio's Sree Lagna is 0.03″ smaller than JHora's, which
  moves later dates by about 100 s. It is the open Sree Lagna problem (§7), not a Sudasa rule.

**Open gaps (0.1.5, development set).**
- Sudasa: in about 20 of 300 charts, JHora starts the panaphara or apoklima group at a sign that is not the strongest by
  these rules (often a weaker sign wins over Ar). The rule is not found yet.
- Stronger lord of Sc and Aq when neither lord is in the sign: the rules above give JHora's lord in 327 of 350 cases.
- Narayana and Sudasa antardasa direction when both Saturn and Ketu are in R and the start sign is odd: JHora goes
  backwards in 20 rows and forwards in 10. The rule is not found yet.
