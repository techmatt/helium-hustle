# 637: the splash screen's picture, and quiet motion over it

Matt's pick, `behind` of `splash_background_r2` (636), is the splash's painting, with lights, a small
excavator and a shuttle moving over it. Since 641 its sky is `faintband` of `splash_sky_r1` (639). The ruling: `docs/rulings/art.md`; as built: `docs/ui/menu.md`.

## The art

- `art/lights.py`: the painting as shipped (`web/src/assets/splash/behind.webp`), and a patch for each
  light, the painting there with its glow turned down. Prints the places `splashScene.ts` holds.
- `art/prompts.json`: the excavator, drawn in round `splash_motion_r1` as a sheet of two pieces on green (two
  draws, `exc-1` used). Its references: the painting, and the Excavator's card art.
- `art/pieces.py`: cuts the sheet into body (with its shadow) and arm, scaled to the distance it stands
  at, and prints where each sits. To move the machine nearer or farther: `SCALE` there, then `w`, `h` and
  `y` in `splashScene.ts`.

## The checks

`check.mjs` (its parts in its header), against a `vite preview` of the release wasm build, headless Chrome or
Edge. Ten minutes of the splash's clock at 1280 x 720 and 2560 x 1330 in both themes: the excavator
was over no title, menu or building, one thing moved at a time, and three shuttles crossed.

## What it costs

The load is the time from opening the page to a splash ready to play, a mid-Act 2 career in slot 1,
medians of 15, the builds turn by turn on a quiet box. `main` is 27cb774f.

| | uncached | cached |
|---|---|---|
| with motion | 176 ms | 152 ms |
| reduced motion (still) | 271 ms | 156 ms |
| main (the stand-in picture, still) | 168 ms | 149 ms |
| with motion, painting blocked | 183 ms | 154 ms |
| main, painting blocked | 172 ms | 151 ms |

Each row is one browser. The 271 ms is that browser's, not the setting's: it does less than the row above
it, and in an earlier round of 10 the row with motion read 254 ms and the still one 255 ms, main 192 ms. So the uncached
column tells differences under about 100 ms poorly; the cached one's rows agree within 7 ms.

Processor time over 20 s of an idle splash, every process of the browser, in percent of one core:

| | 1280 x 720 | 2560 x 1330 | the page's own thread |
|---|---|---|---|
| with motion | 5.0 | 4.9 | 1 |
| reduced motion | 0.8 | 0.6 | 0 |
| main | 0.9 | 0.8 | 0 |
