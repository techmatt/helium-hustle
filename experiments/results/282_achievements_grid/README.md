# 282: the achievements grid, calibrated

Matt's Dec 7 grid: five rows of six entries, a row paying its reward with at most one
missing (rules: [docs/rules/achievements.md](../../../docs/rules/achievements.md)). The
entries' numbers were tuned on seeds 11-14 (rounds a-e), then frozen and read once on fresh
seeds 4119-4124.

## The read

`hh-sim timelines --timelines 3` (Act 1 then three timelines), the skilled generalist, and the
same with `--spec handsoff`: a player that sets its programs and never touches them, the sim's
stand-in for the fixed program challenge. The `timelines` command prints each career's
`achievements:` line (entry, timeline, run, year) and each entry's best per timeline (t0 = Act 1),
a fixed entry's also in a fixed run.

    python out/282_achievements_grid/read.py f 3 4119 4120 4121 4122 4123 4124
    python out/282_achievements_grid/read.py fh 3 4119 4120 4121 4122 4123 4124 -- --spec handsoff
    python experiments/results/282_achievements_grid/summarize.py f > table.md

(`read.py` runs one `target/release/hh-sim.exe timelines` per seed in parallel, output to
`out/282_achievements_grid/reads/<tag>_<seed>.txt`. Content is embedded in the binary: rebuild
after a content edit.) The table, every entry: [table.md](table.md).

## Findings

- **Row 1 pays on 6 of 6 careers**, its fifth entry in timeline 1 (median run 11, 2175). First
  Profit and Powerhouse come in Act 1's first run on 6 of 6, Top of the Market on 2; Strip
  Mining, Boomtown and the rest of Top of the Market wait for Act 2's economy (Act 1's median
  bests: 10 regolith a day, demand 0.55, 5 buildings by day 100). The hands-off player earns Set
  in Stone (a 365-day fixed run) in timeline 2 on 6 of 6, and its First Profit, Strip Mining and
  Boomtown in Act 1 (Powerhouse on 5, Top of the Market on 3): row 1 pays for it too.
- **Row 3 pays on 4 of 6**, in timeline 2 (median run 8, 2199): every entry but its fixed one
  lands on 6 of 6 except Deep Thought (7,500 Insight in a run, 4 of 6; bests 6,400-7,900).
- **Rows 2 and 4 stop at 4 of 6 on every career**: each holds a fixed challenge and an ideology
  rank entry the sim never earns. The generalist commits to one axis and reaches rank 5 on
  what a run gains, never 8 (True Believer) and never two axes (Two Minds). Their other four
  entries land on 6 of 6, by timeline 2 (row 2) and timeline 3's wave 3 (row 4: Battle Hardened, met at the arrival).
- **Row 5 reaches 1-3 of 6**: Twin Capstones 6 of 6; Timeline Tycoon (1.25M credits in a
  timeline) 2 of 6 in timeline 3 (bests 1.0M in t2, 1.23M in t3); Stockpiler 1 of 6 (most
  careers stop at 100 of a resource: caps); Lean Fleet and Endless Run 0 (no wave 3 won; runs
  last 3,600-4,500 days, Endless Run needs 4,745).
- **The fixed challenges r2-r5 are estimates, unverified.** The hands-off player is a weak
  stand-in (its program is the sim's, not a human's day-0 plan): in a fixed run it makes 2,047
  credits in a run (r2 asks 10,000), 442 credits by day 365 (r4 asks 1,500), and no Earth Tech
  points or science (r3 5,000 and r5 2,000). Their numbers are set by what a fixed run of a
  good program should reach, not by a sim player.

## Out of reach for the sim

True Believer, Two Minds (an ideology-focused player), Lean Fleet (wave 3 won), Endless Run (13
years), and the fixed challenges of rows 2-5. A human's reach is unmeasured.
