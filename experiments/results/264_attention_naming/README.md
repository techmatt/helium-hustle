# 264: Attention naming (and parked P1, Earth Tech's `forever` rows)

The adversary value is Attention in every layer (Matt, Dec 5): state `Adversary::attention`,
`attention::attention()`, the view's `adversaries[].attention`, param descriptions, the
Adversaries card's label and `.adv-attention` class, scenarios and docs. Earth Tech lost its
unused `forever` scope, replacement nodes and `saga.earth_tech.kept` (P1). Rules revision
88 → 89 for the state's shape; play is unchanged.

## The before/after read

Built `hh-sim` at c460de2 (before) and with the change (after), same seeds (101, 102; a
comparison, no tuning), and ran:

- `hh-sim timelines --seed S --timelines 3`: the skilled generalist through three timelines
  (about 51,000 ticks each), speculators and rival crews in play, each arrival battle's own
  fingerprint printed. **Identical, line for line** (the wall-clock time aside).
- `hh-sim run --seed 101 --ticks 20000` and `hh-sim run --seed 7 --ticks 4000 --scenario
  speculator_crowd` (five speculators from the start, the scenario's renamed key): identical
  but the header's revision and content hash and the final state fingerprint, which hash the
  state's JSON (the renamed key, the removed field) and the content rows (`scope` and
  `replacement` dropped).

Also identical: the rebuilt debug checkpoints' seeds and ticks (`index.json` moved only its
`rules_revision`). Outputs: `before/`, `after/`.

## What still says "pressure"

Only other senses: demand's `rival_pressure` (the market rivals' dumps on a good's demand,
module `demand`), story text ("pressure comes from someone wanting something", the "Pressure
valve" beat), the ruling's own "never pressure", and dated write-ups under
`experiments/results/` (history, exempt) and `reference/` (the read-only Godot build).
