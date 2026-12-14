# Jhora Studio

A free, open-source rebuild of the screens and calculations of **Jagannatha Hora 8.0** (JHora), the Vedic astrology
(Jyotish) program by P.V.R. Narasimha Rao, with its **own calculation engine**. The author agreed to a free,
open-source rewrite. No JHora source code is used.

[![Jhora Studio launch video: JHora's numbers, rebuilt from zero](brag-output/brag.gif)](brag-output/brag.mp4)

*23-second video with the built-in sample chart: [MP4 with sound](brag-output/brag.mp4) · [poster](brag-output/brag.jpg)*

**Status: early (0.1.4).** The engine calculates the main values of JHora's Basics and Dasas tabs, and the app shows
them in JHora's layout. Every value is compared with JHora's own output on generated charts; see
[`docs/00-status.md`](docs/00-status.md).

## Goals

1. The numbers match JHora on any chart. A wrong number that looks right is the worst outcome.
2. The same screens and layout as JHora, with a modern look.
3. Charts, tables and text that are easy to read, for users with low vision too.
4. Windows, macOS and Linux from one code base (later: Android, iOS, web).

## Build

You need Rust (rustup), Node.js, and a C compiler (on Windows: Visual Studio Build Tools).

```text
./tools/fetch-ephemeris.ps1      # once: downloads the Swiss Ephemeris data files into ephe/
npm install                      # once: the Tauri command-line tool
npm run dev                      # start the app
cargo test --workspace           # run the tests
```

## How it is checked

JHora runs hidden and exports its text for hundreds of generated (fake) charts. A test tool compares every field of
Jhora Studio with that text. A hidden hold-out set, which nobody fixes against, decides "done".
Details: [`docs/04-test-plan.md`](docs/04-test-plan.md) and [`docs/02-jhora-facts.md`](docs/02-jhora-facts.md).

## Licence

GNU Affero General Public License v3.0 or later ([`LICENSE`](LICENSE)).
The planet positions come from the Swiss Ephemeris (AGPL option), vendored in `crates/swisseph-sys/vendor/swisseph`
with its own licence notice.
