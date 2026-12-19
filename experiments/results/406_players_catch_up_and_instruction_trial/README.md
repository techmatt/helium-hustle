# 406: the sim players caught up with 401-405, and the newer instructions tried on them

Rules revision unchanged (156): only players changed. Dec 19. Reads farmed through `farm-seeds`
(a browser worker took most shards); paired seeds 5711-5758 unless named.

## Catch-up, per player

A 4-agent review (each finding adversarially checked) read every player against 401
(Propellant Synthesis known once a career; Foundation Grant's free 3 panels and pad), 403 (pads
return 25 days) and 405 (a launch draws 50 energy; `fund` done on completion, `max`).

| Player | Weak play found | Fix | Read |
|---|---|---|---|
| Author (expert) | Act 1 soft-lock: on seed 1 energy sat at 0 for 57,000 days with the He-3 pad full, fueled and back (filler, Promote, Fund ate every unit; nothing held for the launch's 50) | `launch_energy_short` hold, any act: energy eaters pause, energy-cost lines drop, a look the next day | seed 1 ends Act 1 ~day 3008 (was never); seeds 2-3 within a sample. Golden start, 12 seeds, 5 retirements: credits a run from run 2 7,859 -> 8,403, ships a run 10.0 -> 11.5 (the same after the diff review latched the hold until the launch) |
| Generalist (tiers) | a launch line after up to 40 loads (2 energy each) under a 50-energy draw; an outlet pad bought for a full pad held only by energy or fuel; makers idled for a whole look gap while their good's pad returned | three knobs, see *Generalist knobs* | see below |
| Golden script | load/launch read pad 1 alone (a second pad idled while pad 1 returned); kept spending energy while a full pad waited on the draw; second pad's guard on `idle pads`, true only between a return and the next load | every pad; `idle` while a fueled pad waits on energy; guard `returning pads > 0 and credits > 225` | its own game: same milestones and days, end credits 267 -> 426 |
| Hands-off loadout | propellant bought from the first pass once Foundation Grant's free pad stands, before any He-3 | the buy waits for a Refinery | 12 seeds: 9,119 -> 9,175 credits a run (tie; kept as the right gate). Not kept: see *Hands-off arms* |
| Hands-free set | Excavators (no build energy) went up while the Smelter (25 energy to build) failed; their upkeep and the earner's steps kept energy at 0: one panel, no titanium, no pad, no launch in all of timeline 1 | `if smelter owned > 0` over the Excavators | score 7.50 -> 6.90 (-0.60, SE 0.39), waves won 7.8 -> 11.1 (+3.3, SE 0.5), wave-1 ratio x1.32 -> x1.66, credits a run 28.1k -> 32.0k. Fresh seeds 6549-6596 (main's set against the shipped one, one commit): score 8.04 -> 6.79 (-1.25, SE 0.39), waves won 7.4 -> 10.6 (+3.3, SE 0.65), wave-1 x1.26 -> x1.62 |
| Achievement sets | the same Excavator order in 13 sets | the same guard; `fund ... max` text | 12 seeds, 3 timelines: Helium Flood earned in t1 r7 (was t2 r2); `fixed` unchanged; Iron Wall 1 of 12 either way (its side entries Long Haul 12 -> 0, Quick Study 3 -> 12) |

Checked and fine: Propellant Synthesis (every player buys it when shown; nothing hard-codes
its timing); the free Foundation Grant buildings (no player buys a second pad or panels for
them: every line is `up to N` or a need test); no player writes a project `fund` line but the
program sets, whose lines read the same under 405. Foundation Grant is funded by no player;
the programs reviewer's read of `fund foundation_grant max` in the hands-free economy was worse
(score 7.00 vs 5.67, seeds 1-6) and its slow form no better; the generalist's is unread.

### Generalist knobs

All three on (`launch_first`, `outlet_hold`, `return_room`, docs/rulings/sim-knobs.md) against
main, strong Nationalist, 6 timelines: first fall +0.15 timelines (SE 0.24), falls 45 -> 42 of 48.
Each one off, against all on: `launch_first=0` +0.17 (SE 0.25), `outlet_hold=0` +0.08 (SE 0.19),
`return_room=0` +0.15 (SE 0.28); all three off plays main's careers (45 of 48, the same falls).
Every difference is under one SE: the three fix mechanisms the review traced in code, but the
strong player's falls don't show them. Kept on (not worse within noise); the hands-free set,
whose timeline-1 opening the generalist plays, read better with them (score 8.12 -> 7.50, -0.62,
SE 0.32). Fresh seeds 6597-6644, main against HEAD: first fall +0.04 (SE 0.33), falls 39 -> 40.

