# 583: Matt's `placeholders_r1` picks, shipped

Picks (Dec 29): `drydock` = `slips`, `institute` = `campus`, `speed_200` = `streak`, `ship_icons` =
`outline`. The candidates and their sources: [579's README](../579_art_placeholder_pictures_and_icons/README.md).
What each looks like and where it shows: `docs/rulings/art.md`.

- `python experiments/results/583_wire_placeholder_art_picks/wire.py`: the two project pictures and
  the glyph, from the shared `art/placeholders_r1/`.
- The ship colors are code: `LOOK` in `web/src/ui/battleData.ts` and each ship's case in `battleDraw.ts`,
  the values of `ship_icons.json`'s `options.outline`. AEGIS shares the Dreadnought's shape and keeps
  its own spine and turret colors.
- `check.mjs`: the browser check (its header says how to run it). It also compares every
  silhouette's drawing calls with the commit before: only the six ships' colors differ.
