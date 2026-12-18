# 392: Science at 0/day with an active Research Lab

Matt's log: `C:\Code\gdrive-sync\helium-hustle\playlogs\2026-12-17_14-58-45_400364_seed-193059.jsonl`.
It starts from checkpoint `act2_timeline4` (rules 147) and ends at tick 58026, run 1, day 260
(the screen's day 261), paused. Replayed exactly: the final fingerprint matched the log's
(`7124c1f6954bf02c`). The replay used [`trace392.rs`](trace392.rs), a throwaway `hh-sim`
example (not kept in the crate), dumping each day's science flows, shortfalls and the view's
rate.

## Before the fix (rules 148; Matt's last days)

```
tick 58026 run 1 day 260 science 20.000000 funnel 100 research {"advanced_blueprints", "basic_blueprints"}
  lab Holding { owned: 1, active: 1, unpaid: 0, ... }
  flow earth_tech_points building:research_lab: +1
  flow earth_tech_points cortex: +2
  view per_day 0  change 0
```

- The Earth Tech funnel sat at **100%**. The log has no `set_earth_tech_funnel` action, so
  the setting came with the Act 2 Timeline 4 checkpoint (the sim player's).
- All of the lab's 1 science a day, and the Cortex talents' 2, went to Earth Tech points
  (`earth_tech::funnel`), and none of it was recorded in Science's flows. So Science's
  breakdown was empty ("Nothing moved it the last day") and its rate was 0.
- The science itself was right; the other candidates in the prompt were ruled out:
  - Both blueprints were already researched, so the `research` lines spent nothing.
  - The `while science < 30` loop's `buy science` didn't run on those days: the program sat
    at a later line.
  - Nothing made science outside the day.

## After (rules 149)

```
  flow science building:research_lab: +1
  flow science cortex: +2
  flow science funnel: -3
  view per_day 0  change 0
  breakdown Cortex talents [cortex]:           day +2
  breakdown Research Lab [building:research_lab]: day +1
  breakdown Sent to Earth Tech [funnel]:        day -3
```

The rows net to the rate (0/day) and to the stock's change (none). The fingerprint now
differs from the log's (`0c1efd1853e60a70`) only because the state holds the new flows.
Play is unchanged: the golden game's fingerprint did not move.
