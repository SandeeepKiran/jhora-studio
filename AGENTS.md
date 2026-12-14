# Jhora Studio — Agent Rules

> Read this file first. It is the single source of truth for this project. Then read `docs\00-status.md`.
> **Status: 🟢 BUILDING. Version 0.1.4 (2026-12-14):** engine core, answer key (300 + 200 charts), first Basics and Dasas screens, D-1 ashtakavarga, 5 more dasas.
> This file is public. Never add personal data, real birth data or private file paths to it.

## 1. What this project is
- Jhora Studio is a new, open-source Vedic astrology (Jyotish) app with its **own calculation engine**.
- It rebuilds the screens and calculations of **Jagannatha Hora 8.0** (JHora) by P.V.R. Narasimha Rao.
  The author agreed to a free, open-source rewrite. No JHora source code exists for us, and we use none.
- Platforms: Windows, macOS, Linux (x64 and ARM). Later: Android, iOS and web.
- Users: JHora users and professional astrologers, including users with low vision.
- Default settings: North Indian chart style, English.
- Sister project: **Jhora Kundli** (modern screens on top of the real JHora, Windows only). Keep the two projects separate.

## 2. Goals (priority order)
1. **Numbers match JHora on ANY chart**, not only on the test charts. Never hide a mismatch.
   A wrong number that looks right is the worst outcome.
2. Show the SAME screens and layout as JHora, with a modern look. Think "new CSS on the same website". Do not redesign.
3. Make charts, tables and text easy to read: bigger and clearer. Do NOT use whole-app zoom as the fix.
4. Run on every platform in §1 from one code base.
5. Never show a raw error dialog to the user. Catch the error, log it, show plain text.

## 3. Scope
- First screens (the most-used ones):
  1. JHora's **Basic** tab.
  2. JHora's **Dasas** tab.
- After that: ALL other JHora tabs, features and functions.
- Do not drop a JHora feature without the maintainer's approval.

## 4. Architecture (decided)
- **Engine:** a plain **Rust library**. It has NO Tauri code and NO UI code inside.
  Why: a future Tauri upgrade, a web version or a mobile app then changes only the frame, not the maths.
- **Window frame:** **Tauri 2**. Keep it thin: it only connects the engine to the screens.
- **Screens:** plain **HTML / CSS / JS**. Why: the web stack re-flows correctly at 200 % and 300 % zoom.
- **Planet positions:** **Swiss Ephemeris**, latest version (2.10.03 or newer).
  JHora uses an old version (2.02.01). If tests show a difference, add a "JHora-compatible" setting that matches it.
