# 394: an A/B question, profiled and made cheaper (Dec 17, 2026)

The trial question: **should the Fusion Plant make 60 energy (shipped) or 40?**
(`content/buildings.json`, `fusion_plant.produces.energy`), on the strongest sim player
(`--player strong --ideology nationalist`), rules revision 150. Every time below was read
with other work on the box (no quiet lock): an upper bound, compared within one session.

## Today's method, profiled (part 1)

Two commits (main, and a commit with the number changed), each farmed whole:
`farm-seeds --at <sha> 6015 48 out.jsonl timelines --timelines 8 --json --player strong
--ideology nationalist`, read with [noise.py](noise.py).

| Where the 41.8 minutes went | min | share |
|---|---|---|
| Before each commit's job started: the native build of that commit in the farm tree, and the 90 s wait for its wasm bundle (2 commits) | 16.6 | 40% |
| The two farm jobs (48 careers × 8 timelines each; 15.5 and 9.7 min) | 25.2 | 60% |
| Fork-state (checkpoint) load and save | 0 | none used; a state is 44-86 KB of JSON |

Inside a career (305's sampler on a 3-timeline career, the unmodified build): real days 35%,
the player's views 39% (the first view of a look 14%, `Generalist::programs`' rebuilds 22%,
the day played on a copy for rates 11.5% of the whole), `timelines`' own per-day reads 19%
(ship funding 11%, achievements 3%), the player's decisions 6%.

**One pass costs** 2 arms × 48 seeds × 8 timelines = 13.4 M simulated days (a career
averages 139,274 days, Act 1 about 3,504 of them), ~83 CPU-minutes at the 2,690 days a
second a career ran at alone.

**Seeds spent on noise.** All 48 seeds' play differs between the arms from timeline 2 on
(the first one where the plant can be bought), and from there the two arms are unrelated
careers: the paired difference in wins has a spread of 0.77 wins a career, against 0.86 for
unpaired careers. Pairing buys almost nothing on `won`; only seeds do. The strong player's
57 wins in 384 timelines fall in timelines 2-6 (0, 4, 21, 20, 11, 1, 0, 0): timelines 1-2 and
6-8 are days that carry almost no wins. A 5% relative change in won share would need
thousands of seeds; 48 seeds resolve about ±0.11 wins a career (1 SE), whichever way they
are played.

## The answer, both ways

| Read | Seeds | Won share, 60 → 40 | Difference ± SE | Credits a timeline, difference ± SE | Wall |
|---|---|---|---|---|---|
| Today's method (8 timelines from a new game) | 48 | 0.148 → 0.167 | +0.018 ± 0.014 (wins a career +0.15 ± 0.11) | −12,126 ± 4,498 (t −2.7) | 41.8 min |
| `hh-sim ab ... --farm --timelines 8 --knobs one_view=0`: today's read as one command, one commit, the same seeds ([trial_farm8.txt](trial_farm8.txt)) | 48 | 0.148 → 0.167 | +0.018 ± 0.014: today's numbers to the digit | −12,126 ± 4,498 | 16.2 min (the main box alone: a content arm is native only) |
| `hh-sim ab ... --from-timeline 3 --timelines 2` (timelines 3-4), 4 threads | 48 | 0.427 → 0.427 | 0.000 ± 0.052 (wins a career 0.00 ± 0.10) | −13,497 ± 7,054 (t −1.9) | 13.5 min (3.3 the fork states, kept for the next question) |
| `hh-sim ab ... --from-timeline 2 --timelines 1 --metric credits`, 3 threads | 24 (stopped itself) | 0.083 → 0.083 | none | −29,016 ± 6,244 (t −4.6) | 4.5 min |
| Timelines 3-4 again after the speed-ups (`one_view` on), 6 threads, fresh seeds 6213-6308 | 96 | 0.417 → 0.375 | −0.042 ± 0.035 (wins a career −0.08 ± 0.07) | +420 ± 5,199 | 10.2 min (2.7 the fork states) |
| That read carried on to seeds 6213-6452 ([trial240.txt](trial240.txt)) | 240 | 0.390 → 0.379 | −0.010 ± 0.022 (wins a career −0.02 ± 0.04) | −2,717 ± 3,290 | 26.4 min in all |

