# 335: skilled launches and fleet funding

The generalist (skilled, with medium and casual inheriting) took the hands-free set's fleet
funding and its Earth Tech order, without its launch cadence: skilled ships about 100 He-3 a
timeline to the set's 187 on both sides of the change. The bar (skilled falls the mothership in
most careers within 8 timelines, median within about a timeline of the set's) is **not met**.

## What ships (generalist defaults; docs/generalist.md)

- `ship_finish` (on): a part-paid ship class is finished before another is started, while its
  remaining costs can be had (on hand, maker owned, or a buy command unlocked). The old pick
  switched classes mid-payment (seed 4908: a Cutter with every credit and 1,093 of 1,200
  titanium paid was left for a Dreadnought, then a Carrier). The main gain: own ships a
  timeline 0.5 to 1.4 and wave-1 strength 567 to 594 (t3_e against t3_a).
- `shipper` (on): in Act 2, once every non-credit, non-energy cost of the pad has an owned maker,
  the export line (the pad, then the pad good's maker) comes before the table's other builds;
  fuel is bought whenever an active pad holds cargo.
- `energy_hold` (on): in Act 2, while the build target's energy cost is above energy on hand and
  within the cap, loads, Promote, Introspect and Fund pause, purchases keep to fuel and the
  target's materials, and the earner skips energy-eating commands.
- `charter_wait` (on; amendment #12177): from timeline 2, while the Proving Grounds Charter
  shows undone, the Earth Tech funnel stays shut, `funnel_day` included.
- `pg_run` 6 to 8.
- `earn_to` (off, 0): measuring only; every value read worse.

## Findings

- **Launches are cargo-bound, not pad-bound.** The pad comes, but the Refinery comes late and
  runs regolith-starved; under a rank the pad lands after the processors and labs. Forcing the
  export line first (`shipper` without the makers' wait, t2_a/t2_b) doubled credits and launches
  (150 a timeline) but Earth Tech made fell from 126k to 94k and strength from 563 to 530, with
  no falls; with `energy_hold` too (t8_a) it read no better (518), so energy is not the whole
  cost. With the wait and `energy_hold`, launches stay about 100. Skilled's Earth Tech now
  nearly matches the set's (136k to 139k); the strength gap (604 to 686) sits with launches.
- **Energy stalls** are the generalist's Act 2 failure: the Smelter (25) and Proving Grounds
  (100) wait behind every 2-energy step. `energy_hold` fixes the stall without costing strength;
  an energy floor with any target and pausing Fund for the export line (t4) read worse (531,
  564) and were backed out.
- **Early credits:** the boredom-priced earner picks Idle early in a run; `earn_to` (a credit
  command unpriced under N credits) read worse at 1,000 and 3,000 (547, 557).
- **Falls are noise at this strength.** On the tuning seeds `charter_wait` alone (t2_f) matched
  main's strength to the unit with 0 falls against 5; t6_final read t5_c's strength with 6
  against 13. Strength is the measure.

## Fresh read (seeds 5003-5026, `timelines --timelines 8 --json` / `handsfree --timelines 8`)

Branch at d1486d2 (the shipped code; 47de17f changes only pins and checkpoints), main at
7fab0b0, both farmed with `--at`. Columns as in [tuning.md](tuning.md).

| Read | Fell | Median | Mean | ET made | Credits | TM % | Strength | Launches | Own ships |
|---|---|---|---|---|---|---|---|---|---|
| skilled main | 2/24 | 9.0 | 8.75 | 128,243 | 321,787 | 59 | 567 | 99 | 0.1 |
| skilled 335 | 7/24 | 9.0 | 8.08 | 136,374 | 346,455 | 57 | 604 | 100 | 1.4 |
| medium main | 0/24 | 9.0 | 9.00 | 122,364 | 288,124 | 60 | 556 | 97 | 0.0 |
| medium 335 | 3/24 | 9.0 | 8.54 | 125,437 | 322,309 | 67 | 573 | 100 | 1.6 |
| hands-free set (main = 335) | 24/24 | 5.0 | 4.67 | 138,930 | | | 686 | 187 | |

Paired (`paired.py`, 335 less main): skilled first fall -0.67 (SE 0.39), wave-1 strength +10.1
(SE 22.1); medium -0.46 (SE 0.28), +3.6 (SE 16.0). First falls: the set {3: 6, 4: 5, 5: 6,
6: 6, 8: 1}; skilled 335 {3: 2, 6: 2, 7: 1, 8: 2, never: 17}. No skilled fall in timeline 2.
Casual inherits, unread.

## Files

- [tuning.md](tuning.md): every tuning arm on spent seeds 4907-4930, with its commit.
- `table.py`, `paired.py`: the tables above from farm records.
- Farm records: `out/keep/335_farm/`, kept by conductor at
  `C:/Code/helium-hustle-control/.conductor/kept/helium-hustle/335_skilled_launches_and_fleet_funding`
  (f_* the fresh read, t* the tuning, main_tune 332's).
