# 423: the Ideologies panel's columns

Matt's rulings (Dec 20): docs/rulings/ui.md, *Ideologies view*, and docs/rulings/boredom.md
(the milestone hover). What the engine holds: docs/rules/ideology.md, *The run's tally*.

## What changed

- **Top section, three columns**, one a faction: rank, ×m and score; this run's score change
  split by source (its own funding, and the loss from funding each other faction); under each
  the per-fund rate with its factors named ("−0.29 per Humanist fund (record ×0.58)", and
  Unity or a Cortex talent when one scales the cut); then its effects in force. Show every
  effect adds each line's formula under it (on hover without it). Focus's share and the fade
  sit under the columns.
- **The tally** is new state, `Run::ideology_moves` (axis → the axis funded → score moved this
  run), written only by `ideology::fund`. It is saved, so a reload keeps the split, and
  `GameState::fingerprint` strips it: no fingerprint, golden constant or replay moved, and
  `RULES_REVISION` stays 162 (the exception sentence is in docs/rules-changes.md). A save
  from before it shows the unsplit part of the run's change as its own row.
- **The fade in years:** the half-life in days over `economy.days_per_year` (365), one
  decimal: 584 days reads "1.6 years". The formula keeps days.
- **Milestone hover:** a shown rank-5 slot's hover is the project's Projects card, read-only,
  the slot's text its note. A read-only card of a project not open yet now lists its costs
  on one line (it has no funding rows); a program row's hover of a locked project (401) is
  the same card, so it gained the line too.

## Browser check

`check.mjs` (its header says how to run it), against `vite preview`; `check.json` is its
record. From the `act2_timeline4` checkpoint (Nationalist holds a rank-6 investment record,
factor 0.581395; Humanist and Rationalist none), all research completed by cheat, a program
of `fund humanists` run 20 times:

| Column | This run | Row for the Humanist funds | Per fund |
|---|---|---|---|
| Nationalist | −5.8 | −5.8 from funding Humanists | −0.29 per Humanist fund (record ×0.58) |
| Humanist | +20 | +20 from funding Humanists | +1 per Humanist fund |
| Rationalist | −10 | −10 from funding Humanists | −0.5 per Humanist fund |

The fade line read "While you are retired, every faction's score fades, halving every 1.6
years." Hovering Nationalist's rank-5 slot drew Lunar Power Exchange's card (When completed,
its description, "Costs:" 2,500 / 2,000 / 500 / 300) under the note "Rank 5: Opens the Lunar
Power Exchange project"; rank 10 and rank 15 kept their text. All 15 checks passed.

Not exercised in the browser: Unity's factor on the loss (the checkpoint doesn't hold Unity;
the factor list comes from `modifier_sources`, the same call every modifier breakdown uses).
