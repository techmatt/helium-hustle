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

The design's four: **Industry, Space, Society, Fringe** (`content/earth_tech_tracks.json`).
Each takes a Cortex sector's color (Industry Logistics' amber, Space Serenity's blue, Society
Logic's green, Fringe Vigilance's violet), `--et-<id>` in `style.css`. A locked track (Fringe
until 2.4 Silenced) shows "Opens with <quest>", gets nothing and can't be ticked; a track
with no upgrades (Fringe, for now) says "No upgrades on this track yet."

## The view

- **Header:** four tiles. **Passive** (a day, on each open track; not counted as sent; less
  Focus's share while Focus runs); **Focus** (its share of passive, Earth Tech control: the record's base plus the ranks'
  (246), and what it redirects a day to the checked tracks, or "nothing checked"; 237);
  **Funnel** (its share with − and + buttons in the engine's step, sending
  `set_earth_tech_funnel`, what it sends a day, the Rationalist multiplier chip on Active
  ("×m Rationalist", the engine's `active_mult`; 237), and the Earth Tech sent this timeline with
  Proving Grounds', what the goals count); **Proving Grounds** (a day, or "none built"). Under them, where the funnel's and Proving Grounds' Earth Tech goes: the ticked
  tracks, or every open one when none is ticked, with a hint.
- **One row per track:** its emblem (the tick, a Cortex socket: lit when ticked, dim when
  not, a lock when locked; a click sends `set_earth_tech_track`), name, rate and points;
  then its upgrades in a chain, evenly spaced, thresholds under them, the line lit in the
  track's color up to the last reached node and on toward the next by the points' share.
- **Nodes are Cortex nodes,** a round socket with the track's emblem. States: reached
  (filled, glowing), next and waiting on a pick (dashed rim), seen in an earlier timeline
  (name muted, "seen in timeline N"), unseen ("??" and its threshold), locked.
- **Time-to-go:** a line under each open track's next node ("279 days to go", from the
  track's rate), or what holds it: "waits for the pick at <threshold>" (an earlier branch,
the engine's `held_back`) or "waits for <quest>" (its `requires`, not done).
- **Hover card** (the Cortex's tooltip): track and threshold; name (or "??"); its effect;
  the quest it needs, if any, and whether it is done; a replacement node's "In place of
  <row>, kept from an earlier timeline" (237); for a reached node the calendar day it was reached; a state line; "Placeholder: numbers".
- **Income breakdown:** collapsible, folded at first: by source (passive less Focus; Focus
  by ideology rank; funnel; Proving Grounds; Active times the Rationalist multiplier) and
  each track's rate by source.
- **Unlock popup:** an upgrade reached while the view is open pops up briefly.
- **Nav dot:** the tile shows the green dot (`dot-ready`) while a branch waits for a pick.

## Branch points

A "Pick one" upgrade (a row with `parts`) is the Cortex's **"Pick one" socket with two
parts**, each shown by its initial letter. Reached, it waits: the track keeps its points
and its later upgrades wait, even past their thresholds. A click on a part sends
`earth_tech_pick` (one click, no confirm; the hover card says first that it holds). **The
choice holds for the timeline:** the other part dims. Placeholder content:

- Industry at 1,300: Lunar Concrete (cheaper upkeep) or Regolith Glass (more storage).
- Industry at 1,600: Fusion Ignition (more Solar Panel energy) or Grid Batteries (storage).
- Space at 1,200: Heavy Lift or Rapid Cycling.

## Not carried over from the 220 mock

Upgrade kinds and their glyphs (a node shows its track's
emblem); a reached node's link to where it unlocked; the MOCK strip, its states and the
cheats-only tile.
