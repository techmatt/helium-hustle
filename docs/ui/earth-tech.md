# Earth Tech view (candidate spec)

A **candidate spec**, copied from the design doc (Resources tab, *Earth Tech*). The engine
has no Earth Tech system of this kind yet. The older draft Earth techs in
[rules/timeline.md](../rules/timeline.md) are a different system. What exists is the view
itself, built as UI only on placeholder data behind cheats (`web/src/ui/EarthTechView.tsx`,
data interface `earthTechData.ts`; ruling: [rulings/ui-views.md](../rulings/ui-views.md)).
Placeholder categories and numbers are marked as such.

## Earth Tech view (opens in Act 2)

- **Header strip:** total, passive rate, and active rate with its Rationalist multiplier shown
  on its own ("active 4.0/day ×1.3 Rationalist").
- **One row per category** (placeholders: Materials, Energy, Computing, Spaceflight), read
  left to right:
  - At the left: a checkbox (active output goes evenly to the checked categories), the name
    and the rate.
  - The row is a points bar with each unlock as a node at its threshold.
  - Reached nodes show name and kind icon (blueprint, research, building, project, passive)
    and link to where they opened.
  - The next node is the most prominent: kind, threshold, points to go, ETA.
  - A node not seen in any timeline shows "??" with its kind icon and threshold. One seen in
    an earlier timeline shows its name, muted, with "seen in timeline N".
- **Hover a node:** what it unlocks (or its kind only for ??), its threshold, its ETA. An
  unlock arriving: a feed line, plus a short popup for a blueprint or project (placeholder:
  fire one from a debug button).
- **States:** first timeline (all ??), later timelines (names known), nothing checked (spread
  across all, with a hint), hidden in Act 1.
