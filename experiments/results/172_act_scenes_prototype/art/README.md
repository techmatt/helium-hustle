# 172: act scene panels, round 1

Full-screen panels for the two act scenes (Act 1's opening: `a1_card`, `a1_1` to `a1_3`; the
end of Act 1: `a1_end1` to `a1_end4`, `a2_card`), three candidates per slide, for Matt to pick
in the picker `scene_panels_r1` (`art/pickers/scene_panels_r1/manifest.json`, in the shared,
uncommitted `art/` folder). The game ships Matt's pick for each slide (`picks.json`, 173) as
`web/src/assets/scenes/<slide>.webp`. [overview.png](overview.png) shows every candidate.

## Recipe

From the repo root (Node 24, Python with Pillow, Codex CLI on Matt's ChatGPT login), 159's
pipeline with this folder's prompts and paths:

1. `nice -n 10 node experiments/results/172_act_scenes_prototype/art/gen.mjs [<id> …] [--pool=4]`:
   3:2 originals (1536x1024) into `art/scene_panels_r1/raw/<slide>-<n>.png`, one line each in
   `log.jsonl`, an earlier draw of the same id kept as `<id>.try<n>.png`. Codex's scratch
   workdir is `out/172_act_scenes_prototype/art/codex`.
2. `python …/process.py`: each kept candidate center-cropped to 16:9 at 1920 px into
   `art/scene_panels_r1/web/<slide>-<n>.webp` (quality 82), and the lowest-numbered kept
   candidate copied to `web/src/assets/scenes/<slide>.webp`. Candidates in `cut.json` are skipped.
3. `python …/picker.py`: per candidate a 1280x720 JPEG mock (the 16:9 panel, a dark fade band at
   its foot with the slide's text in Segoe UI Light, or for a card the act title across the
   center), the manifest (labels from `captions.json`, nothing selected, no default) and
   `overview.png`. Slide text is read from `content/scenes.json` and the quest story it points
   into, so rerunning picks up text edits.

`prompts.json` reuses 077's `preamble`, `no_text` and `painterly` lines word for word. Its
`framing` has two kinds, `slide` (keep the top and bottom twelfth free for the 16:9 crop, the
bottom fifth calm and dark for the text band) and `card` (a calm darker band across the middle
and lower third for the title). Subjects that show the darkness also get the `darkness` line:
a starless, clean-edged region of sky, never machines or any visible object (077's preamble
still names the swarm as machines; the darkness line overrides that for these panels).

## Draws

28 draws, 4 at once, 31 to 52 seconds each (mean 38), the whole round in about 5 minutes; no
failure, no usage limit.

- Near-duplicate cut: the first `a1_end3-3` (Earth's lit night side over the Moon's limb) was
  the same picture as `a1_end3-1`; it is kept as `a1_end3-3.try1.png` and redrawn as a lit
  coastal city with rooftop telescopes all aimed at the dark patch.
- Every draw obeyed the dark bottom fifth; most cards left the middle calm enough for the title.
- The darkness reads best where it is large and straight-edged (`a1_end1-1`, `a1_end4-1`,
  `a2_card-1`, `a2_card-2`). The round black discs (`a1_end1-3`, `a1_end4-2`, `a2_card-3`) can
  read as a planet or an eclipse rather than missing stars.
- `a1_card-1`'s Earth sits near the top edge; the 16:9 crop trims its top slightly.
- `a1_2-3` (spacecraft converging) is the busiest and least painterly of the set.

## Existing paintings

None is offered. The only candidates were 077's `act1-tall.png` and `act2-tall.png` (1024x1536
portrait). A 16:9 crop of either is a 1024x576 strip upscaled to full screen: soft, and
`act1-tall`'s strip is the grown base with its left fifth painted dark for a text column, not
the lone rack. `act2-tall` shows the swarm as machines, which these scenes never do.
