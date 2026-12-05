# 242: the Ideologies panel and panel text

Rules revision 79: only Fund moves ideology (Matt, 2026-12-04). Using a boredom tool (a
Recreation Dome purchase, a Dream or Theorize run) no longer nudges its axis; the content
`nudge` field is gone.

- `axes_before_after.md`: each axis before (main 8b094d3, rev 78) and after, seeds
  3939-3950, from `summarize.py` over the four raw outputs here (`axes_*.txt`,
  `follow_*.txt`).
- `panel_text.md`: every panel intro and help line (`content/panels.json`), where it shows
  and its current text, with the intro style rule's flags, from `inventory.py`.
- `check.mjs`: the browser check (a `vite preview` build): the Ideologies intro and cards at
  a positive, a negative and a zero rank (set in the autosave), no doubled faction name,
  Details off by default and listing each effect with a formula, the Projects intro.
  Shots: `242_ideologies_cards.png`, `242_ideologies_details.png`.

The reads:

```
python scripts/baseline.py 8b094d3d09
cd out/baseline/8b094d3 && ./hh-sim.exe axes --seeds 12 --first-seed 3939 --threads 3
./target/release/hh-sim.exe axes --seeds 12 --first-seed 3939 --threads 3
# and each with --skills skilled --window 100000 --follow --last-run 3
python experiments/results/242_ideology_panel_and_ui_text/summarize.py
```
