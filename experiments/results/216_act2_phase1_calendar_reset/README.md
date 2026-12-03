# 216: Act 2 phase 1 (calendar, falls, timeline records)

Rules revision 65. What was built: [docs/rulings/act2.md](../../../docs/rulings/act2.md) and
[docs/rules/timeline.md](../../../docs/rules/timeline.md).

## hh-sim: three timelines

`cargo run --release -p hh-sim -- timelines --seed 11` (8.5 s): [timelines_seed11.txt](timelines_seed11.txt).

| Timeline | Years | Runs | Ticks | Credits earned | Invested | Battle | Records after |
|---|---|---|---|---|---|---|---|
| 1 | 2120-2200 | 9 | 14,599 | 214,287 | nationalist 805 | lost, wave 3, 0 of 10 ships | credits ×1.18, nationalist rank 5 |
| 2 | 2100-2200 | 12 | 16,425 | 19,321 | none | lost, wave 3 | same |
| 3 | 2100-2200 | 12 | 16,425 | 19,321 | none | lost, wave 3 | same |

The calendar reached 2140 at tick 7,102, in timeline 1.

**The skilled player plays later timelines badly.** Its goal there is 2.4 Silenced
(`battle_won`), which the planner has no plan for, so it sits idle: `hh-sim trace --at 21000`
on seed 11 shows run 4 at day 948 with 1 Solar Panel, 1 Data Center and an idle program. That
is a sim-player gap, not a rule. Timelines 2 and 3 come out identical because nothing in them
differs.

## Browser: the lower-right autoplayer

`browser_falls.mjs` runs against `vite preview` at 200x. It loads 1.6's checkpoint, turns
Autoplay on, and clicks only what a player clicks: the battle's Continue, story pages, scenes
and summaries. Its record is [falls.json](falls.json). Three falls in 5.7 minutes of wall
time, with no page errors:

- The scenes came in this order: act2 at 2120, quinn_forum at **2143** (the scene fires on the
  first day at or after 2140; most likely a retirement's 5-year gap carried the calendar past
  2140, though the script didn't log the year before),
  quinn_first_fall at the first fall, quinn_forum_again at 2140 in timeline 2, and
  quinn_forum_short at 2140 in timeline 3.
- At each fall the battle took over ([216_battle_1.png](216_battle_1.png)). It was lost
  ([216_battle_1_lost.png](216_battle_1_lost.png)), and then the timeline summary showed
  ([216_timeline_summary_1.png](216_timeline_summary_1.png), `_2`, `_3`).
- The Timeline view after the first fall is [216_timeline_view.png](216_timeline_view.png),
  with the records strip.

Rerun:

```
cd web && npm run build && npx vite preview --port 57374 --strictPort
HH_URL=http://localhost:57374/ node experiments/results/216_act2_phase1_calendar_reset/browser_falls.mjs
```
