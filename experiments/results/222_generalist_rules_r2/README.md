# 222: the generalist's rules from the expert, round 2

The generalist (221) gets rules copied from the expert's traces, as frozen rows in
`crates/hh-sim/src/agents/generalist/cases.rs` (each with a one-line reason) and the few code
paths that read them. Matt's model for the pair (MESSAGE #6988, docs/rulings/sim-players.md):
the expert finds the clever techniques by search; the generalist copies them as heuristics.

## Fresh read (seeds 3679-3710, release, 10 runs, 60,000 ticks)

[fresh_read_3679-3710.txt](fresh_read_3679-3710.txt); tallies by [dist.py](dist.py).

| Tier | Telescope by run 5 | Telescope run | Rank 5 (A Voice) run | Full Load | Trade |
|---|---|---|---|---|---|
| skilled | **27/32** | r5 27, r6 4, r7 1 (32/32) | r3 27, r4 4, r5 1 | r1 32 | r1 31, r3 1 |
| medium | 0/32 | never | never (best rank 4) | r1 32 | r1 32 |
| casual | 0/32 | never | never | r3 5, r4 27 | never |

221 on its fresh seeds 3663-3678 (experiments/results/221_generalist_player): skilled 0/16 by
run 5, the Telescope on 12/16 at run 8-9, rank 5 in run 4-5 on 12/16; medium the same as
now; casual Full Load in run 2 (now run 3-4: a regression, below).

The five skilled misses all lose a run before rank 5: four reach rank 5 in run 4, one in run
5. All 27 hits end run 2 at best rank 4; the misses end it at 0 (three), 1 or 3 (not traced;
on the dev seeds a miss was an Archive unfinished in run 1, or rank 5 in run 4).

## What was copied (kept)

| Rule | Where | Dev read (seeds 1-8: Telescope by run 5, median run) |
|---|---|---|
| Make, don't buy, only for a resource made net (supply above use), not merely owned | `net_made` in `resolve` | 0/8, 8 to 0/8, 6: run 1 stops buying regolith that its excavator's output is all eaten for |
| Fund the Blueprint Archive first: no credit or science hold, Fund waits | `Case::Project`, `fund_project`, `programs` | part of a5 to c0 (rank 5 in run 3) |
| No export line, outlet pad or pad growth under a rank or project objective | `Case::Rule(NoExportForRankOrProject)`, `shipping` | part of a5 to c0 |
| Two processors for a project, the project's processors | `pick`, `Aim::Project` | part of a5 to c0 |
| Run Simulations as the project earner when its inputs are owned | `Case::Earner`, `earner`, `flows` | no move on dev seeds (rarely open: Propellant Synthesis is rarely researched in run 1); kept as the expert's earner, frozen |
| No domes and no growth under a project objective | `pick` (dome cap rule, bit of everything) | **c0 0/8, 6 to d2 6/8, 5**: domes and growth held the Telescope's circuits and credits |

Dev seeds 9-24: 221 0/16 by run 5, median run 8; now 13/16, median run 5.

## Tried and reverted (no move, or worse)

Fund seated by credits; labs before the second processor (twice); a science hold for the next
research (the Telescope never finished); the table's research in table order with an
Electrolysis skip; Fund paused on structural, starved or stuck targets (three variants); two
processors for a rank; Fund paused only for the second processor; processor energy in
`resolve`; two makers per project cost; making the Archive's costs; a 300-credit Archive
reserve; a focus change while the Archive is open.

## Findings

- **The rank run is knife-edge.** Run 2 ends near 681 of rank 5's 730 on the dev seeds; every
  lever aimed at rank 5 in run 2 made it worse. The arc today is the Archive in run 1, rank 5
  in run 3, the Telescope in run 5.
- **Research rows are taken in content order**, not table order: table order changed rank
  runs badly, so it was left.
- **Casual's Full Load slipped to run 3-4.** The make-don't-buy change (`net_made`) makes a
  sparse looker wait for its own maker where it used to buy. Casual is a readout; not chased.
- **The live test** `the_live_players_play_past_act_1` lost its Earth Tech clause: from the
  new run-3 checkpoint the expert does 2.1 but builds no Experiment Lab, the only Earth Tech
  source, even in 6,000 days. The acts-versus-control comparison stands.
