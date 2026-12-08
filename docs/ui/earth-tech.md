# Earth Tech view

The Earth Tech takeover (`web/src/ui/EarthTechView.tsx`, helpers `earthTechData.ts`), opened
by the engine's `earth_lab` nav tile ("Earth Tech"), which opens with the reveal. It renders
`view.earth_tech` (`crates/hh-core/src/view/earth_tech.rs`; the rules:
[rules/earth_tech.md](../rules/earth_tech.md)) and sends the three Earth Tech actions; it
computes no rate or split itself (each track's rate by source comes from the engine).
Before a timeline runs the view is null and the takeover says no timeline is running yet;
after the victory it says Earth Tech ended with the victory. It is drawn in the Cortex's visual language
(`Cortex.tsx`), copied, not imported (220; ruling: [rulings/ui-views.md](../rulings/ui-views.md)).

## Tracks

The design's four: **Industry, Aerospace (Space until 270), Society, Fringe** (`content/earth_tech_tracks.json`).
Each takes a Cortex sector's color (Industry Logistics' amber, Aerospace Serenity's blue, Society
Logic's green, Fringe Vigilance's violet), `--et-<id>` in `style.css`. A track a quest opens
shows "Opens with <quest>" until then, gets nothing and can't be ticked. A track a scene opens
(Fringe: Dr. Quinn's forum scene in timeline 1, open from day 0 in later ones) isn't shown at
all until it opens (Matt, 2026-12-07; 289): no row, tick box, lever line, breakdown row or name
in the targets text; nothing upcoming telegraphed. The view knows one by the engine's track
`hidden` (`earthTechData.ts`, `hiddenTrack`). Fringe,
open, says "no growth of its own, no Focus" under its points (248). Every track ends in its
**capstone** (248): a larger node with a gold glow and a "Capstone" tag; its card's kind line
reads Capstone.

## The view

- **Header:** four tiles. **Passive** (a day, on each open track that grows on its own; not counted as sent; less
  Focus's share while Focus runs); **Focus** (its share of passive, Earth Tech control: the record's base plus the ranks'
  (246), and what it redirects a day to the checked tracks, or "nothing checked"; 237; "no checked track takes Focus" with only Fringe checked, 248);
  **Funnel** (its share with − and + buttons in the engine's step, sending
  `set_earth_tech_funnel`, what it sends a day, the Rationalist multiplier chip on Active
  ("×m Rationalist", the engine's `active_mult`; 237), and the Earth Tech sent this timeline with
  Proving Grounds', what the goals count); **Proving Grounds** (a day, or "none built"). Under them, where the funnel's and Proving Grounds' Earth Tech goes: the ticked
  tracks, or every open one when none is ticked, with a hint.
- **The row scale** (268): above the tracks, each row's threshold once (the engine's
  `thresholds`), over its column; no node shows its own threshold.
- **One row per track:** its emblem (the tick, a Cortex socket: lit when ticked, dim when
  not, a lock when locked; a click sends `set_earth_tech_track`), name, rate and points;
  then its 12 slots, one per shared row, lined up with every other track's (268): each
  upgrade in its row's slot, a row the track leaves empty an **empty slot** (a dim dashed
  socket, "Row k: empty"). The line runs to the last row's node, lit in the track's color up
  to the last reached node and on toward the next by the points' share.
  A node's labels keep to its slot (at 1280 about 64 px), a long name or "seen in timeline
  N" cut with an ellipsis, whole in its title and the hover card (252).
- **Nodes are Cortex nodes,** a round socket with the track's emblem. States: reached
  (filled, glowing), next and waiting on a pick (dashed rim), seen in an earlier timeline
  (name muted, "seen in timeline N"), unseen ("??"), locked. 270: each open track's next
  node not reached shows its name (and card) even unseen, as does a row flagged `shown` in
  content; the engine says which (`known`). Each open track's label carries its track
  passive's line (its text, and its factor once a node is reached).
- **Time-to-go:** a line under each open track's next node ("279 days to go", from the
  track's rate; "not growing now" at a rate of 0), or what holds it: "waits for <quest>" (its `requires`,
not done). An unpicked branch holds nothing up (293).
- **Hover card** (the Cortex's tooltip): track, kind (Upgrade, Pick one, "<Branch> Axiom", Capstone),
  row and threshold; name (or "??"); its effect; its add-on, if any ("+ add-on: ...", 268);
  the global project it (or the part hovered or picked) opens, if any ("Opens the global
  project ...", 248); the quest it needs, if any, and whether it is done; for a reached node the calendar day it was reached; a state line (a
  reached node: on for the rest of the timeline); "Placeholder: numbers".
- **Income breakdown:** collapsible, folded at first: by source (passive less Focus; Focus
  by ideology rank; funnel; Proving Grounds; Active times the Rationalist multiplier) and
  each track's rate by source, a project's daily grant (the Fringe Institute's) its own column.
- **Unlock popup:** an upgrade reached while the view is open pops up briefly.
- **Cheats' reveal** (Matt, 2026-12-07; 289): with Cheats on, every "??" node shows its name,
  effect, pick options and card, its name in italics, tagged "cheats: ??", and a track not
  open yet shows, dimmed and tagged "cheats: hidden, not open". Display only, from the view's
  `name`, `description` and `parts`: no action, nothing recorded as seen, not cheated.
- **Nav dot:** the tile shows the green dot (`dot-ready`) while a branch waits for a pick.

**The Cortex** (268): its Axioms line adds "(N from Earth Tech)" while Earth Tech's Axiom nodes
give some.

## Branch points

A "Pick one" upgrade (a row with `parts`) is the Cortex's **"Pick one" socket with two
parts**, each shown by its initial letter. Reached, it waits for a pick and gives nothing
until then; its track's later upgrades are reached at their thresholds as usual (293). A
click on a part (or a program's `pick` line) sends
`earth_tech_pick` (one click, no confirm; the hover card says first that it holds). **The
choice holds for the timeline:** the other part dims. Content (271's grid,
[rules/earth_tech_rows.md](../rules/earth_tech_rows.md)): Industry R7 (Superconductive Data
Center or Ice Extractors +25%), Aerospace R5 (Heavy Lift or Mass Driver energy −50%), Fringe's
First Results (the Fringe Institute project or Fringe Dividends, 248).

## Not carried over from the 220 mock

Upgrade kinds and their glyphs (a node shows its track's
emblem); a reached node's link to where it unlocked; the MOCK strip, its states and the
cheats-only tile.
