# 00: Status

**Updated:** 2026-11-04 · **Version:** 0.1.3 · **Stage:** engine core + answer key + first Basics and Dasas screens

## Done in 0.1.3 (2026-12-14): builds for every platform

- GitHub Actions: tests and clippy on Linux, Windows and macOS for every push to `main` and every pull request.
- Installers as workflow artifacts: Windows x64 and ARM64 (NSIS), macOS universal (`.dmg`), Linux x64 and ARM64
  (`.deb`, `.rpm`, `.AppImage`), Android ARM64 (debug `.apk`). Not code-signed. Details: [`06-builds.md`](06-builds.md).
- The frame code moved from `src-tauri/src/main.rs` to `lib.rs`, so that Android can start it. No change on the desktop.
- Narrow screens: the dasa table scrolls inside its pane.
- Android is not usable yet: the app does not find the ephemeris files there (`06-builds.md` §4).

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

### App (Tauri 2 frame + HTML/CSS/JS)

- Start page, JHora's tab row (Basics and Dasas work; the others say "Not built yet").
- Basics > Key Info: Rasi and D-9 charts (North Indian), the body table (every row has a status: verified,
  ≈ approximate, not built), the Natal Chart pane. Houses, Amsa rulers, KP, D-1 ashtakavarga: "Not built yet".
- Dasas > Nakshatra dasas: Vimsottari maha dasas with start and end date and time; select a lord for its antardasas.
  Rasi dasas and Other dasas: "Not built yet".
- Themes (Follow the system, Daylight, Night, Parchment, High contrast) and text size, as in Jhora Kundli.
- Pictures checked by eye: Basics, Dasas (maha dasas) and antardasas, Night theme, sample chart.

### Tests

- `cargo test --workspace`: 20 unit tests + 1 regression test (12 committed fake charts), all pass. Clippy: no warnings.
- The regression test failed when a rule was broken on purpose (so it can fail).

## Open problems (in this order)

1. **Precision of the magnified points.** Sree, Bhava, Hora, Ghati Lagna, Gulika and Maandi have the right sign and
   nakshatra, but their seconds differ (up to about 0.3″). Cause: they magnify the Moon's 0.003″ noise and a ±0.003 s
   sunrise difference. Next: copy the 2.02 bisection of the sunrise exactly; find the Moon's 0.003″.
2. **Not found yet:** the lords of the 4 fixed karanas; the "5 min sign" of the horas; the "Mahakala" lord of the kaala line;
   Kaala, Mrityu, Artha Prahara and Yama Ghantaka.
3. **Not built yet:** Vighati, Varnada, Pranapada and Indu Lagna, Prana/Deha/Mrityu/Sookshma/Tri/Chatus/Pancha Sphuta,
   V2–V12, Kunda, arudha padas, the Houses, Amsa rulers and KP sub-tabs, ashtakavarga, the other dasas, deeper dasa levels.
4. **Polar charts:** JHora prints Julian day 0 for a missing sunrise. Studio copies that. The maintainer decides if the
   screen must also warn (it is a JHora value, but it is not a real sunrise).
5. **Dasa times** were checked on one chart only (2–4 s later than JHora's screen). Find a source for more charts.
6. **Accessibility checks** (zoom 200/300 %, keyboard, Narrator, contrast, 48 px): NOT RUN yet.
7. **The answer key is small.** 300 + 200 charts (maintainer's choice for the first run). Grow it to thousands.
8. **Install:** CI builds the installers for every platform (`06-builds.md`). They are not signed and not tested by hand yet.

## Next steps

1. Fix open problem 1 (it blocks 6 rows of the body table).
2. Find the rules of open problem 2 (more measurements; JHora's option texts help).
3. Build the missing special points and the Basics sub-tabs (Houses, Amsa rulers, KP; need new JHora sources:
   these values are not in the text export).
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
