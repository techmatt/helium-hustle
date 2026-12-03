# Earth Tech view (candidate spec)

A **candidate spec**: the design doc's (Resources tab, *Earth Tech*), reworked to Matt's
rulings of 2026-12-03 (220). The engine has no Earth Tech system of this kind yet. The older
draft Earth techs in [rules/timeline.md](../rules/timeline.md) are a different system. What
exists is the view itself, built as UI only on placeholder data behind cheats
(`web/src/ui/EarthTechView.tsx`, data and income rule `earthTechData.ts`; ruling:
[rulings/ui-views.md](../rulings/ui-views.md)). It is drawn in the Cortex mock's visual
language (`CortexMock.tsx`) so the two read as one family; the look is copied, not imported.

## Categories

The design's four: **Industry, Space, Society, Fringe**. Fringe is locked in Act 2: it shows
its nodes dim, gets no points and can't be checked (what opens it: not decided). Each takes a
Cortex sector's color (Industry Logistics' amber, Space Serenity's blue, Society Logic's
green, Fringe Vigilance's violet), `--et-<id>` in `style.css`.

## Income: three sources

- **Passive** spreads evenly across the open categories (default, 220: locked Fringe gets
  none).
- **Focus** is a share of passive the player redirects to the checked categories, evenly:
  1% of passive per positive ideology rank, summed over the axes; a negative rank gives
  nothing (rank 20 in all three = 60%). The rest of passive stays even.
- **Active** is what the player produces, spread evenly across the checked categories, times
  the Rationalist multiplier (Active only).
- **Nothing checked (default, 220):** Focus redirects nothing, so passive stays even, and
  Active spreads across all open categories, with a hint.

## The view

- **Header:** three tiles, Passive, Focus (its % and points a day) and Active (with the
  Rationalist multiplier on its own, "×1.3 Rationalist").
- **One row per category:** at the left its emblem, name, rate and points; then its nodes in
  a chain, evenly spaced (thresholds under them), joined by a line lit in the category's
  color up to the last reached node and on toward the next by the points' share of the way.
- **Checkboxes stay as the mechanic,** one per category, directing both Focus and Active,
  drawn as the category's emblem in a Cortex socket: lit (filled and glowing) when checked,
  dim when not. Fringe's shows a lock.
- **Nodes are Cortex nodes,** a round socket with the unlock's kind glyph. States: reached
  (filled, glowing; a click opens where it unlocked), next and waiting on a pick (dashed
  rim), seen in an earlier timeline (name muted, "seen in timeline N"), unseen ("??" with its
  kind and threshold), locked.
- **Time-to-go:** a small line under each open category's next node ("41 days to go"), or
  "waits for your pick" when a branch holds it.
- **Hover card** (the Cortex's tooltip): category, kind and threshold; name (or "??" and its
  kind); what it unlocks; for a reached node what it gave and when ("Gave Blueprint: Prefab
  Habitat · year 2126, day 65"); a state line; "Placeholder: names and numbers".
- **Income breakdown:** a collapsible section, folded at first, like Stats': Passive (in all,
  less Focus, each open category), Focus (each axis's rank and its %, the share, the points),
  Active (by source, produced, the Rationalist multiplier, Active, each checked), then each
  category's passive, focus, active and total.
- **Unlock popup:** an unlocked blueprint or project pops up briefly (placeholder: the MOCK
  strip's Fire an unlock).
- **Removed (220):** the Unlocks log and the "NEXT · …" callouts.
- **States:** first timeline (all ??), later timeline (names known), nothing checked, hidden
  in Act 1. The MOCK strip also has "Ideology 20/20/20" (Focus at 60%).

## Branch points

An either/or node is the Cortex's **"Pick one" socket with two parts**. When the category's
points reach it, it waits: until the player picks, the category keeps banking points and its
next node waits (even past its threshold), and Earth Tech's nav button shows the green dot
(`dot-ready`). A click on a part picks it (default, 220: one click, no confirm; the hover card
says first that it holds). **The choice holds for the timeline:** the other part dims and
can't be taken. Placeholder examples:

- Industry at 1,300: Lunar Concrete (cheaper buildings) or Regolith Glass (more storage).
- Industry at 1,600: Fusion Ignition (more energy) or Grid Batteries (energy cap).
- Space at 1,200: Heavy Lift (bigger launches) or Rapid Cycling (faster pad turnaround).

The first timeline's state has Industry's 1,300 waiting; the later timeline's arrives with it
picked and Space's 1,200 waiting. Picks are kept per placeholder timeline; mid-retirement
still shows the timeline it ends, picks included, and Continue starts afresh.

## Placeholders

Every placeholder name, number and node stays labeled: in `earthTechData.ts` names carry
"(placeholder)" (stripped for display) and the numbers sit under its *placeholder* heading
(points, passive, ranks, active sources, the Rationalist multiplier's formula, 1 + 2.5% per
positive Rationalist rank, and the years nodes gave); in the view, hover cards and the
breakdown say so.
