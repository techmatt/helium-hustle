# 252: bug hunt (recent changes since 227: 228-251)

Focus (planner): timeline planning rules (246), the Earth Tech redesign (248: Fringe,
capstones, AEGIS, the Swarm Jammer, Unity, Electrochemistry's row), the UI text pass (249),
the Space screen, shipyards, ship tech and battles on it (250). Findings rows 199-210 and six
deferred rows: [docs/qa-findings.md](../../../docs/qa-findings.md).

## Rounds (2026-12-05, local time)

| Round | Lens / area | Time | User-facing bugs | Wording, polish |
|---|---|---|---|---|
| 1 | Recent changes: a code read of 246-250 (engine and web, two read-only agents, each candidate checked), qa's Act 2 phase with the new *overlap* check | 1:23-1:50am | 10 (an unfinished wave's replay never ending; the fall fought over the next timeline's state; Earth Tech labels over each other and a sideways scroll at 1280; funnel chip and capstone tag cut; capstone tag contrast; faked bolds; a pad's pay without the credit multipliers; a dead Resume mid-battle; timeline 2's banners never shown; intel's change negative at 0) and 3 deferred | 2 (Total Mobilization, "never at this rate to go") |
| 2 | Long run (`drive.mjs`: the live autoplayer at 200x from 2120, audits every 15 s, odd input on battles) | 1:49-2:03am | 3 (a banner over First Contact's scene; Now and arrival labels overlapping; the retire preview stuck after Esc) and 1 deferred | 0 |
| 3 | Odd input on the fall and arrival (`odd.mjs`: reloads mid-fight and on the fall's story, mashed funnel, Esc on a hovered Retire) | 2:04-2:09am | 0 | 0 (thin) |
| 4 | Paths not yet driven (`paths.mjs`: Earth Tech maxed, picks by keyboard, capstones' cards and the screens they touch, 1280 light and 1920 dark) | 2:10-2:14am | 0 and 2 deferred | 1 ("Reached: always on") (thin) |

Stopped on yield after rounds 3 and 4. A full qa sweep and e2e then ran on the fixed build
(2:13-2:39am): e2e's one fail was its own act-band check (row 211, fixed, then green); qa's
three passes found nothing new: ~20 *hidden* a pass, all the deferred banner row (day 320's
scout and warship banners over fold heads, program tabs and chart tabs), the 2.4 s ending
frame (won't fix), and "retire now: back online" ellipsized at 1280 with the cheats toolbar
(249's ellipsis, by design).

## Scripts

Run from `web/` against `vite preview` (`HH_URL=http://localhost:<port>/`), cheats on, from
2.1's saved checkpoint (2120):

- **`drive.mjs`:** the live autoplayer at `HH_DRIVE_SPEED` (200x) for `HH_DRIVE_MIN` minutes;
  every 15 s audits Space, Earth Tech and the Timeline view (`web/scripts/audit.mjs`), checks
  a banner covers nothing it shouldn't, and on a battle tries Space, digits, Esc and a reload.
- **`odd.mjs`:** A, a hovered Retire then Esc; B, the funnel mashed to its ends; D, the fall over
  timeline 1's last day, reloaded mid-fight and on its story, then timeline 2 in 2100; C, a
  wave in timeline 2 won with 40 warships, odd input and a reload mid-fight. Prints `ODD OK`.
- **`paths.mjs`:** jumps past 2160, grants 400,000 Earth Tech, picks every "Pick one" by
  keyboard, reads each capstone's card, audits and shoots Earth Tech, Projects, Ideologies,
  Launch Pads, Research, Space and the Timeline view (and on the arrival's eve).
  `HH_WIDTH`, `HH_THEME`.

Shots go to `out/252_bug_hunt/` (not kept).

## Read

- **The fall holds against odd input** (`odd.mjs`): reloads mid-fight and on the story page
  keep the fight, its backdrop and the clock held; Continue plays timeline 2 from 2100.
- **The live autoplayer through Act 2** (200x, 12 minutes): three timelines, heap 7-35 MB, no
  console error; the save grows ~450 KB a timeline (deferred before).
- **Earth Tech maxed** at 1280 light and 1920 dark: every capstone reached and read, 0 audit
  findings after the fixes; picks work from the keyboard.
- **The overlap check on the old build** found the 8 Earth Tech label overlaps and nothing
  else, once clipped to scroll containers and closed `<details>` skipped.
