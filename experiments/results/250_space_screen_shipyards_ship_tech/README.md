# 250: the Space screen, shipyards and Earth ship tech

Matt's rulings of Dec 4 ([docs/rulings/battle.md](../../../docs/rulings/battle.md)): the Space
screen's card column, key-beat banners and the arrival fought on it; one build time for every
warship with keels laid as production funds them; Earth ship tech on the Space track. Rules
revision 84 → 85.

## The browser check

`check.mjs` (from `web/`, against `vite preview`) plays 2.1's checkpoint to First Contact and on
until a keel is laid, then checks: the six cards top down, left of Earth; each keel row with an
ETA; every dropdown opening on its breakdown; the oldest keel's ETA run out and the fleet one
larger; a key-beat banner; the Space tile pulsing only with scouts here; timeline 1's own fleet
losing wave 1 on the Space screen, its result banner and Continue on to the fall's scene; in
timeline 2, 40 cheat warships winning wave 1 on the Space screen with the battle strip, the
result banner and Continue back to the calendar; no ✕ and Esc ignored mid-fight (the diff
review's find: closing restarted the fight). All pass. The shots stay in
`out/250_space_screen_shipyards_ship_tech/shots/` (the executor's own check).

## The timeline-1 bar: a paired read (seeds 3989-3994)

248's recipe (`../248_earth_tech_redesign/fresh.sh`, tallied by its `tally.py`): the skilled
player alone (`none`, passive Earth Tech only) and at funnel 20% with 2 Proving Grounds
(`20,2`), timelines 1 and 2, on 248's final-read seeds. Main is 0376bc1 built by
`scripts/baseline.py`. **Two things changed at once** on the branch side: the build time
(fewer ships at the arrival) and ship tech (stronger ships; Fire Control, the first Space
row, sits below what passive alone reaches in every timeline).

| Side | Timeline 1, wave 1 won (none) | (20,2) | Timeline 2, wave 1 won (none) | (20,2) |
|---|---|---|---|---|
| main 0376bc1 | 0 of 6 | 0 of 6 | 3 of 6 | 3 of 6 |
| 250 | 0 of 6 | 1 of 6 (3991: 11 ships, intel rank 4) | 4 of 6 | 6 of 6 |

Fleets at the arrival, mean of six: timeline 1 `none` 8.8 on main and 8.8 here, `20,2` 10.3
and 10.3; timeline 2 `none` 14.2 and 14.7, `20,2` 17.8 and 16.2.

So the bar holds: passive alone never beats timeline 1's first wave; it takes the deliberate
20,2 investment, and that only on one seed of six. Timeline 2's arrival got easier (6 wins
of 12 → 10 of 12), ship tech's doing: a balance warning, not tuned here.

Per-seed tables: [paired_branch.md](paired_branch.md), [paired_main.md](paired_main.md).
The fresh-seed read (4007-4012, after the diff review): [fresh_read.md](fresh_read.md). Timeline 1
wave 1 won 0 of 6 by passive alone, 2 of 6 at 20,2; timeline 2, 4 of 6 each.
