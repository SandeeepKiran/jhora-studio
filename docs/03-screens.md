# 03: Screens

**Updated:** 2026-11-04. Goal (`AGENTS.md` §2): the SAME screens and layout as JHora, with a modern look; bigger,
clearer charts and text; no whole-app zoom.

Reference pictures of JHora's Basics and Dasas sub-tabs (fake chart) are in the maintainer's private folder.
They are not in this repo (they show JHora's own screens).

## 1. Layout (as JHora)

1. Top: JHora's main tabs (Chakras, Basics, Strengths, Dasas, Transits, Tajaka, Tithi Pravesha, Mundane, Miscellany).
2. Left: two charts, Rasi above, D-9 below (North Indian; sign number in each house; retrograde in brackets).
3. Right: the area of the tab.
4. Bottom: the sub-tab row and the chart name (like JHora's status bar).

## 2. Built (0.1.0)

| Screen part | State |
|---|---|
| Basics > Key Info: body table | ✅ All 56 JHora rows in JHora's order. Each row: verified, "≈" (approximate seconds) or "Not built yet" |
| Basics > Key Info: Natal Chart pane | ✅ All 19 lines in JHora's blocks. Parts not built say so (for example "5 min sign: not built yet") |
| Basics > Key Info: D-1 ashtakavarga | ✅ (0.1.2) Bhinna rows As … Sa with "*" on the own sign, the sarva total, and the 3 pindas of each row |
| Basics > Houses, Amsa rulers, KP | ❌ "Not built yet" |
| Rasi and D-9 charts | ✅ As, planets, Md, Gk, HL, GL, SL, BB. Arudha padas and PP: not built yet (the screen says so) |
| Dasas > Nakshatra dasas | ✅ Vimsottari maha dasas (start and end, date and time); antardasas of a selected maha dasa; JHora's notes |
| Dasas > Rasi dasas | ≈ (0.1.4) Sudasa (first, JHora's default) and Narayana: maha dasas and antardasas, with a "Dasa:" list. Approximate: rules from the 12 sample charts only |
| Dasas > Other dasas | ≈ (0.1.4) Moola (first, JHora's default), Ashtottari and Kalachakra. Approximate, as above. JHora's other dasas: not built yet |
| Other main tabs | ❌ Disabled, "Not built yet" |

## 3. Readability rules (every screen)

- Text in `rem` units; the text-size setting (Standard, Large, Extra large) changes every screen.
- Click targets 2.75 rem (49.5 px at the standard size) or more.
- Planets big, special points smaller, the Lagna in the accent colour. Never information only by colour
  ("≈" is a character, and the legend says what it means).
- Wide windows: JHora's layout with panes that scroll inside themselves. Narrow windows: one column.
- Tables have captions for screen readers; charts have a text description (houses and bodies).

## 4. Themes

Follow the system, Daylight, Night, Parchment, High contrast (the same as Jhora Kundli, approved by the maintainer).
