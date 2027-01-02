# Earth Tech view

The Earth Tech takeover (`web/src/ui/EarthTechView.tsx`; a node and its card: `EarthTechNode.tsx`;
helpers: `earthTechData.ts`), opened
by the engine's `earth_lab` nav tile ("Earth Tech"), which opens with the reveal. It renders
`view.earth_tech` (`crates/hh-core/src/view/earth_tech.rs`; the rules:
[rules/earth_tech.md](../rules/earth_tech.md)) and sends the three Earth Tech actions; it
computes no rate or split itself (each track's rate by source comes from the engine).
Before a timeline runs the view is null and the takeover says no timeline is running yet. It is drawn in the Cortex's visual language
(`Cortex.tsx`); three tracks' emblems are the Cortex's own glyphs, read from `cortexGlyphs.ts` (521;
ruling: [rulings/ui-views.md](../rulings/ui-views.md)).

## Tracks

The design's four: **Industry, Aerospace (Space until 270), Society, Fringe** (`content/earth_tech_tracks.json`).
Each takes a Cortex sector's color (Industry Logistics' amber, Aerospace Serenity's blue, Society
Logic's green, Fringe Vigilance's violet), `--et-<id>` in `style.css`. A track a scene opens
(Fringe: Dr. Quinn's forum scene in timeline 1, its card *Fringe Research* right after it (582), open from day 0 in later ones) isn't shown at
all until it opens (Matt, 2026-12-07; 289): no row, tick box, lever line, breakdown row or name
in the targets text; nothing upcoming telegraphed. The view knows one by the engine's track
`hidden` (`earthTechData.ts`, `hiddenTrack`). Fringe,
open, says "This track grows only from Focus, its own project, and the Earth Tech you direct." under its points (444). Every track ends in its
**capstone** (248): a larger node with a gold glow and a "Capstone" tag.

## The view

- **The top** (368): Earth Tech a day is the header's chip (415), its split into Earth's
  own and what you direct on hover (the tracks' engine parts summed, `dayTotals`). The body
  opens with two groups. **Earth's own research**
  (Passive): "Earth's scientists make 33.0/day, distributing their research between
  Industry, Aerospace and Society." (the open tracks that grow on their own, and Fringe while Focus sends it a share); once a
  project (444), a Cortex Knowledge Exchange (449) or a Rationalist rank (515) adds to it, a line per source, the engine's
  `own_sources` ("Earth's scientists: +33.0/day", "Science Institute Grant: +4.4/day", "Knowledge
  Exchange (Cortex): +3.3/day", "Rationalist rank 5: +2.5/day"). A line under it names what
  those tracks started the timeline with (548; the view's `start`): 50,000 each, by 2120.
  **Directed by you:** **Focus** (its share, "of Earth's own research goes to the tracks you
  tick", what it sends a day, the "Theorem ×1.02" chip while a Cortex Theorem multiplies it (448), and one line per
  source: your Earth Tech record, each project's
  (`focus_projects`: "Science Institute Grant: +2%"); 237, 246); **Funnel** (its share on a 0-100% slider in the engine's
  step, Matt Dec 14, sending `set_earth_tech_funnel`; "of the new science you don't
  use each day becomes Earth Tech", what it really sends a day (606), and the same chip, the engine's `active_mult`,
  whose hover says it multiplies Focus and the Proving Grounds too (446: not a track's own project); the funnel's and Other income's rates have
  it in, summed from the tracks' engine parts); **Other income** (one line per source:
  "Proving Grounds ×6: +12.0/day" or "none built", each track's project grant, what a Cortex talent adds with
  the day's Fund commands (516), more sources to come; and "Sent this timeline", what the goals count); and one line for where it goes ("The
  Earth Tech you direct is split evenly between Industry and Fringe": the ticked tracks, or
  every open one with none ticked), then one line per bonus to the tracks' gains, by source
  (516: "Every track gains ×1.1 (Wave achievement: Second Wave Broken), counted in these rates.").
- **The row scale** (268): above the tracks, "Tech level", the positions 1 to 12 (431), over
  "Points to reach", each row's threshold once (the engine's `thresholds`), each over its
  column; no node shows its own threshold.
- **One row per track:** its emblem (the tick, a Cortex socket: lit when ticked, dim when
  not, a lock when locked; a click sends `set_earth_tech_track`), name, rate and points;
  then its 12 slots, one per shared row, lined up with every other track's (268): each
  upgrade in its row's slot, a row the track leaves empty an **empty slot** (a dim dashed
  socket, "Tech level k: empty"). The line runs to the last row's node, lit in the track's color up
  to the last reached node and on toward the next by the points' share. A ticked row
  (Matt, Dec 14) has its whole border in the track's color and a darker tone over the row.
  A node's labels keep to its slot (at 1280 about 63 px): a long name wraps to three lines
  (four below 1600 px, 461: a branch shows both its names), breaking only at spaces (398) and after its own hyphen
  (458), and one with a word too long for a slot below 1600 px has a short form there
  (`SHORT_NAMES`, 461: "Dreadnought" for Dreadnought-class), so none is cut; and
  "seen in timeline N" on one line (two below 1600 px), each whole in the hover card (252).
- **Nodes are Cortex nodes,** a round socket with the track's emblem. States: reached
  (filled, glowing), next and waiting on a pick (dashed rim), seen in an earlier timeline
  (name muted, "seen in timeline N"), unseen ("??"), locked. 270: each open track's next
  node not reached shows its name (and card) even unseen, as does a row flagged `shown` in
  content; the engine says which (`known`). Each open track's label carries its track
  passive's line ("Each upgrade reached: Shipyard output +2% (now ×1.08)", the factor once a
  node is reached; 368).
- **Time-to-go:** a line under each open track's next node ("279 days to go", from the
  track's rate; "not growing now" at a rate of 0). An unpicked branch holds nothing up (293).
- **Hover card** (the Cortex's tooltip; on hover or keyboard focus, one at a time, beside its
  node and inside the window: `NodeCard`): its top line the track, the node's Tech level (431)
  and, for a node still to come, the time to it at the track's rate and the points left
  ("Industry · Tech level 6 · 24.5 years · 750K points to go", Matt, Dec 15; 373: less text,
  no kind or threshold); name (or
  "??"); its own effects as lines; the own card of each building, command, research item or
  project it opens (482, Matt), as that thing's panel draws it, read-only, stacked
  (`HelpCard.tsx` `OpenedCards`; a ship node: its class's Ships-group card). A "Pick one" shows
  the hovered, focused or picked part's; with none, each part's lines under its name, what it
  opens by name only. Then its add-on, if any ("+ add-on", its effects as lines under it, 268); for a reached node the calendar day it was reached; a state line (a
  reached node: on for the rest of the timeline; none for a node still to come, its top line
  says it).
- **By track** (368: the old income breakdown, the rest of it now in the top): collapsible,
  folded at first; each track's rate a day by source (Earth's scientists, Focus, funnel, Proving
  Grounds, a project's daily grant), with each column's sum.
- **Unlock popup:** an upgrade reached while the view is open pops up briefly.
- **Cheats' reveal** (Matt, 2026-12-07; 289): with Cheats on, every "??" node shows its name,
  effect, pick options and card, and a track not open yet shows, all unmarked, as a player
  sees them once unlocked (Matt, Dec 14). Display only, from the view's `name`,
  `description` and `parts`: no action, nothing recorded as seen, not cheated.
- **Act 3's look** (665, Matt: never color alone; `ui/Act3.tsx`): a node the engine marks `act3` has a hexagon for its
  socket, in Act 3's own color (`--act3`) in every state, and the small hexagon mark (`Act3Mark`) before its name in the hover card.
  The mark stands alone too, for what has no socket: Chorus Tech's list of sources has it, and it is there for a second
  thing in an existing node. Before Chorus Tech opens the engine sends no such node, so its slot is drawn empty, cheats' reveal included.
- **Both sides held** (664, the Chorus Tech pick Both Ways): both halves lit, both names under the node, and the card says
  what each side does.
- **Nav dot:** the tile shows the green dot (`dot-ready`) while a branch waits for a pick.

**The Cortex** (268): its Available Axioms add "(N held from Earth Tech)" while Earth Tech's Axiom nodes
give some.

## Branch points

A "Pick one" upgrade (a row with `parts`) is the Cortex's **"Pick one" socket with two
parts**, each shown by its initial letter. Reached, it waits for a pick and gives nothing
until then; its track's later upgrades are reached at their thresholds as usual (293). A
click on a part (or a program's `pick` line) sends
`earth_tech_pick` (one click, no confirm; the hover card says first that it holds). **The
choice holds for the timeline:** the other part dims. Its "Pick one" tag shows only while the
choice waits (reached, not picked): hidden before and gone once picked (Matt, Dec 15; 374). Which rows
are picks: [tables/earth-tech.md](../tables/earth-tech.md).

## Not carried over from the 220 mock

Upgrade kinds and their glyphs (a node shows its track's
emblem); a reached node's link to where it unlocked; the MOCK strip, its states and the
cheats-only tile.