**Answer:** 40 energy costs credits where the plant first matters (about 10% in timeline 2,
4% over a career; gone by timelines 3-4) and does not move timelines won: −0.010 ± 0.022
won share over 240 seeds, so any effect is under about 0.05 (2 SE) either way; the
8-timeline read's +0.018 ± 0.014 was noise. Nothing was applied. On credits the new command
reaches a clearer answer (t −4.6 against −2.7) in a ninth of the wall-clock. On wins,
today's precision (SE 0.11 wins a career) took 41.8 minutes; the new command reads SE 0.10
in 13.5 minutes before the speed-ups and SE 0.07 in 10.2 after them (twice the seeds; 48
would be about 5 minutes, an eighth of today's), and SE 0.04 in 26.4. The command's own
table is each folder's `report.txt`; the commands are in `docs/simulator.md`, *An A/B read*.

A caution about this question: the plant itself is rarely bought (34 copies on 27 of 48
seeds over timelines 3-4 at 60; 3 copies in timeline 2), yet credits move. The number also
feeds the player's own choices (what it values and buys instead), so part of the shift is
the sim player's reaction, not the plant's output.

A pilot on 12 tuning seeds stopped at "40 is higher on won, t 2.6", which the fresh seeds
did not show: hence `--min-seeds` (24 by default) before the stop rule may fire.

**A second question, to see a number that does matter** ([solar.txt](solar.txt)): `hh-sim ab
content:buildings.solar_panel.produces.energy 6,5,7 --from-timeline 2 --timelines 1 --metric
credits`, 48 fresh seeds, three arms, **183 seconds** on 6 threads. 5 energy: timeline 2's
credits −11% (−31,994 ± 6,418, t −5.0), the player's own ships −10% (t −2.5). 7 energy:
timeline 2 won on 0.27 of seeds against 0.04 (t 3.4), fleet strength +14% (t 4.5), credits
unmoved. Reported, not applied.

## Speed-ups taken (parts 3 and 4, amendment #15014)

Time is the wall-clock of three 8-timeline careers played back to back on one thread on a
calm box ([timing.py](timing.py); base 164.8 s), so each row's saving is its share of the
compute in the evaluation above.

| Speed-up | Kind | Time × (cumulative) | Saved on the evaluation | Result shift |
|---|---|---|---|---|
| `timelines`' ship-funding read from the state, not a view built each day | exact | | | none |
| `note_unlocked` walks each kind's ids in order beside the sets (no string search a day) | exact | 0.85-0.90 with the row above (helper's CPU read, one build) | | none |
| `timelines`' achievement, fleet and market reads only on the days they can change | exact | | | none |
| The generalist's program seats read from the state (one view rebuild fewer a look) | exact | **0.84** (all exact ones) | 16%, ~13 of 83 CPU-min | none: same careers, pins and checkpoints ([same.py](same.py)) |
| `one_view`: a look keeps its view, rebuilt only after a purchase, launch, pick, point or retirement | changes play, **kept** | **0.65** (0.77 of the exact build) | a further 19%, ~16 CPU-min | won 0.152 → 0.166 (+0.014 ± 0.009), waves a timeline +0.081 ± 0.030, credits +1.7% (t 1.9); 144 fresh seeds |
| Fork at the timeline the number first matters, play only the timelines that carry the measure (`ab --from-timeline K --timelines N`) | design | 0.43 of the days (0.30 with the states kept) | 57-70% | the same question, asked of timelines 3-4 |
| Arms from one binary (`--content-set`, `--set`, knobs): no commit and no build an arm | design | | 16.6 min of 41.8 | none (the spliced number plays as the committed one) |

Together: 96 seeds in 10.2 minutes in the answer table, against today's 48 in 41.8.

## Play-changing speed-ups measured (amendment #15014's rule: keep only if no weaker on timelines won, 48+ fresh seeds)