### Hands-off arms

Golden start, 12 seeds, 5 retirements, credits a finished run from run 2 (the author's 8,403):
h0 shipped 9,119; h6 propellant gated on a Refinery 9,175 (kept); h3 `if returning pads < 1`
over the loads 8,626; h4 a second Storage Depot 7,795; h5 propellant before the launch line
7,743; h1 (h4 + h5 + h6) 6,734. One processor makes every line a day: the guard's `if` costs
a day each pass and the ten wasted loads it saves come rarely.

## Instruction trial

Instructions added or changed since `until done:` (374; docs/rules/programs*.md, rules-history
142-156): `until done:` (374); `buy land up to N` (388); `load` placeholders with an empty
library (391); `load pads [good]` / `launch pads [good]` one form each, done for a step with no
pad (393); `load ... into` leaving a tab with unsaved edits alone (395, 398); `returning pads`
(403); `fund <project>` done on completion, `max` for `all` (405).

The program-based players: the hands-free set (the strongest, 52 lines with the catch-up; its
readout below, 48 paired seeds, 8 timelines; score = first fall's timeline, 9 if none, lower is
better), the hands-off loadout (credits a run), the golden script's guard program and the
achievement sets. The author's condition templates (`ship`, `build order`) are not played: the
shipped expert runs `cond=0`.

| Instruction | Where | Readout delta | Lines | Parseable | Adopted |
|---|---|---|---|---|---|
| `fund ... max` (405) | hands-free earner, achievement sets: `all` -> `max` | identical careers (48 of 48) | 52 -> 52 | yes: the form the editor writes | yes |
| `fund` done on completion + `until done:` | hands-free earner, timeline 1: `until done:` around `fund artificial_cognition max` and `sell cloud compute` (fund to completion before Introspect) | score +0.13 (SE 0.46), waves won -3.6 (SE 0.6), wave-1 -0.33 | 52 -> 54 | no: hides that Introspect stops for the whole climb | no |
| `until done:` (374) | hands-free economy: the opening (blueprints, a panel while energy is short, the Smelter) held until the Smelter stands, in place of the guard | score +2.1 (SE 0.32), waves won -10.9: deadlock | 52 -> 54 | no | no |
| `returning pads` (403) | golden guard (second pad while the first returns) | its game: same milestones, end credits 267 -> 426 | 4 -> 4 | yes: the moment a second pad is needed | yes |
| `returning pads` | hands-off: loads only while no pad returns | 9,119 -> 8,626 (-5%) | 24 -> 25 | yes | no |
| `returning pads` | hands-free economy: a second pad while one returns and He-3 is past 90% (`set pads he3 up to 2`) | score +0.85 (SE 0.35), waves won +0.9 (SE 0.5), wave-1 0; 48 more seeds (5759-5806): score +0.31 (SE 0.43), waves won +0.06 | 52 -> 54 | yes | no |
| `buy land up to N` (388) | hands-free economy: `buy land up to 60` for `if free land < 3` / `buy land` | score +2.1 (SE 0.32), waves won -7.5, wave-1 -0.72 | 52 -> 51 | no: land owned in all, not a margin | no |
| `load pads` / `launch pads` forms (393) | already the sets' form; the hands-off loadout's command-id lines (`load_pads`) read the same | - | - | - | already in use |
| `load` placeholder (391), `load ... into` over unsaved edits (395, 398) | no player: sim programs are never edited in a tab, so the guard never acts | - | - | - | n/a |

Why the losers lost: the `until done:` opening holds its block open while any line in it fails,
and the panel line inside fails for titanium only the Smelter (also inside) makes once energy
allows: the economy tab never left the block (traced, seed 5711). `buy land up to 60` buys every
acre up front at rising prices before the buildings that need them. The earner's `until done:`
climb gives up Introspect, the Cortex points, for the whole of Artificial Cognition's funding.

## Files

`hf_pair.py` (the paired hands-free readout), `ach_read.py` (an achievement set's entries
before and after), `handsoff_arms.json` (the hands-off arms' spec); `farm/` the arms' program
sets and loadouts.
