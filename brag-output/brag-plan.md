# Jhora Studio: launch video plan

**Angle:** JHora's numbers, rebuilt from zero, and proven. Show the real app (fake sample chart only), then the proof: 100 % on a hidden hold-out set.
**Tone:** polished, with a night-sky feel (the app's Night theme: indigo accent, gold Lagna).
**Format:** 1920 × 1080, 30 fps, 23.2 s.
**Audience:** JHora users and professional astrologers, including users with low vision.

## Answers

- **What is it?** A free, open-source rebuild of Jagannatha Hora's screens with its own Rust calculation engine.
- **For whom?** JHora users and astrologers who want the same numbers in a modern, readable app.
- **What sets it apart?** Every value is checked against JHora's own output; a hidden hold-out set decides "done".
- **Best claim:** 100 % on 200 hold-out charts for the Lagna and planets, Vimsottari dasas and panchanga (`docs/00-status.md`).
- **Visual hook:** the North Indian chart drawing itself line by line.
- **Real UI shown:** Basics > Key Info, the theme switch, Dasas > Vimsottari, antardasas of one maha dasa.
- **Share line:** see `share-copy.txt`.

## Storyboard

| # | Time | Scene | On screen | Sound |
|---|---|---|---|---|
| 1 | 0.0–3.0 | Hook | "Jagannatha Hora's numbers." / "Rebuilt from **zero.**" | Two low bells, swell |
| 2 | 3.0–6.8 | Reveal | Rasi chart draws itself; "Jhora Studio" + the app's own tagline | Boom, title bell, arpeggio starts |
| 3 | 6.8–12.0 | Basics | App window; body table rows come in; themes: Daylight, Parchment, High contrast, Night | Soft beat, chimes per theme |
| 4 | 12.0–16.0 | Dasas | Pointer clicks Dasas, then the Mars maha dasa; antardasas open | Click bells |
| 5 | 16.0–20.2 | Proof | "Checked against JHora's own output." 3 cards count to 100 % | Chime per card |
| 6 | 20.2–23.2 | Outro | Chart mark, "Jhora Studio", "Free and open source · AGPL-3.0", "Rust engine · Tauri 2 · Basics and Dasas tabs today" | Boom, final chord, fade |

## Privacy

- Only the app's built-in generated sample chart ("TestCityA, TestLand") is shown.
- No JHora program, no JHora screen, no real chart. "JHora" appears only as text.
- The app screens were captured from `target/debug/jhora-studio.exe --open-sample` (WebView2 debug port) and rebuilt
  from the real `ui/styles.css` and the rendered DOM.
