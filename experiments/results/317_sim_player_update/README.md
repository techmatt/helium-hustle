# 317: the sim players brought up to date (rules 115)

The game moved a lot from 300 to 311 (ATLAS, energy costs, 310's Act 2 economy, `while`
loops). This item updates the four sim players to play the current game. No game number
changed and there is no `RULES_REVISION` bump: every change is player code or a sim program.

## Measures

| Player | Main measure | Length |
|---|---|---|
| Generalist (`timelines --timelines 8`) | mean wave-1 ratio (nothing wins in 8 timelines, so the score, timelines to the first win with 9 for none, does not separate) | mean program entries over the timelines' ticks (`Fall::program_len`, new) |
| Expert (author + planner, `--player expert`) | the same | the same |
| Hands-off (`experiments/handsoff.json`) | credits a run from run 2 | the loadout's entries |
| Hands-free (`handsfree --timelines 8`) | score: timelines to destroy the mothership, 9 for none | program lines |

All reads are paired by seed (307's convention). Old is commit 6557708 (main's players plus
the readouts); the old hands-free set is `farm/old/`.

## Old vs new, fresh seeds

| Player (seeds) | Old (SE) | New (SE) | New − old (SE) | Length old → new |
|---|---|---|---|---|
| Generalist (4451-4522, 48) | 2.327 (0.020) | 2.320 (0.018) | −0.007 (0.028) | 4.0 → 4.0 |
| Generalist (4363-4386, before #10990) | 2.320 (0.023) | 2.357 (0.028) | +0.036 (0.035) | 4.0 → 4.0 |
| Expert (4475-4498) | 0.685 (0.011) | 0.797 (0.010) | +0.112 (0.015) | 1.0 → 2.2 |
| Expert (4387-4410, before #10990) | 0.665 (0.011) | 0.799 (0.008) | +0.134 (0.012) | 1.0 → 2.2 |
| Hands-off (4411-4426) | 4,249 (43) | 11,839 (119) | +7,590 | 43 → 24 |
| Hands-free (4427-4450) | 9.00 (0) | 8.17 (0.40) | −0.83 (better) | 31 → 38 |

Beside these:
- **Generalist:** flat. Its two 24-seed halves read −0.049 (0.037) and +0.035 (0.041). Its
  gain was meant to be pricing, and `pay=1`'s +0.10 on spent seeds did not carry to fresh
  ones. Fleet 173 → 174. Score 8.90 (0.09) → 8.98 (0.02): rare wins, a difference inside its SE.
- **Expert:** fleet 10.6 → 30.4 and credits a timeline 42k → 192k.
- **Hands-off:** the author's own credits a run went 7,143 → 9,586 over the same runs.
- **Hands-free:** the new set wins 4 careers of 24, in timelines 3, 3, 4 and 6. Its wave-1
  ratio is ×1.93 (0.02) against ×0.67 (0.01).

All tables: `fresh_tables.md`, `tuning_*.md`, `handsoff/`.

## The simplicity prior (Matt, Dec 9)

The form chosen (docs/rulings/sim-players.md):
- A compared program is ranked on its measure × (len/len_ref)^−0.11 when higher is better,
  or × (len/len_ref)^0.11 when lower is better. Halving the length is worth ×1.08, inside
  Matt's 5-10%.
- The heuristic players take it as a tie-break.

Where it traded:
- **Hands-off:** it picked the 24-entry loadout over longer ones within its 1 SE.
- **Generalist:** it dropped the `engines` arm on the author (no better, more code).
- **Hands-free:** the set grew 31 → 38 lines. Adjusted, it scores 8.17 × (38/31)^0.11 = 8.35,
  still clearly better than 9.

## What changed and why

- **Prices are the engine's.** The generalist's pad prices are `shipments::pay` (`pay=1`).
  The planner's model and econ price launches with `shipments::act_pay_mult` ×
  `shipment_credit_mult`, and commands × `programs::sales_factor`. Before this, the planner
  priced Act 2 launches as Act 1's, so it built for compute.
  - Reads (spent seeds 4031-4042): generalist `pay=1` +0.10 (0.05); expert pricing +0.092
    (0.018).
- **The generalist's step worth stays at content credits.** The engine's faded figure
  (`fade=1`, or `fade=2` ranking only) read −0.26 (0.04) and −0.43 (0.06) wave-1 ratio.
  - Why: the fade scales every command's credits alike, but not their boredom, which is
    priced by 277's `boredom_price` (tuned on unfaded credits). A faded step reads under its
    boredom, so the earner falls to a boredom-free command (idle) and the run loses what it
    made.
  - A fix would retune the boredom price against faded credits. That is a larger change than
    this item.
- **The expert's wall.** In a launch-only Act 2 economy, a Research Lab's circuits had no
  maker and no buy command, so quest 2.1 stalled for a whole timeline. The planner's model
  did not see circuits as unmade.
  - The author now buys a walled price part's maker, or makes it the look's target so the
    programs' bridge buys its inputs.
  - Read +0.124 (0.022) with pricing; 2.1 now lands in timeline 1.
- **ATLAS:** the author pays him as the generalist does (`appease`). It read no effect,
  because ATLAS never noticed the expert.
- **Hands-off:** a new 24-entry loadout, searched (`handsoff/search_tables.md`). A `while
  credits < 200` bootstrap loop, then panels, excavators, a smelter, a pad on He-3 and a
  refinery.
- **Hands-free (amendment #10895):** the benchmark's start grants Artificial Cognition's
  flags but never completes the project. So from 299 to 317, Feed the Yards, Earth's Armada,
  the Ships group and AEGIS never opened.
  - Set Z funds Artificial Cognition in timeline 1, ships He-3 from a program of its own,
    funds Cutters past 10,000 credits and focuses Industry alone.
- **Amendment #10990:**
  - The planner's days left grow boredom with `boredom::escalation`.
  - The generalist uses one `agents::fundable` predicate, so a repeatable Ships row counts as
    open in `eaten()`.
  - Players play the built-in strategies.
  - `timelines`' `done:` line takes its quests from content (2.a-2.d and Act 3 now show).
  - The maker buy respects the projects' bank (diff review 2).

## Language findings (hands-free)

- A project's rate stays set once the program's pointer leaves the loop that set it.
- No reading tells whether a quest or project is done.
- `fund` sets one N on every cost.
