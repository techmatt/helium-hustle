# 617: bug hunt of 585-616

Scope: recent changes since 584's hunt (d0a28b12). Started 3:28am, Dec 31. Fixed: rows 553-558 of
[docs/qa-findings.md](../../../docs/qa-findings.md); left: the rows marked 617 in
[qa-deferred.md](../../../docs/qa-deferred.md). No rules change: `RULES_REVISION` stays 277.

## Rounds

"Normal use" counts bugs an ordinary player would meet; the rest are rare cases and wording. Rounds 1-3
ran side by side.

| Round | Lens | Ended | Normal use | Rare, wording |
|---|---|---|---|---|
| 1 | Programs (607, 615, 616): about 4,500 random slips and their fixes, texts and loads by variable, lists; hunt.mjs A, B | 3:38am | 0 | 5 (553, 555, 556, 557, the deferred note) |
| 2 | Saves, timelines and falls (598, 605, 606, 609, 612): about 45 random careers; hunt.mjs C, D, E, G | 3:38am | 0 | 1 (554) |
| 3 | Space, cards, energy (596, 602-604, 608, 613, 614): about 2,200 random days against the shown figures; hunt.mjs F; the sweep, seed 11 at 1280 light with `HH_NEW=1` | 3:47am | 0 | 0 (558 is the checker's) |
| 4 | The fixed build: hunt.mjs E, H (3x by hand) and A; the sweep's Act 2 at 1920 dark | 3:58am | 0 | 1 (Space's first frame, deferred) |

## Scripts

- `hunt.mjs`: the page, steps A-H, ~5 min. Its header says what each step checks and how to run it.
- `space_open.mjs`: the longest frame as Space opens, ~40 s. Each page fresh, 1920x1080, headless: with the
  turning Earth's WebGL 251, 54 and 36 ms; without it (the still painting) 33, 25 and 18 ms. So the first
  opening's hitch is WebGL's set-up; how long it is on a player's graphics card was not measured.
