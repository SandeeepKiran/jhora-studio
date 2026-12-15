# 04: Test plan

**Updated:** 2026-11-04 · Rules: `AGENTS.md` §8. Format: STE (ASD-STE100) for test cases and bug reports.

## 1. What we test

The engine calculates every value itself. The risk is a value that differs from JHora. So every value is compared,
field by field, with JHora's own text export (the answer key). No book, website or library test is truth.

## 2. Test data

| Set | What | Where | Who can see it |
|---|---|---|---|
| Development set `dev-001` | 300 generated charts, seed 20261104, and JHora's exports | Maintainer's private folder (regenerate from the seed) | Fixers |
| **Hold-out set `holdout-001`** | 200 generated charts, secret seed, and JHora's exports | Maintainer's private folder | ⚠️ Nobody reads its files. The tool prints only pass rates |
| Committed sample | 12 charts of the development set and their exports | `tests/fixtures/generated/dev-001-sample` | Everybody |
| Smoke set | The maintainer's real charts | Maintainer's private folder | Local runs only. ⚠️ Never commit a result, log or picture |

### Chart generator (`tools/jhora-oracle`, generator version 1)

- Years: 55 % 1900–2050, 15 % 1583–1899, 10 % 2051–2400, 10 % 1–1582 (Julian calendar), 5 % −3000–0, 5 % 2401–3000.
- Times: any second of the day. Latitudes: 80 % within ±60°, 15 % 60–66°, 5 % 66–72° (polar day and night).
- Longitudes: any. Time zones: from the longitude, ±30, ±60 or ±15·n minutes, from UTC−12 to UTC+14. Altitude: 0 or up to 4000 m.
- Names: `TestCity0001`, `TestLand`. Never a real person.

### How the answer key is made

JHora runs hidden in a private window station (its own clipboard), one chart at a time, with a **frozen copy** of JHora
(`AutoUpdateOn=0`). The tool saves the basic and the complete export of each chart, replaces line 1 (the `.jhd` path)
with `<chart path>`, keeps a copy of the `jhora.ini` that made the set, and records failures. Measured: 4–5 s per chart.

## 3. Pass rules (decided 2026-11-04, before the first comparison)

- Names, signs, nakshatras, padas, dates and other words: **the same text**.
- Numbers with decimals (longitudes to 0.01″, percentages, clock times, ghatis): the same text **or 1 unit in the last
  printed digit**. The rule handles carries (59.99″ → 00.00″, 23:59:59 → 0:00:00).
- A whole number inside a text (a day, a year, a pada) is a word: it must be the same.
- Counts (ashtakavarga points and pindas, added 2026-12-14): the same text only. This rule is stricter, not wider.
- The exact-match rate is reported next to the pass rate.
- ⚠️ Never widen a rule to make a test pass. A field that the engine does not calculate is listed as "not built", never as a pass.

The code of these rules: `tools/parity/src/rules.rs` (with its own tests).

## 4. Test levels

| Level | Test | Tool | Needs |
|---|---|---|---|
| Unit | `.jhd` reader, ΔT, formats, export reader, pass rules, generator | `cargo test --workspace` | Nothing |
| Regression | Verified fields on the committed sample | `cargo test -p parity --test fixtures` | `ephe` folder (else "NOT RUN") |
| Parity (development) | Every field on 300 charts, with examples of mismatches | `parity --set <dev-001> --ephe ephe` | Answer key |
| **Parity (hold-out)** | Every field on 200 charts, pass rates only | `parity --set <holdout-001> --ephe ephe` | Answer key |
| Screens | Pictures of each screen with the sample chart; accessibility checks (§6) | The app's test options | App build |

## 5. Results

| Run | Date | Charts | Fields with 0 failures | Notes |
|---|---|---|---|---|
| Development | 2026-11-04 | 300 | 212 of 224 | Failures: §7 of `02-jhora-facts.md` (⚠️ rows), fixed karana lords, polar charts, 4 dasa dates |
| **Hold-out** | 2026-11-04 | 200 | **213 of 224** | Same failure groups; Vimsottari 16 200 of 16 200 dates exact |

The regression test failed when the ayanamsa star was changed on purpose (9 of 12 charts), so it can fail.

## 6. Accessibility checks (every screen) — NOT RUN yet

1. Set the window zoom to 100 %, 200 % and 300 %. Make sure that all text is visible and re-flows.
2. Use only the keyboard. Make sure that you can reach every control.
3. Start Windows Narrator. Make sure that it reads each table as a table and each chart as a list of houses.
4. Measure the contrast of the text in every theme. Make sure that it is 4.5 : 1 or more (normal text).
5. Measure each click target. Make sure that it is 48 px × 48 px or more.

## 7. Test cases

### TC-AK-001: The export tool does not change the user's clipboard or JHora

- **Preconditions:** No JHora window is open. A generated chart set is available. The frozen JHora copy has `AutoUpdateOn=0`.
- **Steps:**
  1. Copy a known text to the clipboard.
  2. Export 20 charts with `jhora-oracle export`.
  3. Paste the clipboard into a text box.
  4. Count the `jhora.exe` processes.
- **Expected:** The pasted text is the known text from step 1. No `jhora.exe` process is open. JHora's recent-file list has no chart from step 2.

### TC-PA-001: The hold-out run shows no chart data

- **Preconditions:** The hold-out set is exported.
- **Steps:**
  1. Run `parity --set <holdout-001> --ephe ephe --show 10`.
  2. Read the output.
- **Expected:** The output has only the table of pass rates and the "not built" list. It has no chart name, no date and no longitude.

### TC-EN-001: Studio refuses a Moshier position

- **Preconditions:** A folder without `.se1` files.
- **Steps:**
  1. Start the app with `JHORA_STUDIO_EPHE` set to that folder.
- **Expected:** The start page shows plain text that the planet data files were not found. No chart is shown.

## 8. Bug report template (STE)

```text
ID:           BUG-<number>
Title:        <what is wrong, in 10 words or fewer>
Version:      <Studio version> · JHora 8.0 · Windows <version>
Chart:        <generated chart ID and seed>. Never a real chart.
Field:        <field name of the parity tool, for example Moon.longitude>
Preconditions:
  - <state before step 1>
Steps:
  1. <one action>
Expected:     <JHora's text>
Actual:       <Studio's text>
Evidence:     <file names. Line 1 of every export replaced>
```
