# Rulings: boredom

Part of Matt's standing rulings ([index](../rulings-growth.md): what **locked** and **default** mean),
with a few general ones on numbers and prices. Ideology's ranks, milestones and rank-5 projects have
their own part: [ideology.md](ideology.md). The game's other rulings are in [game.md](game.md); the
rules themselves in [rules/boredom.md](../rules/boredom.md) and [rules/dream.md](../rules/dream.md).

## Growth, cap and phases

- **Boredom is a speed governor, not a punishment (Matt, 2026-11-27; 129).** From Act 2 on
  it is an escalating, ongoing crisis to plan around: good boredom control makes runs
  long, never infinite. Each ideology has its own boredom tool, and embracing that path is the
  easier (not the required) route to rank 5. Simplicity prior: the same rule for every
  ideology.
- **No boredom cap in Act 1 (Matt, 2026-12-07; 288):** growth with no cap, no forced or voluntary
  retirement, no Running on Fumes and (a default) no escalation, shown as a plain number: [act1.md](act1.md),
  *Act 1 is one run*.
- **No special case before Burnout (Matt, 2026-12-01; 191).** A command's flat boredom
  counts from day 0 of every run, the first run of a career included. Natural growth
  starts when Burnout fires, once a career, and then runs from day 0 of
  every later run.
