# 160: ship the Speculators' portrait and the adversary palette

- **Portrait:** Matt's pick 4 (`huddle`) from `adversary_art_r2`, center-cropped square and
  resized to 384 px (3x the 128 px slot), webp q86, 35 KB:
  `web/src/assets/adversaries/speculators.webp`. The card and the tracker find it by name
  (155's glob); no code change was needed for it to show.
- **Palette (159's proposal, as proposed):** chips in `ADVERSARY_COLORS` (`icons.tsx`, also in
  `Chip`'s lookup), text tokens `--adv-speculators|rivals|swarm` in both theme blocks, and an
  `adv-tone-<id>` class on each card and tracker row setting `--tone`. The card's name, Active
  status and pressure fill, and the tracker's count, now take `--tone` instead of `--neg`.
  The fill is `--tone` mixed 50% into `--track`, to sit under the bar's label the way the
  theme's own fills do. The new tokens are in `web/scripts/contrast.mjs` (panel, card, hover),
  all passing.
- **Exact matches:** none of the nine new hexes appears anywhere else in the repo
  (`git grep`, outside `experiments/` and `reference/`), so nothing needed nudging.

`check.mjs` (against `vite preview`): with one fund patched into the save, the card and the
tracker show the portrait, and the name, status and count read the gold token in both themes.
Shots: [card dark](160_card_dark.png), [card light](160_card_light.png),
[tracker dark](160_tracker_dark.png), [tracker light](160_tracker_light.png).
