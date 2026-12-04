# 235: mixed fleets (the screen and the fleet's common pace)

Rules revision 73 → 74. Two battle rules (`crates/hh-core/src/battle/mod.rs`; docs/ui/battle.md,
*Movement*) and a refit of `warships.mix`:

- **Big ships screen the small.** The enemy reckons a big ship of humanity's `field.screen`
  (configs/battle.json, 5) times nearer than it is, in choosing whom to close on and in its
  nearest-first fire (flak, laser). Reach is the true distance; railguns and missiles pick as
  before. Exact: other targets' distance² is scaled up by screen², never a big ship's divided.
- **The fleet closes together**, at its slowest living ship's pace, while any enemy is on the
  field (going home after a wave, each at its own speed).
- **One-type fleets play exactly as before** (a test, and on the fresh seeds every one of
  the 190 single-type fleets × 16 seeds gave identical rows on main's build and this one), so
  233's costs stand unchanged.
- **`warships.mix`**: Picket 2, Cutter 1, Hornet 2, Tender 2, Ranger 2, Carrier 1,
  Dreadnought 1, Ark 2 (was 2, 2, 2, 2, 1, 1, 1, 1).

## Why mixes lost (233's finding, re-read)

Per-type survivors of a wave ([tuning/](tuning/), from a temporary print, not committed):
the losses in a mix fall on the fast, short-reached small ships, Tenders (attack reach 85)
and Pickets (speed 125, reach 120), which meet each group of the swarm first and alone; the
big and long-reached ships arrive late or stand off. In a one-type fleet the whole fleet
meets the swarm together. So it is defeat in detail by speed and reach, not only the rings:
even the five small types mixed need 10-20% more than a single small type.

## Variants tried (tuning seeds 1-16, rank 5; [tuning/variants.txt](tuning/variants.txt))

B50, points to beat all three waves on half the seeds (calib.py, budgets 200k-640k):

| Variant | 233's mix | Even all 8 | Small 5 | Big 3 |
|---|---|---|---|---|
| main | 463k | 452k | 383k | 342k |
| common pace only | 407k | 415k | 387k | 334k |
| shared rings (no inner/outer) | 455k | 429k | 378k | 342k |
| shared rings + pace | 378k | 374k | 381k | 334k |
| big ships on the outer rings + pace | 374k | 361k | 381k | 355k |
| screen 3 only | 455k | 438k | 383k | 342k |
| screen 3 + pace | 343k | 351k | 387k | 334k |
| **screen 5 + pace (shipped)** | **335k** | **329k** | 387k | 334k |
| screen 8 / 20 + pace | 337k / 335k | 331k / 327k | 387k | 334k |
| screen 5 + pace + shared rings | 331k | 327k | 381k | 334k |

The ring variants move single-type fleets (shared rings made the Cutter 312k) for ~1% on
mixes, so the rings stay. The screen saturates at about 5.

## The refit ([refit.py](refit.py), [refit.json](refit.json), [tuning/refit.txt](tuning/refit.txt))

209's rule on the arrival: all 255 count mixes of the eight types (weights 1-2, lowest
terms), each played over budgets 290k-400k (8 steps) × seeds 1-16; ranked by B50 (on the
fleets' actual cost: a first pass at one fixed budget favored mixes whose few big ships
rounded up); among the 33 within 5% of the best (317k), the most ability kinds firing at
once: the pick, 330k, kinds 3.07. 233's mix ranked 149th (346k). Every top-15 mix has Ark 2.
The refit read ran before the diff review made the screen's compare exact (a change only on
exact ties).

## Fresh seeds 3823-3838 (rank 5, budgets 200k-800k in 16 steps)

[fresh_singles_before.txt](fresh_singles_before.txt) = [fresh_singles_after.txt](fresh_singles_after.txt):
Picket 370k, Cutter 348k, Hornet 336k, Tender 321k, **Ranger 308k (best)**, Carrier 355k,
Dreadnought 331k, Ark 322k; mean 336k. (233's fresh seeds had Ranger 326k, Tender 314k best:
the grid steps ~18%, so a type's B50 moves ±10% between seed sets.)

| Mix | Before (main) | vs best single | After | vs best single |
|---|---|---|---|---|
| refit `warships.mix` | 421k | +37% | **335k** | **+9%** |
| 233's `warships.mix` | 469k | +52% | 337k | +9% |
| even shares, all 8 | 453k | +47% | 339k | +10% |
| small types only | 367k | +19% | 374k | +21% |
| big types only | 337k | +9% | 335k | +9% |
| Picket + Cutter (start) | 334k | +8% | 332k | +8% |

[fresh_mixes_before.txt](fresh_mixes_before.txt) (main's build via `scripts/baseline.py`),
[fresh_mixes_after.txt](fresh_mixes_after.txt). Leave-one-out on the refit mix
([fresh_refit_loo_after.txt](fresh_refit_loo_after.txt)): Ark out +12%, Dreadnought out −9%,
Carrier −3%, every small type within ±2%.

## Limits

- The bar (an all-type mix within about 10% of the best single type) is met at +9% on the
  fresh seeds and +3% on the tuning ones (best single 321k there); against the singles' mean
  the mixes now sit at par.
- The small-only mix is no better (+21%): its Tenders still brawl at the front, and the
  common pace slows its Pickets. Not the bar; noted.
- In mixes the Ark is worth more than its single-type cost says, the Dreadnought less
  (leave-one-out). 233's cost rule prices single-type fleets, so costs were left alone.
- Intel fixed per arrival mock and nothing built between waves, as 233.
