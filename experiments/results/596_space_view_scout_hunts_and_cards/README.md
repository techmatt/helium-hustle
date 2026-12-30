# 596: the scout hunt, the Space cards, a turning Earth

Revision 262. Rules: [scouts.md](../../../docs/rules/scouts.md); screen: [space.md](../../../docs/ui/space.md).

## The scouts, before and after

**Before (main, fdc51a3e):** a light ship flew ~26 field units a day, so a trip took about a month of a
~114-day dwell and dart cycle: ~27% of a hunt was travel (the prompt's estimate, 30%, holds).
**After:** one trip of about a week, then fire every day. Two params moved: `travel_per_speed` 0.35 → 1.1
and `fight_seconds_per_day` 0.0045 → 0.0032 (×0.71). `travel_per_speed` is the scouts' speed too: a dart
takes ~3 days (was ~9).

**Scouts alone** (`fleets_read`, hh-core `tests/scouts.rs`): fixed fleets of 1, 2, 3, 4, 6, 8, 12 and 16
light ships, no yards and no Earth Tech, every flight to the arrival; same seeds and fleets on both sides.

| Seeds | Side | Scouts | Median days to destroy | Teleported away |
|---|---|---|---|---|
| 1-40, tuning | main | 3,652 | 430 | 5.3% |
| | 0.0030 | | 452 | 5.6% |
| | **0.0032** | | 424 (-1.4%) | 5.0% (-6%) |
| | 0.0034 | | 400 | 4.3% |
| 7543-7742, fresh | main | 18,010 | 428 | 5.04% |
| | **0.0032** | 18,018 | 424 (-1.0%) | 5.20% (+3%) |

The fresh medians are means of five batches of 40 seeds. The first batch alone (7543-7582) gave 426 → 423
days but 4.6% → 5.4% away, past the 10% bar at about 1.5 standard errors. The number stayed frozen and four more batches
were read on both sides, the verdict set beforehand on all 200 seeds. Batches of 40 span 4.6% to 5.6% on
main alone. By fleet size (first batch): a lone ship's prey escapes 34% → 38%, two ships' 6% → 7%, none from three on.

**Timeline 1 with its own shipyards** (`read`, same file), destroyed of those that came, median years:

| Flight | main 1-40 | here 1-40 | main 7543-7582 | here 7543-7582 |
|---|---|---|---|---|
| 1 | 0/40 | 0/40 | 0/40 | 0/40 |
| 2 | 43/103, 4.8 | 42/107, 4.8 | 41/99, 4.7 | 46/95, 4.8 |
| 3 | 76/85, 4.8 | 84/91, 4.9 | 84/99, 4.9 | 92/108, 5.2 |
| 4 | 95/102, 4.5 | 92/111, 5.0 | 99/118, 5.1 | 86/101, 4.6 |
| 5 | 96/97, 2.9 | 92/92, 3.1 | 100/101, 3.2 | 98/98, 3.4 |

A two-timeline career (`hh-sim timelines --timelines 2 --seed 8`) plays out the same on both sides but for small
differences in the arrival's battles.

## Files

- `check.mjs`: the browser check of the done-when list (`HH_PART=hunt`, `cards` or `earth`); `page.mjs` opens
  the Space screen on a state made by `states.mjs`.
- `earth/`: the turning Earth's map: `make_refs.py` (a layout from Natural Earth's public-domain coastlines),
  `prompts.json` (round `earth_map_r1`, draws `map-1` and `map-2`; `map-2` ships), `build_map.py`, `check.mjs`.
- `undo_turning_earth.patch`: takes the turning Earth back out, code and docs. From the repo root:

      git apply experiments/results/596_space_view_scout_hunts_and_cards/undo_turning_earth.patch
      git rm web/src/assets/globe/earth_map.webp

  Tested here: with both done, `npm test` and the build pass and the still painting is back; `check.mjs`
  skips its Earth part.
