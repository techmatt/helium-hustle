# 175: end of Act 1, faint transits; scene panels round 2

Matt's ruling (2026-11-30) replaces 173's subtle void: the telescope sees a scatter of faint
transits across a handful of stars in one region of the sky, drifting slowly from star to star
when plotted by date; HELIOS-1 notes it and keeps watching, Earth doesn't care. Recorded in
`docs/rulings/story-ui.md` (*Act 1's faint transits*) and `docs/rulings/ui.md` (art direction).

## Text

Matt's final text, imported with `python scripts/prose.py import --unstamped` from a
planner-form file (6 strings: 1.6's payoff, a1_end1-a1_end4, 2.1's story), then
`python scripts/prose.py export`: `content/prose_act1.md` changed only in those six entries.
The four slides lost their `"draft": true`. The content hash moved, the golden fingerprint did
not (`set_golden.py` alone, no `RULES_REVISION` bump, no rules-history row).

## Panels: `scene_panels_r2`

`art/` holds 172's pipeline with round 2's paths: `prompts.json` (077's preamble, `no_text`,
`painterly` and 172's framings word for word, plus a `quiet` line on every draw: an ordinary,
complete star field, no void, dark patch, disc, eclipse or ships; at most a few faint stars
being watched), `gen.mjs`, `process.py`, `picker.py`, `captions.json`, `cut.json` (empty).

1. `nice -n 10 node experiments/results/175_act1_ending_transits_and_panels/art/gen.mjs --pool=4`:
   15 draws (3 per slide: a1_end1-a1_end4 and a2_card, whose r1 panel showed the void) into the
   shared `art/scene_panels_r2/raw/`; all 15 in 150 s, no failure.
2. `python …/art/process.py`: 16:9 webp per candidate, candidate 1 shipped to
   `web/src/assets/scenes/<slide>.webp` (a `picks.json` here, once Matt picks, overrides it).
3. `python …/art/picker.py`: the picker `art/pickers/scene_panels_r2/manifest.json` (mocks
   with the slide's text band or the card title), nothing selected, and
   [overview.png](art/overview.png).

What came back: no candidate shows a void or dark patch. The transit motif shows only where
the prompt asked for it and stays small: `a1_end2-1` (five faint stars ringed by tiny amber
circles), `a1_end2-2` (a thin amber light curve with one dip, reflected on a window),
`a1_end3-1` (a faint dotted amber path linking a few stars). The rest are plain star fields
with the telescope, dishes, the rack or the base. The first candidates (shipped until Matt
picks) are the mirror under galaxies, the ringed stars, the dome with the dotted path, the
base launching a canister toward Earth, and the base and a dish under the Milky Way for the card.

## Check

`check.mjs` (from `web/`, `HH_URL` a `vite preview`): Set current quest to 2.1, 1.6's replay
in Story reaches its completion with the one-paragraph payoff, then the Act 2 band plays
a1_end1-a1_end4 with the new text, each on its own panel, the Act 2 card and 2.1's objective
modal with the new story. Shots in [shots/](shots/).
