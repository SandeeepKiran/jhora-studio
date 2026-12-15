# 00: Status

**Updated:** 2026-12-15 · **Version:** 0.1.5 · **Stage:** engine core + answer key + first Basics and Dasas screens

## Done in 0.1.5 (2026-12-15): Moola, Sudasa and Narayana fixed on the development set

Rules found on the 300 development charts (`02-jhora-facts.md` §12), then checked once on the 200 hold-out charts.
Maha dasas / antardasas, hold-out:

| Dasa | 0.1.4 | 0.1.5 |
|---|---|---|
| Moola | 76.0 / 62.0 % | **97.9 / 97.4 %** |
| Sudasa | 90.0 / 76.6 % | **96.7 / 91.2 %** |
| Narayana | 98.8 / 85.5 % | 98.8 / **92.0 %** |

- Rahu and Ketu now have a dignity (exalted Ge / Sg). This changes the Moola order, the dasa years and the sign strength.
- Moola: the Lagna also chooses the start sign; fewer debilitated planets make a sign stronger; Rahu and Ketu count
  their degree backwards.
- Sudasa: Saturn or Ketu in the Sree Lagna's sign changes the direction, as in Narayana.
- New tool: `cargo run --release -p parity --bin dasa_diag -- <dev set> ephe <Moola|Narayana|Sudasa>` lists the charts
  that differ (development sets only).
- The screens still say "approximate" for these dasas: they are not 100 % yet. Open gaps: `02-jhora-facts.md` §12.

## Full check on 2026-12-15 (300 development + 200 hold-out charts, frozen JHora answer keys)

Pass = exact or 1 unit in the last printed digit. Hold-out / development:

| Field | 0.1.0 | Now |
|---|---|---|
| Bhava Lagna, Hora Lagna (0.1.1) | 17 % / 10 % | 97.5 % / 97.5 % (dev 97.3 / 96.9) |
| Gulika, Maandi (0.1.1) | 23 % / 22 % | 97.0 % / 96.0 % (dev 97.6 / 97.6) |
| Ghati Lagna (0.1.1) | 6 % | 90.5 % (dev 87.1) |
| Sree Lagna | 27 % | 27 % (not fixed) |
| Ashtakavarga, all rows and pindas (0.1.2) | — | **100 %** (dev 100) |
| Ashtottari maha / antar (0.1.4) | — | **100 % / 100 %** (dev 100 / 100) |
| Kalachakra maha / antar (0.1.4) | — | 100 % / 99.97 % |
| Narayana maha / antar (0.1.4) | — | 98.8 % / 85.5 % (dev 98.8 / 85.6) |
| Sudasa maha / antar (0.1.4) | — | 90.0 % / 76.6 % (dev 89.8 / 77.0) |
| Moola maha / antar (0.1.4) | — | 76.0 % / 62.0 % (dev 78.6 / 64.9) |

- The 0.1.1 rows stay "approximate" on the screens. The ashtakavarga stays "verified".
- Ashtottari: 30 development charts have the Moon in PSha, USha or Srav (the Abhijit question). All 30 pass.
- The 0.1.4 dasas stay "approximate". Moola, Sudasa and Narayana need more work on the development set.

## Done in 0.1.4 (2026-12-14; no JHora available: found and measured on the 12 committed sample charts only)

- **5 more dasas** (`more_dasas.rs`, `rasi_strength.rs`, `02-jhora-facts.md` §12): Moola, Ashtottari, Kalachakra,
  Narayana and Sudasa, with maha dasas and antardasas, as in JHora's complete export.
- Shown on Dasas > Rasi dasas (Sudasa, Narayana) and Dasas > Other dasas (Moola, Ashtottari, Kalachakra), with a
  "Dasa:" list. Status on the screen: approximate.
