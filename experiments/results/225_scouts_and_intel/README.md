# 225: swarm scouts and intel

Rules: [docs/rules/scouts.md](../../../docs/rules/scouts.md); pacing relations:
[docs/scaffold.md](../../../docs/scaffold.md), *Scouts*; screen:
[docs/ui/battle.md](../../../docs/ui/battle.md), *The Space screen*. Rules revision 69.
Every number is a placeholder.

## Calibration (Matt's targets)

The first scout most likely escapes; the next falls in about 5 years; later ones faster. Tuned
on seeds 1-40 (surveyor hull 1,200 → 800, `intel_per_rank` 3,650 → 5,475), then frozen.

**Fresh read**, seeds 3719-3758 (docs/seeds.md), timeline 1 of each, every scout's outcome:
`cargo test -p hh-core --release scouts::read -- --ignored --nocapture` with `SEEDS=3719,...,3758`.
Per seed lines and the table: [fresh_read.txt](fresh_read.txt).

| Wave | Scouts | Destroyed | Escaped | Median years to destruction |
|---|---|---|---|---|
| 1 (2160) | 111 | 0 | 111 | none: all teleport away at 7.0 |
| 2 | 108 | 78 | 30 | 6.0 |
| 3 | 105 | 105 | 0 | 3.9 |
| 4 | 94 | 86 | 8 | 3.3 |
| 5 | 98 | 96 | 2 | 2.9 |
| 6 | 60 | 6 | 0 | 1.4 (most still here at the arrival) |

Intel rank at the arrival: 1 (2 seeds), 2 (4), 3 (12), 4 (11), 5 (7), 6 (4); swarm strength
1.1^rank. The fleet at the arrival: 46 ships on every seed. The read is the calendar alone
(`timeline::tick` day by day from the reveal, no player), so Earth Tech's Industry adds nothing
and `K` stays at its base: what a player's Industry does to these numbers is unread. The
seed moves only the waves (sizes, gaps, types, sites, dwells).

## Browser check

[check.mjs](check.mjs), against `vite preview` (from `web/`:
`HH_URL=http://localhost:55805/ node ../experiments/results/225_scouts_and_intel/check.mjs`):
1.6's checkpoint, the calendar jumped to the first wave. Shots in [shots/](shots/), also in the
shared folder as `225_*.png`:

- `first_contact_slide`: First Contact's first slide (draft text, no painting yet).
- `space_first_wave`: the slides end on the Space screen; the first wave's scouts.
- `space_hunting`: three years on, Earth's first warships at the scouts' sites.
- `wave_modal`: the next wave's modal; `space_second_wave`: the screen after it, intel rank 1.
- `swarm_card`: the Adversaries panel's Swarm card.
