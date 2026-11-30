# 176: Act 2 card round; Story bands show act cards; r2 picks shipped

## scene_panels_r2 picks

Matt picked `1` on every row (a1_end1-a1_end4, a2_card): the first candidates, which 175 had
already shipped. Each `web/src/assets/scenes/<slide>.webp` is byte-identical to
`art/scene_panels_r2/web/<slide>-1.webp`, so no panel file changed. The picks are recorded in
`../175_act1_ending_transits_and_panels/art/picks.json`, so rerunning 175's `process.py` ships
the same files.

## Story bands use each act's card image

`web/src/ui/art.tsx` `actBand(act, card)`: the band's painting is the act scene's card slide
image (`src/assets/scenes/<image>.webp`, the file the card slide shows), else the act's old
side band (`src/assets/story/act<N>.webp`), else the plain band. `Story.tsx` `ActBand` takes the
card from `sceneForAct(act)`. Today Act 1's band shows `a1_card`, Act 2's `a2_card`; Acts 3-5
have no scene, so they keep their side bands (Act 3 none: the plain band). The old `act1.webp`
and `act2.webp` stay as the fallback but no longer show. Ruling updated in
`docs/rulings/story-ui.md` (*Story art and title*).

`check.mjs` (from `web/`, `HH_URL` a `vite preview`): with Cheats on, the Act 1 band's
background is `a1_card`, the Act 2 band's `a2_card`, and the Act 2 scene's card slide shows the
same built file as its band. Shots in [shots/](shots/).

## Picker `act2_card_r1`

`art/` holds 175's pipeline with this round's paths: `prompts.json` (two kinds of draw: `room`,
the briefing room on Earth, with a people-allowed preamble, an indoor painterly line and an
indoor quiet line; `scope`, the far-side Deep Space Telescope, with 175's preamble, painterly and
quiet lines; 175's `card` framing for both), `gen.mjs` (draws via Codex CLI, `--pool=4`; 10 draws
in two batches, about 80 s a draw, none failed), `process.py` (16:9 webp into `art/act2_card_r1/web/`; the
shipped card changes only once a `picks.json` names a candidate), `picker.py` and
`captions.json`.

1. `nice -n 10 node experiments/results/176_act2_card_round_and_story_bands/art/gen.mjs --pool=4`
2. `python experiments/results/176_act2_card_round_and_story_bands/art/process.py`
3. `python experiments/results/176_act2_card_round_and_story_bands/art/picker.py`

The picker (`art/pickers/act2_card_r1/manifest.json`) has one row, `a2_card`: `current` (the
shipped r2 pick) first, then candidates 1-4 (briefing room) and 5-10 (the telescope). 175's
`process.py` now skips `a2_card` (`OWNED_LATER`), so a rerun of it never undoes this round's
pick. Each
option shows the card slide with its title and, under it, the Story band crop (3:1, centered)
of the same painting. [overview.png](art/overview.png) is a contact sheet.

What came back: no Swarm, ships, void or alarm in any. The briefing rooms are warm,
lamplit and calm; light curves show small dips. 1 has a painting of Earth on the back wall; 3 has a Capitol-like dome in the window (a
real-world landmark) and a uniformed officer; 4 has two officers. The telescope draws show one
segmented mirror each (5 a flat bowl in the crater floor, 6 and 8 a steerable dish-like mount,
7 tiny and far off with the faint measurement grid in one patch of sky). The diff review noted
6 and 8 read as radio dishes (8 echoes the dish in the current card), so two more were drawn
with "set into the crater, not a dish on a mount": 9 (the crater floor as one flat mirror
reflecting the Milky Way) and 10 (a mirror flush in its crater with a cable-hung receiver
tower and the faint grid). None of the telescope draws shows Earth.