- Sample results: every name and date the same as JHora's export, except 1 Sudasa antardasa date of 1 728 (1 day; it
  comes from the known Sree Lagna gap). Moola 1 080 of 1 080, Ashtottari 864, Kalachakra 1 080 (+ 12 titles),
  Narayana 1 872, Sudasa 1 871 of 1 872. The regression test checks them. It failed when a rule was broken on
  purpose (Narayana antardasa direction: 100 failures; Moola years: 947 failures), so it can fail.
- ⚠️ The rules (the strength of signs above all) were found on these same 12 charts, so this sample does not prove
  them (`AGENTS.md` §8). Run the development (300) and hold-out (200) sets on Windows. Until then the screens say
  "approximate". Known gaps: Ashtottari with the Moon in PSha/USha/Srav (Abhijit?) is not in the sample; the second
  cycle of Narayana and Sudasa is not in the export.
- **Deeper dasa levels: not built.** JHora's export has only maha dasas and antardasas, so a deeper level cannot be
  checked against the answer key. It needs another JHora source (a picture or a copy of JHora's dasa screen).

## Done in 0.1.3 (2026-12-14): builds for every platform

- GitHub Actions: tests and clippy on Linux, Windows and macOS for every push to `main` and every pull request.
- Installers as workflow artifacts: Windows x64 and ARM64 (NSIS), macOS universal (`.dmg`), Linux x64 and ARM64
  (`.deb`, `.rpm`, `.AppImage`), Android ARM64 (debug `.apk`). Not code-signed. Details: [`06-builds.md`](06-builds.md).
- The frame code moved from `src-tauri/src/main.rs` to `lib.rs`, so that Android can start it. No change on the desktop.
- Narrow screens: the dasa table scrolls inside its pane.
- Android is not usable yet: the app does not find the ephemeris files there (`06-builds.md` §4).

## Done in 0.1.2 (2026-12-14; no JHora available: measured on the 12 committed sample charts only)

- **Ashtakavarga of the Rasi chart** (`crates/jhora-engine/src/ashtakavarga.rs`, `02-jhora-facts.md` §11): the 8 bhinna
  rows (As, Su … Sa), the sarva total (the 7 planets) and the sodhya, rasi and graha pinda of each row.
- Shown on Basics > Key Info, in the pane "D-1 of the Natal Chart" ("*" marks the sign of the row's own body, as in
  JHora's export). Status on the screen: verified.
- Sample results: 1 536 of 1 536 values the same as JHora's export (8 rows × 12 signs + 3 pindas, 12 charts).
  `parity` now reads JHora's ashtakavarga block, and the regression test checks every row. It failed when one table
  cell was changed on purpose (Venus row, 24 failures), so it can fail.
- ⚠️ JHora uses 4 table entries that differ from the common books (Moon and Venus rows). They were found on the same
  12 charts that now pass, so this sample alone does not prove them (`AGENTS.md` §8). Run the development (300) and
  hold-out (200) sets on Windows to confirm. If they fail, the screen status must go back to "not built".
- Not built yet: the ashtakavarga of the other divisional charts, and JHora's other ashtakavarga screens.

## Done in 0.1.1 (2026-12-14; no JHora available: measured on the 12 committed sample charts only)

- **JHora's sunrise search copied** (`crates/jhora-engine/src/sun.rs`, `02-jhora-facts.md` §5). JHora's sunrise, sunset
  and next sunrise come from the old Swiss Ephemeris bisection, which rounds each by up to 0.0069 s. Studio now does the
  same search from the same kind of start moment, instead of finding the exact moment.
- Sample results, before → after: Gulika 0 → 11 of 11, Maandi 0 → 11, Bhava Lagna 0 → 11, Hora Lagna 0 → 11,
  Ghati Lagna 0 → 9 of 11 (2 charts 0.02″ off), Sunrise exact 11 → 12 of 12. Sree Lagna unchanged (2 of 12).
- The regression test now also checks Gulika, Maandi, Bhava and Hora Lagna, Sunrise, Sunset and Janma Ghatis.
  It failed when the start moment was changed on purpose (Gulika 11 of 11 wrong), so it can fail.
- ⚠️ The development (300) and hold-out (200) sets were NOT run again: they are on the maintainer's Windows computer.
  So the 6 rows stay "approximate" on the screens until that run.

## Done in 0.1.0 (2026-11-04, first build session)

### Answer key (truth)

- `tools/jhora-oracle`: generates fake charts from a seed and exports JHora's text for each, through a hidden JHora in a
  private window station (own clipboard). Frozen JHora copy (`AutoUpdateOn=0`). 4–5 s per chart. Resumable.
- Answer key made: **300 development charts** (seed 20261104) and **200 hold-out charts** (secret seed), all exported,
  0 failures. Both sets are in the maintainer's private folder.

### Engine (`crates/jhora-engine`, Rust, no UI code)

- Swiss Ephemeris 2.10.03 vendored (`crates/swisseph-sys`), with JHora-compatible models and JHora's ΔT.
- Ephemeris files = the official DE431 files (byte-identical to JHora's), from `tools/fetch-ephemeris.ps1`.
- Calculates: header lines, ayanamsa, sidereal time, Lagna, the 9 planets and nodes (with nakshatra, pada, rasi,
  navamsa, retrograde, chara karaka), sunrise, sunset, Janma Ghatis, tithi, nakshatra, yoga, karana, Vedic weekday,
  lunar year and month (Adhika and Nija), hora / mahakala hora / kaala lords, 16 special points, Vimsottari dasa
  (9 maha dasas × 9 antardasas, true sidereal solar years).
- How JHora does each of these (measured): [`02-jhora-facts.md`](02-jhora-facts.md).

### Measured results (pass rule: `04-test-plan.md` §3)

| Group | Development (300) | **Hold-out (200)** |
|---|---|---|
| Header, ayanamsa, sidereal time | 100 % | 100 % |
| Lagna, Sun … Ketu: longitude | 100 % (exact 83–100 %) | 100 % (exact 88.5–100 %) |
| Nakshatra, pada, rasi, navamsa, (R), karaka of every built row | 100 % | 100 % |
| Tithi, nakshatra, yoga, lunar year and month | 100 % | 100 % |
| Sunrise, sunset, Janma Ghatis | 99.7 % (1 polar chart) | 99.5 % (1 polar chart) |
| Hora, mahakala hora, kaala lords | 100 % | 100 % |
| Vimsottari: maha dasa lords / antardasa dates | 100 % / 99.98 % | 100 % / 100 % |
| Karana | 95 % (fixed karana lords not built) | 93 % |
| Sree, Bhava, Hora, Ghati Lagna, Gulika, Maandi: longitude | 3–27 % (sign 100 %) | 6–27 % (sign 100 %) |
| (2026-12-14, sample of 12 only) Gulika, Maandi, Bhava, Hora / Ghati / Sree | 100 % / 82 % / 17 % | not run |

### App (Tauri 2 frame + HTML/CSS/JS)

- Start page, JHora's tab row (Basics and Dasas work; the others say "Not built yet").
- Basics > Key Info: Rasi and D-9 charts (North Indian), the body table (every row has a status: verified,
  ≈ approximate, not built), the Natal Chart pane. Houses, Amsa rulers, KP: "Not built yet". D-1 ashtakavarga: built in 0.1.2.
- Dasas > Nakshatra dasas: Vimsottari maha dasas with start and end date and time; select a lord for its antardasas.
  Rasi dasas and Other dasas: built in 0.1.4 (approximate).
- Themes (Follow the system, Daylight, Night, Parchment, High contrast) and text size, as in Jhora Kundli.
- Pictures checked by eye: Basics, Dasas (maha dasas) and antardasas, Night theme, sample chart.

### Tests

- `cargo test --workspace`: 20 unit tests + 1 regression test (12 committed fake charts), all pass. Clippy: no warnings.
- The regression test failed when a rule was broken on purpose (so it can fail).

## Open problems (in this order)

1. **Precision of the magnified points.** Sunrise part fixed on 2026-12-14 (see above). Still open:
   - Run the development and hold-out sets again (Windows). If Gulika, Maandi, Bhava and Hora Lagna pass, mark them
     verified on the screens (`screens.rs`, `APPROXIMATE`).
   - Sree Lagna (2 of 12): JHora's internal Moon differs from Studio's by up to 0.0035″ (`02-jhora-facts.md` §7).
     A wider answer key with more Moon digits would help: JHora prints only 0.01″.
   - Ghati Lagna: 2 of 11 sample charts are 0.015″ (0.0002 s) off.
2. **Not found yet:** the lords of the 4 fixed karanas; the "5 min sign" of the horas; the "Mahakala" lord of the kaala line;
   Kaala, Mrityu, Artha Prahara and Yama Ghantaka.
3. **Not built yet:** Vighati, Varnada, Pranapada and Indu Lagna, Prana/Deha/Mrityu/Sookshma/Tri/Chatus/Pancha Sphuta,
   V2–V12, Kunda, arudha padas, the Houses, Amsa rulers and KP sub-tabs, the ashtakavarga of the other divisional charts, JHora's dasas that are not in the export, deeper dasa levels.
4. **Polar charts:** JHora prints Julian day 0 for a missing sunrise. Studio copies that. The maintainer decides if the
   screen must also warn (it is a JHora value, but it is not a real sunrise).
5. **Dasa times** were checked on one chart only (2–4 s later than JHora's screen). Find a source for more charts.
6. **Accessibility checks** (zoom 200/300 %, keyboard, Narrator, contrast, 48 px): NOT RUN yet.
7. **The answer key is small.** 300 + 200 charts (maintainer's choice for the first run). Grow it to thousands.
8. **Install:** CI builds the installers for every platform (`06-builds.md`). They are not signed and not tested by hand yet.

## Next steps

1. Re-run the development and hold-out sets on Windows (they also confirm the 0.1.2 ashtakavarga and the 0.1.4 dasas); then finish open problem 1 (Sree Lagna, Ghati Lagna).
2. Find the rules of open problem 2 (more measurements; JHora's option texts help).
3. Build the missing special points and the Basics sub-tabs (Houses, Amsa rulers, KP; need new JHora sources:
   these values are not in the text export). Houses: first get JHora's default house setting and a picture of
   its Houses sub-tab (fake chart). The books and websites do not agree on JHora's default.
4. Run the accessibility checks. Build the installer.
5. Grow the answer key; make a second hold-out set.

## How to build, run and test

1. Type `./tools/fetch-ephemeris.ps1` (once). It downloads the ephemeris files (about 93 MB) into `ephe/`.
2. Type `npm install` (once).
3. Type `npm run dev` to start the app. Or type `npx tauri build --debug --no-bundle` and start `target/debug/jhora-studio.exe`.
   Test options: `--open-sample`, `--tab=<basics|dasas>`, `--dasa-period=<1-9>`.
4. Type `cargo test --workspace` and `cargo clippy --workspace --all-targets`.
5. Parity: `cargo run --release -p parity -- --set <set folder> --ephe ephe` (`--table`, `--sun-table`, `--hora-table` for measurements).

## Machine set-up (maintainer's laptop, checked 2026-11-04)

| Tool | Version | Notes |
|---|---|---|
| Rust | 1.99.1 stable | rustup, per user, no admin |
| Node.js / npm | 24.18 / 11.18 | The Tauri CLI comes from `npm install` |
| Tauri | 2.12 (CLI 2.12.4) | `tauri-plugin-dialog` 2.8 |
| VS Build Tools 2022 | 17.14 | C/C++ compiler for the Swiss Ephemeris source |
| WebView2 Runtime | comes with Windows 11 | |