`hh-sim ab knobs ... --farm --timelines 8`, the strong Nationalist, seeds 6063-6206 (144; the
`max_gap` arms 6063-6110, 48). Time × is against the exact build, same timing read (rows
marked * from a helper's 3-timeline read).

| Knob | Time × | Won share (base 0.152; 0.148 on the first 48) | Other shifts | Verdict |
|---|---|---|---|---|
| `one_view=1` | 0.77 | 0.166, +0.014 ± 0.009 | waves +0.081 ± 0.030, credits +5,208 ± 2,741 | **kept, now the default** |
| `no_peek=1` | 0.92 | 0.151, −0.001 ± 0.008 | credits −5,506 ± 2,863 | not kept: beside `one_view` it loses 0.015 ± 0.009 won and 3.5% credits (t −3.3) |
| `one_view=1,no_peek=1` | 0.81 | 0.149, −0.003 ± 0.008 | credits −6,760 ± 2,722 (t −2.5) | not kept (against `one_view` alone: won −0.017 ± 0.009, credits t −4.1) |
| `max_gap=20` | 0.78* | 0.107, −0.042 ± 0.014 (t −3.0) | first win a timeline later | dropped |
| `one_view=1,no_peek=1,max_gap=20` | 0.70* | 0.130, −0.018 ± 0.017 | credits −11% (t −6.6) | dropped |
| `min_gap=2` | 1.08-1.10* (slower: more days played) | not farmed | | dropped |

`one_view`'s other checks: `handsfree --timelines 8 --reference` on seeds 6063-6110 wins a
career within 8 timelines on 46 of 48 seeds (41 without it), first win at timeline 4.40
(4.35); the ladder on seeds 6207-6212 has casual play the same runs with and without it,
medium within 1% on run credits and skilled within 2%. The shipped hands-free programs
(`handsfree --timelines 8`, whose Act 1 the generalist plays) on the same 48 seeds: a career
won within 8 timelines on 0.44 of seeds against 0.40 before (+0.04 ± 0.08), credits a run
unmoved: no re-tune. The strong Humanist and Rationalist with and without it
([one_view_ideologies.txt](one_view_ideologies.txt), seeds 6501-6548, 8 timelines): neither
wins a timeline either way; waves −0.018 ± 0.038 and −0.010 ± 0.041; the Humanist's credits
−2.0% (t −2.4), the Rationalist's −0.3%. One checkpoint rebuild and one re-pin
(`GENERALIST_PIN`); the ladder's and the hands-off pins did not move.

## What is left in a career

After the exact fixes (the same sampler): real days 41%, views 41% (`Generalist::programs`
22%), `note_unlocked` 6%, ship funding 3%. With `one_view=1,no_peek=1` (the one profile taken
after the knobs, before `no_peek` was dropped): real days 58%, views 18%, the player's
decisions 9%, `note_unlocked` 7%. The shipped player, `one_view` alone, profiled the same
way in 400: real days 55%, views 24% (the look's one view 20%, of which the day played on a
copy 7%), the player's decisions 9%, `note_unlocked` 7%, and `timelines`' own per-day reads
still 11% (ship funding 4%, achievements 3%, Earth Tech 2%, fleet 2%): a watch that skips
them for a read of wins and fleets is the largest exact step left. The next exact candidates, none started:
`Rules::apply` clones the whole state for an action (~3%); `note_unlocked` could skip days
on which no flag, count or research moved; interned ids for string-keyed state (the tick's
`resolve` and `clamp`, 16%).

## Files

- [noise.py](noise.py): two farm files (a base and an arm) → the paired table by timeline span.
- [same.py](same.py): two builds play the same careers, and their time ratio.
- [timing.py](timing.py): builds and knob sets timed back to back.
- [trial_farm8.txt](trial_farm8.txt), [trial240.txt](trial240.txt), [solar.txt](solar.txt), [one_view_ideologies.txt](one_view_ideologies.txt), [knobs144.txt](knobs144.txt) and [knobs48.txt](knobs48.txt) (the
  six arms on the first 48 seeds): the commands' own reports.
