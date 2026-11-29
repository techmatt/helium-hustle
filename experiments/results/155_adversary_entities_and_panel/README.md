# 155: adversary entities and panel

Adversaries became counts of entities (speculator funds, rival crews) on rules 54
([docs/rules/attention.md](../../../docs/rules/attention.md)). The Adversaries view got one
card per adversary seen, the left column an Adversaries tracker, and the scene art moved to
the right panel's foot with Recent Activity truncated above it.

## Placeholder numbers

Read with `crates/hh-sim/examples/adversary_probe.rs` (`cargo run --release -p hh-sim
--example adversary_probe -- "author:plan=medium" <seed> <retirements>`): each day's
speculator pressure and fund count in one sim career. Beside them it computes the Attention
that rules 53's formula would have reached on the same launches (1 per unit, 0.5 a day lost,
present at 500; the probe leaves out rules 53's gap decay).

- Launches come in pad-sized lumps (about 100 units) every few hundred days: about 1–1.5
  units a day over a run. A first try at 0.5% pressure decay a day never reached the
  first mark.
- At `speculator_decay` 0.002, seed 3200 (`author:plan=medium`, 4 retirements): the first
  fund arrived on run 2, day 1331. The old formula crossed 500 on run 2, day 1183. At most
  1 fund at once, and the fund left late in run 2 once launches thinned. Seed 3201 reached
  neither.
- Fresh seeds 3300-3303 (same player, 4 retirements): only 3303 brought speculators either
  way, rules 53 on run 3, day 1158 and the first fund on run 3, day 1209, at most 1 fund.
- A steady rate `L` units a day settles the pressure at `L / decay`. With marks at
  500 × 3^(n−1), heavier selling holds more funds: 1 from 500, 2 from 1,500, 3 from 4,500.
- Rivals: `rival_decay` 0.0005 is a draft, not read in a sim (Act 2 only), and is not the
  same as rules 53's linear 0.02 a day. At the mark of 100 it loses 0.05 a day, and a
  1,825-day gap keeps about 40% of the pressure (rules 53 lost a flat 36.5), so a crew
  under about 250 pressure is gone after a retirement.
- The probe's rules-53 side leaves out rules 53's gap decay (912 over a gap) and reads
  each day's cargo back from the pressure. A carried-over old Attention therefore reads
  high after a retirement; compare first arrivals within a run.

## Plans

`configs/sim/plans/rules54.json` replaces `rules53.json`. Every tier was re-searched on
rules 54 with the settings rules 53 recorded (seeds 100-103, each tier's budget, max ticks,
starts and knobs), using [search_all.sh](search_all.sh). `--write` writes the compiled-in
file plus its one tier, so a rebuild runs between tiers. The whole set took about 20
minutes on 6 threads, skilled 5.5 of them.

Six of the nine plans came back identical. Three moved, as summed days on the search seeds:

| Tier | Rules 53 | Rules 54 |
|---|---|---|
| skilled | 9,532 days, 79,306 credits | 9,532 days, 79,602 credits |
| axis_humanist_skilled | 9,976 | 10,204 |
| axis_nationalist_skilled | 10,372 | 10,338 |

## Browser check

`check.mjs` (against `vite preview`; `HH_URL=http://localhost:<port>/ node …/check.mjs`),
12 of 12 pass:

1. Start from scenario `everything`. The save is patched to 1 fund at 1,000 pressure, with
   Speculator Analysis bought; the tab stands down (a synthetic `storage` event, so its
   `pagehide` writes nothing), the patch is read back, and the page reloads.
2. The left block reads "Speculators · 1 fund", and a click opens the view. The card counts
   1, says "Every unit of cargo you launch", lists Disrupt (unlocked), and shows the
   placeholder portrait.
3. Program A running Disrupt Speculators drives the fund out: the count goes 1 → 0. With
   pressure still past the mark, a fund keeps coming back and being driven out.
4. Program cleared, no launches: jumps ahead to pressure 130. The count is 0, the card is
   kept at 0, and the left block hides.
5. Right panel: the scene art is the column's last element. Recent Activity (50 lines) is
   cut off above it with "Show all", which expands it. At 1440x900 with scenario
   `everything`, the column is just too short for even the shortest list, so it scrolls a
   little.
6. In a 1300 px window the column needs no scroll: the list grows into the height left
   (about 515 px, still cut off) and its filter sits just above the art.

Shots: [155_adversaries_card.png](155_adversaries_card.png),
[155_left_tracker.png](155_left_tracker.png), [155_right_panel.png](155_right_panel.png),
[155_right_panel_tall.png](155_right_panel_tall.png)
(also in the Drive screenshots folder).

## Art

[art/README.md](art/README.md): picker `adversary_art_r1`, 7 portraits of the speculators
plus `current` (no portrait). Until Matt picks, the card's slot shows the Adversaries nav
painting (`web/src/ui/adversaries.tsx`, `Portrait`). A pick ships as
`web/src/assets/adversaries/speculators.webp`, which the card and tracker pick up by name.
