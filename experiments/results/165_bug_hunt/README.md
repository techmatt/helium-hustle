# 165: bug hunt (recent changes since 134)

Scope: recent changes since 134's hunt (`2f1bbc6`, 2026-11-27), the planner's focus first:
162's speculator rework, 163's Cloud Compute boredom, 164's plan search; then 155-160's
adversaries panel, art and palette, 158's live autoplayer, 140-151's cards, popups and prose,
146-149's sim players. Findings: [docs/qa-findings.md](../../../docs/qa-findings.md) rows
146-158 and its deferred rows; this page holds the rounds and how they were read.

## Rounds

| Round | Lens | Time | User-facing bugs | Wording / polish |
|---|---|---|---|---|
| 1 | Recent changes, engine and UI (162-164, 155, 158): a code read, each finding verified by a second reader; qa's default sweep (seeds 11-13, both widths) | 12:06-12:30am | 13 (pool and odds "0", two contrast misses, the jump with the autoplayer on, a failed checkpoint load, stale checkpoints, the Continue double-click's selection, six `hh-sim search` edges) | 8 |
| 2 | Recent changes, the rest since 134 (140-151 cards and popups, 155-160 palette, 146-149 sim, store and saves); qa on seed 11 with the new probes | 12:30-12:48am | 7 (the victory Ending's text and stacking, the dark pressure bar label, a fold lost, a scenario's 200x, `playlog`'s strict prior actions, `axes`' trade@) | 5 |
| 3 | qa on seed 12; Long runs with the autoplayer (12 minutes, `HH_LONG` + `HH_AUTOPLAY`); a read of the autoplayer's engine half | 12:48-1:05am | 1 (Medium or Casual with an ideology idle all run 1) | 1 |
| 4 | The checker sweep on the fixed build (qa seeds 11-13, both widths and themes) and e2e | 1:05-1:26am | 0 (qa 0 findings over 3 passes; e2e green) | 0 |
| 5 | qa4's captures looked at as a user (dark theme, the ending, the late panels) | 1:26-1:33am | 2 (round 2's Ending fix fell to its stand-in text; raw ids in Recent Activity after victory) | 0 |
| 6 | qa on seed 11 with round 5's fixes and checks; the late panels (Timeline, Earth Lab, Vault, Dyson) looked at | 1:33-1:43am | 0 | 0 |
| 7 | Odd input on the autoplayer toolbar (`odd_input.mjs`: mashed, params switched while playing, a reload and a scenario start with it on) | 1:37-1:40am | 0 | 1 (mashing saves one identical checkpoint per Off) |

Stopped on yield after rounds 6 and 7.

## The checker

`web/scripts/qa.mjs` gained (web/TESTING.md, *QA checker*):

- **The live autoplayer probe** after run 2's play log: every toolbar option, On at 10x,
  a 60-day jump with it on (must play every day), Off's checkpoint listed and loaded.
- **The speculator probe** in scenario `speculator_crowd`: one good a pad, 10-day jumps to
  the first burst, the burst line, the card's count against the tracker, each pool's figure
  on the card against Launch Pads' Markets, never "0" above 0.
- **A double-click on Continue selects nothing** (the forced retirement's check).
- **Card art at 76 px on a narrow card** (151) is no longer a finding.
- **`HH_AUTOPLAY` with `HH_LONG`**: the autoplayer's long run, Off and On every 3 minutes,
  checkpoint storage logged and checked (save and checkpoints under 4 MB, no failed notice).

The long run (skilled, 12 minutes at 10x, 14 runs): heap 3.0-4.6 MB, DOM 420-1,200
elements, save 29-188 KB, checkpoints 0-317 KB, every frame under 40 ms after the first
minute (one 267 ms frame in minute 1, the autoplayer's first start).

`odd_input.mjs` (this folder) is round 7's check, rerunnable against a `vite preview`
(`HH_URL=... node experiments/results/165_bug_hunt/odd_input.mjs`, ~1 minute; results in
`out/165_bug_hunt/odd/`).

## Looked at as a user

- The Adversaries view after a burst (`165_speculator_burst.png`): the card, tracker, pools
  and the surge line agree.
- The victory Ending after the fix (`165_ending.png`): the Epilogue's outcome in two paragraphs.
- A first visit at 1x for 5 minutes (qa's `HH_PACE`): a hands-off player reaches Burnout at
  day 201 with 0 credits a day; nothing broken.
