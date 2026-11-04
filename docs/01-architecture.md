# 01: Architecture

**Updated:** 2026-11-04 (version 0.1.0) · Stack decided 2026-10-21: Rust engine + Tauri 2 + plain HTML/CSS/JS.

## 1. The parts

```text
 ui/  (HTML/CSS/JS screens)          shows text and draws charts; no astrology rule
   ^  JSON (Tauri commands)
 src-tauri/  (thin frame)            the window, opening a chart, finding the ephemeris folder
   ^  Rust calls
 crates/jhora-engine/  (the engine)  every astrology rule; no UI code, no Tauri code
   ^                    ^
 crates/jhd/            crates/swisseph-sys/  (vendored Swiss Ephemeris 2.10.03, C, built with cc)
 (.jhd files)

 Tools (not in the app):
 tools/jhora-oracle/  makes the answer key: fake charts + JHora's exports (Windows, hidden JHora)
 tools/parity/        compares the engine with the answer key, field by field
 crates/answer-key/   reads JHora's export text (no maths, no Windows code)
```

| Part | Folder | Job |
|---|---|---|
| Screens | `ui/` | JHora's layout; themes; text size. Data only from the engine |
| Frame | `src-tauri/` | Commands `app_info`, `open_sample`, `open_chart_file`. Keep it thin |
| Engine | `crates/jhora-engine/` | `chart` (positions), `sun`, `panchanga`, `lunar`, `time_lords`, `special`, `dasa`, `screens` (screen data), `report` (JHora's text for each field) |
| Chart files | `crates/jhd/` | Reads and writes `.jhd` (packed values, "negative = east") |
| Swiss Ephemeris | `crates/swisseph-sys/` | Raw bindings; C source in `vendor/swisseph` (AGPL option) |
| Answer-key reader | `crates/answer-key/` | Body table, "Label: value" lines, dasa tables of JHora's export |
| Oracle | `tools/jhora-oracle/` | Generator (fixed algorithm, seed) and batch export |
| Parity | `tools/parity/` | Pass rules, tables, hold-out mode |

## 2. Rules

- Every astrology rule is in the engine. The frame and the screens never calculate.
- Every value on a screen has a status (`screens::Status`): verified, approximate or not built. The screen shows it.
- ⚠️ The Swiss Ephemeris has one global state. All calls go through one lock (`ephemeris::Ephemeris::lock`).
- ⚠️ The wrapper refuses a result that did not come from the data files (no silent Moshier fallback).
- The default compatibility is `Jhora8`: Swiss Ephemeris models of 2.02.01 and JHora's ΔT for every call.
- No raw error dialog: every command returns plain text on error; the screen shows it.

## 3. Data flow when the user opens a chart

1. The frame reads the `.jhd` file (`jhd::parse`) or takes the built-in fake sample chart.
2. The engine calculates the chart (`chart::calculate`) and the screen data (`screens::build`), with the Vimsottari dasa.
3. The frame returns the screen data as JSON. The screens show it.

## 4. Ephemeris files

- The app looks for the folder in this order: `JHORA_STUDIO_EPHE`, the app's resources (`ephe/`, put there by the
  installer), the folder `ephe` of the repo (development builds).
- The files are the official DE431 files (`tools/fetch-ephemeris.ps1`) plus `crates/jhora-engine/data/sefstars.txt`
  (JHora's 2006 Spica, named "JhoraSpica").

## 5. Install (not tested yet)

- Tauri bundle: NSIS, `installMode: currentUser` (no admin). The ephemeris folder is bundled as a resource (about 93 MB).
- Updates: not decided (`AGENTS.md` §10).