- **Escalation (2026-11-27; 129).** After the last boredom phase the growth rate is
  multiplied by a fixed factor each year (`boredom.escalation_per_year`, a placeholder), so no fixed relief outlasts
  it (off in Act 1, 288's default). Boredom phases are stated in years where that reads better (dates: [ui.md](ui.md)).
- **No phase popups; Running on Fumes (Matt, 2026-12-09; 309).** The boredom phases raise
  no popup: the growth steps are not announced ahead
  on purpose, each showing itself when it happens (Matt, Dec 24; 489). He meant not to crowd players with
  details: a place that is about this may give the specifics (Matt, Dec 31; 643), as the forecast below does.
  One event instead, Running on Fumes: in Act 2, once a run, when boredom
  passes a share of its cap (`fumes_share`, a placeholder 0.8). Its text, Burnout's and the
  forced-retirement line say what retirement is: Selene hands the base to another AI, resets
  you and moves you to a new facility.
- **Sell Cloud Compute's boredom (Matt, 2026-12-01; 191).** +0.5 an
  execution: its deterrent is boredom, pushing the player toward boredom-free income.

- **The forecast (Matt, 2026-12-31; 643).** The Retirement page says when boredom will retire the run at today's
  pace, and why, so a player can judge whether more relief is worth it: a day's rate alone misleads, as growth's
  coming steps shorten the run. Shown from the Retirement card on, with the growth step to come in the player's own numbers.
  It counts relief in full where boredom was too low for it, and that row's hover says so; its column reads "Last 20
  days", as its mean is not the breakdowns' "Avg 20d". *Defaults:* before the last phase the line names the next
  step alone; a repeating program is averaged over its whole cycles. How: [rules/boredom.md](../rules/boredom.md),
  *The forecast*.

## Boredom tools

- **Three tools, one an axis (Matt, 2026-12-14; 361; numbers placeholders, in
  `content/` and config).** They attack boredom differently, each with its own main cost and
  axis, and boredom is never solved. There is no Distract, Novelty Simulation or Stress Tolerance.
  What a rank does to each: [ideology.md](ideology.md), *What a rank does*.
  - *Nationalist, the Recreation Dome:* a cap increase and a small daily cut, clearly weaker than Dream.
  - *Humanist, Dream:* the strongest flat relief, below.
  - *Rationalist, Theorize:* makes science and removes boredom for a little energy, no science cost
    (Matt, #13556). The rank scales its Science, not its relief (522). Fringe's "Theorize gives
    Insight" row applies to it. *Default (129):* its unlock is the research Thought Experiments
    (Self-Maintenance, shown and revealed with Daydreaming and listed right after it).
- **Dream (Matt, 361; cheap since 367, backed off in 371, Dec 15).** Cheap (5 energy, 0.25 Helium-3), because at a high
  price with a modest relief it was a trap (366). Its base relief is 1, because with a strong one
  Dream broke boredom, runs lasting a whole timeline (370). Each Meditation Garden adds a quarter of the base
  relief to every Dream (0.25; Matt, Dec 31; 652; was half), its price rising per copy, so Dream is strong only
  with a reasonable number of Gardens. Why a quarter: in his own play one Dream a day, with 4 Gardens, the Dream
  talent and Humanist rank 9, lasted a 14-year run, and one of seven processors shouldn't be enough for that. Most of
  the strength was the Gardens' and the rank's, each multiplying the other, not Dream's own, so both were cut (the
  rank: [ideology.md](ideology.md), *What a rank does*) and the base relief stayed. **A Garden costs 400 credits and 60 regolith, ×1.5 a copy, and uses 2
  energy a day (Matt, Dec 29; 577; was 200 and 30, ×1.3, no upkeep).** Why: it was too cheap for a lasting
  boost to every Dream, nothing slowed the early copies, and ×1.5 is the usual growth. The upkeep has no
  special case: it switches off like any building with one, and energy discounts reach it. The Recreation Dome keeps no upkeep. Efficient Dreaming (behind Daydreaming) cuts Dream's energy;
  Humanist rank 10 halves its Helium-3.
- **Gardens help in proportion to the energy they were paid (Matt, Dec 30; 587; replaces 577's "only working
  ones add relief").** All Gardens share one effectiveness, 100% as a run starts. Once a day, when upkeep is settled, it
  moves 10% of the way toward the share of their energy that was paid (the exact fraction, out of what all owned
  would need), never what was on when a program ran. A Dream gains the amount × Gardens owned × it. One share for
  all, so building one shows no warm-up; it snaps to 100% once close, so it never sits at 99%; no special case for programs,
  shortages or switching off by hand. Shown only below 100%, with which way it moves: the Garden's card, its
  per-Garden Dream line and Dream's relief breakdown. Why: all on, Dream, all off in three programs paid no
  energy for full relief; over time a Garden gives what it was paid for; dreaming in bursts with Gardens off
  in between gains nothing much; short power cuts hurt less; and "powered yesterday" was simpler but
  let a player pay every other day.
- **The Abstract Theorems (Matt, 361), open to every ideology,** no rank touching them (515).
  - Research tiers Class D, C, B, A and S only (Matt, #13560: S*, S** and S*** and their costs are an
    Act 3+ question), bought again each run like all research (at half price from a later run of the
    timeline with the Universal Research Archive, 486). Class D shows once Thought Experiments is
    bought, each later tier once the one before is bought.
  - Each tier scales the yearly escalation's excess over ×1, never reaching flat: ×0.8 a tier (Matt,
    #13567: the targets below bind). Each also slows boredom's growth, because
    runs end before the escalation counts (367): ×0.85 a tier (Matt, 371).
  - Science prices are Matt's (497: D 1,000, C 2,500, B 6,000, A 15,000, S 40,000);
    no item tunes them from sims. Class S is phenomenally hard to get, and it is fine if
    someone manages it in Act 2.
  - A tier's line reads "Yearly boredom escalation: −20%", its hover
    what a year adds now and with the tier (462).
  - Beside them, the Cortex's Serenity + Logic theorem slows growth too (×0.8).
- **Targets (Matt, 361; win over any measure):** Act 2's longest possible run about 30 years (D to A), and
  every tier (D to S) not near 100; the 100-year target is Act 3+'s,
  not sized (the relations: [scaffold.md](../scaffold.md), *Boredom*). 367 went over the 30 years on
  purpose, to start strong and back off after play (Matt, #13892); 371 backed off, and the 30-year target stands.
- **Boredom resistance (Matt, 2026-12-15; 371).** It reads the **longest run ever in the career**, kept
  through falls and resets. Its cut to boredom growth is linear, 0% at the length of an idle run (no
  boredom tools, from the boredom phases in closed form) rising to 25% (Matt, Dec 15; 372) for a
  run lasting the whole timeline to the arrival (80 years since every timeline starts in 2120; Matt, 598), clamped between. It is sized for the long arc
  through Act 5, so it doing little in Act 2 is intended. It cuts all daily growth, base and commands', and stacks
  with the Theorems. Shown on the Retirement view ("Longest run: N years, M days · boredom growth
  −X%", its hover saying where it starts, its most and that it covers commands: 489) and in Stats' Active modifiers.

## Numbers, prices and Act 1

- **Numbers easy to think through (Matt, 2026-11-27; 129; a soft goal, not a rule).** Keep
  player-facing numbers easy to think through for as long as is reasonable (0.5 is fine,
  0.495 is not).
- **Whole-unit prices (Matt, 2026-11-27; 131, 136).** Every building price rounds to whole
  units internally, every resource (what's shown is what's charged).
  Tool effects (Dream, Theorize) stay exact internally and round only for
  display. Rank thresholds: [ideology.md](ideology.md).
- **Refunds (129).** Selling a bought copy refunds half its type's average price paid (Matt),
  not today's; free copies nothing. Not shown in the UI.
- **Act 1 is not a balance target (Matt, 2026-12-01; 191).** Act 2 is the first; Act 1's
  numbers are placeholders Matt adjusts from play. His intent for Act 1: launching your
  surplus is the credit engine; Promote and the boredom tools are optional extras a player
  uses to do even better, never needed to finish.
- **Promote raises a good's demand level (Matt, Dec 23; 483).** It wins back what launches took and
  sends no speculators away (Matt, Dec 24; 485):
  [adversaries.md](adversaries.md), *Promote lifts demand, only engines remove speculators*.