- Write all astrology rules (vargas, dasas, special lagnas, panchanga, strengths, and so on) in our own Rust code.
- Parts: `crates\jhora-engine\` (all rules), `crates\swisseph-sys\` (vendored Swiss Ephemeris C source), `crates\jhd\`
  (`.jhd` files), `crates\answer-key\` (reads JHora's export), `src-tauri\` (frame), `ui\` (screens),
  `tools\jhora-oracle\` (makes the answer key), `tools\parity\` (compares). Details: `docs\01-architecture.md`.
- Every value on a screen has a status: verified, approximate or not built. Never show a value with a higher status than it has.

## 5. Where the truth comes from
- The **real JHora** is the answer key. Its text export of each chart is the truth, field by field.
- Do NOT use a library's own tests, a book example or a website as truth. Only JHora's output decides.
- You can use debugging tools on `jhora.exe` ONLY to explain a mismatch.
  ⚠️ Never copy decompiled code into this repo. Write our own code from the measured behaviour.

## 6. Private files (outside this repo)
- The real JHora app, its installers, the test charts, the answer-key exports and the export scripts are NOT in this repo.
- The maintainer gives their location in the prompt. If you do not have it, ask.
- ⚠️ Never copy those files into this repo. Never upload them. Never quote their paths in this repo.
  Why: JHora is not our software, and the test charts are real people's birth data.

## 7. Known facts about JHora (do not rediscover)
**Calculation settings**
- ⚠️ JHora's default ayanamsa is **True Chitrapaksha** (`SE_SIDM_TRUE_CITRA`, 27), NOT Lahiri.
  Why it matters: the wrong ayanamsa moves every longitude by about 41″ and looks like an ephemeris bug. Fix this first.
- JHora uses **mean** Rahu/Ketu by default (`TrueNodes=0`).
- JHora loads the full Swiss Ephemeris data files (`.se1`). Our engine must load them too.
  Why: without them, Swiss Ephemeris silently uses the less accurate Moshier model, and the numbers drift.
- JHora's settings file is `jhcore\jhora.ini` (inside the JHora folder). Its registry key is `HKCU\Software\Jagannatha Hora`.
- JHora has an auto-updater (`AutoUpdateOn=1` by default). Set `AutoUpdateOn=0` before you make answer-key exports.
  Why: an answer key that updates itself is not an answer key.
- Keep a copy of the exact `jhora.ini` used for each set of exports, next to the exports.

**Places and charts**
- Compare charts by latitude and longitude only, never by city name. Why: atlases differ.
- `.jhd` file traps: times are packed `HH.MMSS`; a negative longitude means EAST; line 15 = Julian/Gregorian calendar flag; line 18 = sex flag.

**Getting the answer key out of JHora**
- `jhora.exe "<chart>.jhd"` opens a chart. There is no batch mode and no command-line export.
- JHora is an MFC app. Send menu commands with `PostMessage(WM_COMMAND, id)` to its main window. No focus is necessary.
- Command `32983` = Copy complete calculations (about 50 KB of text). Command `32982` = Copy basic calculations.
- The export goes through the Windows clipboard. Run exports one at a time.
  Check every capture: it must contain `Ayanamsa:` and `Sidereal Time:`.
- Close every `jhora.exe` process that you start. Never close a JHora window that a person opened.
- `tools\jhora-oracle` does all of this in a private window station (own clipboard). The message box after a copy has one
  button with ID 2; wait until the button exists before you click it.

**How JHora calculates (measured 2026-11-04; all rules and numbers in `docs\02-jhora-facts.md`)**
- ⚠️ Use the Swiss Ephemeris models of 2.02.01 AND JHora's own ΔT (`delta_t.rs`). Why: the ΔT of 2.10 moves the Moon by 8″ in 2028.
- ⚠️ Use the DE431 ephemeris files (`tools\fetch-ephemeris.ps1`), not the 2026 DE441 files. JHora's files are byte-identical to them.
- Planets: true positions without nutation (`SEFLG_TRUEPOS | SEFLG_NONUT`). Lagna: ascendant with nutation.
- Ayanamsa: Spica's true position without nutation − 180°, with JHora's 2006 Spica data ("JhoraSpica" in our star file).
  ⚠️ Swiss Ephemeris 2.10 ignores the star file for names that start with "Spica".
- ⚠️ JHora's printed ayanamsa and the Lagna's ayanamsa use UT as if it were TT. The planets use the correct TT.
- Sunrise: the Sun's true position, centre of the disc, true altitude 0 with solar parallax, no refraction.
- Vimsottari: "true sidereal solar years" (a year = 360° of the sidereal Sun).

## 8. Testing rules (QA-first)
**Why these rules exist:** an earlier attempt passed its tests only on the few charts used to fix bugs. Every new chart was wrong.
- Never judge correctness on the same charts you used to fix bugs.
- Generate MANY charts (thousands: random dates, times, places, both hemispheres, BC and AD). Export JHora's text for each.
- Keep a hidden **hold-out set** that fixers never see. Only the hold-out set decides "done".
- Use the few real charts only as a final smoke test, never as the target.
- Use ONLY generated (fake) charts in this repo: tests, fixtures, screenshots, docs, bug reports.
- Set a written tolerance for each field before you compare. Never widen a tolerance to make a test pass.
- Measure, do not infer. A check that you did not run did not pass.
- Accessibility checks: zoom 100 / 200 / 300 %, screen reader, contrast, touch targets of 48 px or more.
- Write test cases and bug reports in STE (ASD-STE100), in `docs\`.
- Test plan, pass rules and results: `docs\04-test-plan.md`. The pass rules are in `tools\parity\src\rules.rs`.
- ⚠️ The hold-out set: never open its files, never print its charts. Run `parity` on it only to decide "done".
  The tool prints only pass rates for it. Do not fix a rule from a hold-out result; find the cause on the development set.

## 9. Planned steps after the engine is built
- **Candidate library test.** Score other open-source Jyotish libraries against the JHora answer key, field by field.
  First candidates: `vedic-calc` (AGPL-3.0) and `Enard52/vedic-astrology-toolkit`.
  Why: no library has independent accuracy data. If one matches a field better, study why.
  Use their code only if the licence allows it.

## 10. Open decisions
- How the app gets installed (installer, no admin, updates) on each platform. Now: NSIS per user (not tested).
- Polar charts: JHora prints Julian day 0 when the Sun does not rise. Studio copies it. Must the screen also warn?
- The size of the next answer key (now 300 + 200 charts; `AGENTS.md` §8 asks for thousands).
- Swiss Ephemeris licence: AGPL is free, a commercial licence is paid. Check this before any paid version.
- The "Jhora" name: check that it is acceptable before any paid version.

## 11. Repo, licence, GitHub
- Licence: **GNU AGPL-3.0** (the latest version). When you create the repo, put the official text from gnu.org in `LICENSE`.
  Why: it matches the original author's wish (free for everyone), and the free Swiss Ephemeris is AGPL.
- ⚠️ **Cursor writes the code. Only Claude Code does git and GitHub work** (decided 2026-11-04). Agents in Cursor never run git or GitHub commands.
- The folder is not a git repo yet. Claude Code makes the repo when the maintainer asks.
- Never commit:
  - JHora files (`.exe`, `.dll`, fonts, atlas, installers, settings files), ephemeris data files (`ephe\`).
  - Real `.jhd` charts, their exports or their screenshots. Pictures of JHora's own screens.
  - The answer-key sets (private folder). Only the generated sample in `tests\fixtures\generated\`.
  - Personal data or local private paths.
- Before every push, run the privacy pass (`docs\05-privacy.md` §4).
- Bump the version on every app change. The version is in the root `Cargo.toml` (`workspace.package.version`).
- No AI co-author lines or "Generated with" text in commits or PRs.

## 12. How agents work here
- Use PowerShell 7.
- Put temporary files in the session scratchpad, never in this folder.
- Keep JHora's settings unchanged. If a test changes them, restore the clean settings backup.
- Write code comments in STE. Readable code over clever code.
- Write this file in STE-lite. When the maintainer makes a decision, add it to §13 and remove it from §10.
- Build: `./tools/fetch-ephemeris.ps1` (once), `npm install` (once), then `npm run dev`, or
  `npx tauri build --debug --no-bundle`. Test options of the app: `--open-sample`, `--tab=<basics|dasas>`, `--dasa-period=<1-9>`.
- Test: `cargo test --workspace` and `cargo clippy --workspace --all-targets` (no warnings).
  The regression test prints "NOT RUN" without the `ephe` folder (that is not a pass).
- Parity: `cargo run --release -p parity -- --set <set folder> --ephe ephe`. The set folders are in the private folder.
- To make more answer keys: `jhora-oracle generate`, then `jhora-oracle export` with the FROZEN JHora copy (private folder).
  Copy the tool `.exe` to the scratchpad first, so a rebuild does not break a long export.
- Keep `docs\00-status.md` up to date at the end of each work session.

## 13. Decisions log
| Date | Decision | Why |
|---|---|---|
| 2026-10-21 | Own engine, cross-platform, separate from Jhora Kundli | Works without JHora, on every platform |
| 2026-10-21 | Rust engine library + Tauri 2 frame + HTML/CSS/JS screens; no Tauri inside the engine | Platform reach; framework upgrades touch only the frame |
| 2026-10-21 | Swiss Ephemeris, latest version; JHora-compatible setting only if tests need it | JHora uses Swiss Ephemeris |
| 2026-10-21 | Licence = AGPL-3.0 | Original author's wish; free Swiss Ephemeris is AGPL |
| 2026-10-21 | Truth = JHora export answer key, thousands of charts + hidden hold-out set | Stops overfitting |
| 2026-11-02 | First screens = **Basic** tab + **Dasas** tab. Then all other tabs and features | Most-used screens |
| 2026-11-02 | Candidate library test runs AFTER our engine is built | Measure, do not trust READMEs |
| 2026-11-02 | `AGENTS.md` written. Set-up only; the maintainer decides the build date | Prep before the build |
| 2026-11-04 | **Build started** (the maintainer said "build") | — |
| 2026-11-04 | **Cursor writes the code. Claude Code makes the repo and does all git and GitHub work** | Same as Jhora Kundli |
| 2026-11-04 | First answer key: **300 development + 200 hold-out** charts | Maintainer's choice for the first run; grow later |
| 2026-11-04 | Pass rule: words, signs, dates exact; numbers exact or 1 unit in the last printed digit; exact rate reported | Written before the first comparison |
| 2026-11-04 | Answer keys come from a **separate frozen JHora copy** (`AutoUpdateOn=0`); the original copy stays untouched | An answer key must not update itself |
| 2026-11-04 | JHora-compatible mode is the default: SE 2.02.01 models, JHora's ΔT, DE431 files, JHora's 2006 Spica | Measured: needed to match JHora (`docs\02-jhora-facts.md`) |
