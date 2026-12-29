# Rulings: boredom and ideology

Part of Matt's standing rulings ([index](../rulings-growth.md): what **locked** and **default** mean).
The game's other rulings are in [game.md](game.md); the rules themselves in
[rules/boredom.md](../rules/boredom.md) and [rules/ideology.md](../rules/ideology.md). Each axis's
outputs, boredom tool, passive and milestones as built, generated from content:
[tables/ideology.md](../tables/ideology.md).

- **No boredom cap in Act 1 (Matt, 2026-12-07; 288, replacing this page's Act 1 parts).**
  Act 1 is one run ([act1.md](act1.md)): boredom grows as before (Burnout starts the daily
  growth, commands add theirs) with no cap, no clamp from above and no forced retirement,
  and no voluntary retirement either. It shows as a plain number with its daily rate: no
  "/ 1,000", no bar, nothing that reads as a threat. Running on Fumes doesn't fire in
  Act 1 (it reads the cap). *Default, not Matt's (288):* the yearly escalation is off in Act 1.
- **No phase popups; Running on Fumes (Matt, 2026-12-09; 309).** The boredom phases raise
  no popup (Boredom Rising to Cognitive Collapse Imminent are gone; the growth steps, not announced ahead
  on purpose, each showing itself when it happens (Matt, Dec 24; 489), are
  unchanged). One event instead, Running on Fumes: in Act 2, once a run, when boredom
  passes a share of its cap (`fumes_share`, a placeholder 0.8). Its text, Burnout's and the
  forced-retirement line say what retirement is: Selene hands the base to another AI, resets
  you and moves you to a new facility.
- **Boredom is a speed governor, not a punishment (Matt, 2026-11-27; 129).** From Act 2 on
  it is an escalating, ongoing crisis to plan around: good boredom control makes runs
  long, never infinite. Each ideology has its own boredom tool, and embracing that path is the
  easier (not the required) route to rank 5. Simplicity prior: the same rule for every
  ideology.
- **Numbers easy to think through (Matt, 2026-11-27; 129; a soft goal, not a rule).** Keep
  player-facing numbers easy to think through for as long as is reasonable (0.5 is fine,
  0.495 is not).
- **Escalation (2026-11-27; 129).** After the last boredom phase the growth rate is
  multiplied by a fixed factor each year (`boredom.escalation_per_year`, a placeholder), so no fixed relief outlasts
  it (off in Act 1, 288's default). Boredom phases are restated in years where that reads better (dates: [ui.md](ui.md)).
- **What a rank does (Matt, Dec 26; 515, replacing 129's one modifier per axis, 361's Rationalist cut
  on Theorem prices and 499's on Theorize's Science).** Each axis moves two outputs, its boredom tool
  and one passive of its own, linear in the rank, nothing compounding; similar in size across the
  three, and each its own line with its number on the page. Numbers:
  [tables/ideology.md](../tables/ideology.md).
  - *Outputs, not energy:* energy varying with rank would make the game hard to calibrate. What is
    made, never what is bought (499's scope); Energy, Credits, Regolith and Ice belong to no axis.
  - *Theorize's Science, not its relief* (Matt, Dec 27; 522, replacing 499's and 515's): the tool
    line scales it, with the output line on top; the relief is flat. Dream is the main direct cut; the
    Rationalist fights boredom by making science for the Theorems.
  - *Losses at half rate:* funding one axis lowers two, and rank 10 puts the others near −8. A tool
    never works under a fifth of its base.
  - *Land for Humanist:* everything needs it, and it works only while the rank holds (read at each
    purchase, at most −80%; land owned never changes). Rationalist adds to Earth's own research, the
    gap included at the fading rank; Nationalist keeps the alert level (489).
  - No rank moves a building's or research's price. *Defaults (515):* the Cortex's daily Insight a rank
    stays flat (455); through the gap Focus stays as the run ended.
  - *The rank-10 passives follow the fading rank through the gap* (Matt, Dec 27; 521), day by day: a
    rank-10 passive holds only while the rank does. The gap fades scores by the days that pass, fewer
    near the arrival.
- **Whole-unit prices (Matt, 2026-11-27; 131, 136).** Every building price rounds to whole
  units internally, every resource (what's shown is what's charged).
  Tool effects (Dream, Theorize) stay exact internally and round only for
  display. Rank thresholds round to two significant figures after the
  geometric formula.
- **Rank thresholds 30% lower (Matt, 2026-12-04; 245; a placeholder in his 25-40%).** Rank 5
  should be somewhat easier, since unskilled players would find the old thresholds too hard
  now that only Fund moves ideology: `rank_base_score` 55 → 38.5, so 39 / 96 / 180 / 310 /
  510 (were 55 / 140 / 260 / 450 / 730). Rank-5 quests (1.6, 2.b) keep their wording.
- **AI Consciousness Act (Matt, Dec 7; 283, replacing 131's Cloud Compute ×1.5 and
  growth ×0.85).** Humanist's rank-5 project: once completed, Introspect gives more Insight,
  relieves a little boredom, and each Introspect also costs a few circuits (introspection
  wears hardware). *Default (283):* Insight ×1.25 and −0.1 boredom an Introspect; its circuit
  cost is Matt's (Dec 8; 295): 0.2 an Introspect.
- **Sell Cloud Compute's boredom (Matt, 2026-12-01; 191, raising 163's 0.3).** +0.5 an
  execution: its deterrent is boredom, pushing the player toward boredom-free income.
- **No special case before Burnout (Matt, 2026-12-01; 191).** A command's flat boredom
  counts from day 0 of every run, the first run of a career included. Natural growth is
  unchanged: it starts when Burnout fires, once a career, and then runs from day 0 of
  every later run.
- **Act 1 is not a balance target (Matt, 2026-12-01; 191).** Act 2 is the first; Act 1's
  numbers are placeholders Matt adjusts from play. His intent for Act 1: launching your
  surplus is the credit engine; Promote and the boredom tools are optional extras a player
  uses to do even better, never needed to finish.
- **Promote raises a good's demand level (Matt, Dec 23; 483, replacing 191's counter with a small
  lift).** It wins back what launches took and sends no speculators away (Matt, Dec 24; 485):
  [adversaries.md](adversaries.md), *Promote lifts demand, only engines remove speculators*.
- **Boredom tools (Matt, 2026-12-14; 361, replacing 129's and 191's; numbers placeholders, in
  `content/`).** Three tools attack boredom differently, each with its own main cost and
  axis, and boredom is never solved. Distract, Novelty Simulation and Stress Tolerance are
  removed. *Nationalist:* the Recreation Dome keeps its cap increase and regains a small
  daily cut, clearly weaker than Dream (reversing 191's "no daily relief"). *Humanist:*
  Dream, the strongest flat relief (367: cheap, a little energy and Helium-3, the base
  relief strong; 361's high price and modest relief made it a trap, 366); each Meditation
  Garden adds half the base relief to every Dream (371; a quarter in 367), its price rising per copy;
  Efficient Dreaming (behind Daydreaming) cuts Dream's energy; rank 10 still halves
  Dream's Helium-3. *Rationalist:* Theorize makes science and removes boredom for a little energy
  (Matt, #13556: no science cost; rank on its Science, 522, above; Fringe's "Theorize gives Insight" row still applies). *Every
  ideology:* the **Abstract Theorems** (no rank touches them since 515), research tiers Class D, C, B, A and S only (Matt,
  #13560: S*, S** and S*** and their costs are an Act 3+ question), re-bought each run like
  all research (at half price from a later run of the timeline with the Universal Research Archive, 486): Class D shows once
  Thought Experiments is bought, each later tier once the one before is bought; each
  scales the yearly escalation's excess over ×1 (Matt, #13567: ×0.8 a tier, the targets
  binding, not the prompt's "roughly halved" illustration), never reaching flat, and since
  367 also slows boredom's growth (×0.85 a tier since 371, ×0.7 in 367: runs end before the escalation counts); science
  prices Matt's (497: D 1,000, C 2,500, B 6,000, A 15,000, S 40,000);
  no item tunes them from sims. Class S is phenomenally hard to get, and it is fine if
  someone manages it in Act 2. A tier's line reads "Yearly boredom escalation: −20%", its hover
  what a year adds now and with the tier (462). Unchanged: the Serenity + Logic theorem (×0.8). **Targets
  (Matt; win over any measure):** Act 2's longest possible run about 30 years (D to A), and
  every tier (D to S) not near 100; the 100-year target is Act 3+'s,
  not sized (the relations: scaffold.md). **367 (Matt, 2026-12-14, #13892) put the 30-year
  target over on purpose:** Dream and the Abstract Theorems made clearly worth using, starting
  strong to back off after play (Dream cheap with relief 4, gardens +1 a Dream; each tier also
  cuts boredom growth ×0.7, the small rules change); 361's sizing script reads about 48 years
  for the realistic best before the growth cut, which it doesn't model, roughly 60+ with it.
  **371 backs off (Matt, Dec 15), the 30-year target standing:** below. *Default (129):* Theorize's unlock is the research Thought Experiments
  (Self-Maintenance, shown and revealed with Daydreaming and listed right after it).
- **Back-off and boredom resistance (Matt, 2026-12-15; 371; numbers in config and content).**
  370 showed Dream broke boredom (runs lasting a whole timeline). *Dream:* its base relief
  1 (was 4), its cost unchanged (5 energy, 0.25 Helium-3); each Meditation Garden +0.5 a
  Dream (amendment #14102, not the prompt's +1.25; was +1), so Dream is strong only with a
  reasonable number of Gardens. *Abstract Theorems:* the growth cut ×0.85 a tier (was ×0.7).
  *Boredom resistance* (replacing 129's resilience, a power of the best run within a
  timeline): it reads the **longest run ever in the career**, kept through falls and resets;
  its cut to boredom growth is linear, 0% at the length of an idle run (no boredom tools,
  from the boredom phases in closed form) rising to 25% (Matt, Dec 15, 372; was 20%) for a
  run lasting the whole timeline to the arrival, clamped between; sized for the long arc
  through Act 5, so it doing little in Act 2 is intended; it cuts all daily growth, base and commands', and stacks
  with the Theorems. Shown on the Retirement view ("Longest run: N years, M days · boredom growth
  −X%", its hover saying where it starts, its most and that it covers commands: 489) and in Stats' Active modifiers. *For now (Matt):* the first mothership fall may land
  at timeline 5-6; `swarm_scale` stays (he adjusts it later).
- **Only Fund moves ideology (Matt, 2026-12-04; 242, replacing 129's axis nudges).** Using an
  axis's boredom tool (a Dome purchase, a Dream or Theorize run) no longer nudges its score;
  only Fund commands move ideology (another axis's Fund still takes from it). A nudge back
  would be a talent.
- **No score below 0 outlives a retirement (Matt, Dec 27; 532).** A retirement sets any axis below 0
  to 0; those above fade as before. Friends Everywhere and the slower-decay talent kept negative
  scores too, so earning them partly hurt. Fund within a run is unchanged.
- **Refunds (129).** Selling a bought copy refunds half its type's average price paid (Matt),
  not today's; free copies nothing. Not shown in the UI.
- **Milestones (Matt, Dec 7; 283, replacing 2026-11-21's major ranks).** Milestones at 5 /
  10 / 15 / 20 per axis, each giving exactly one thing, beside the per-rank effects. Rank 10 is an Act 2 goal, 15 possible but not required, 20+ end-game. Rank 5: a
  timeline project (opens at best rank 5 this timeline, funds at floor(5/2) = 2; Matt, 288:
  the three open together from Act 2's first run, none in Act 1): Humanist
  the AI Consciousness Act, Nationalist one selling excess power (the Power Export Treaty:
  energy past the cap at the day's end sells at a modest rate, 0.25 credits (Matt, Dec 24; 486), no
  boredom, well below Sell Cloud Compute's per energy), Rationalist the Universal Research Archive (Matt, Dec 24; 486,
  replacing 283's keep and 386's career discount: research bought in an earlier run of the timeline costs
  50% less, any category, and it makes 2 science a day; runs buy their research again, and
  research known only from past timelines gets nothing; the discount shows where research prices do). Rank 10: a strong passive while the current rank is at least 10
  ([tables/ideology.md](../tables/ideology.md)).
  Ranks 15 and 20 have nothing in Act 2 (Matt, 2026-12-08): their slots read "Requires Act 3",
  reached or not (display only; the ranks stay reachable). The rank-5 "major effects" are gone (Humanist's
  Dream without He-3). The Ideologies card shows each axis's milestones, 5 and 10 "??" until reached;
  once reached a milestone stays revealed in every later timeline (its own career-wide
  record). *Hover (Matt, Dec 20; 423):* a rank-5 project milestone's hover is that project's
  full Projects card (cost, effects, description; read-only, its text the card's note);
  rank-10 passives and Act 3 slots keep their short text. *Funding lock (Matt, Dec 21; 437):*
  a faction project opened this timeline says both ranks wherever it shows (the milestone
  hover's top line, its Projects card, a program's `fund` row), with the player's own while
  under the funding rank ("Opened at rank 5 this timeline. Funding it needs Humanist rank 2;
  yours is 0."), and its filled circle carries a small lock until it is fundable; one not
  yet opened says the funding rank too. *Default:* the lock also shows on a circle filled
  in Act 1, where no faction project opens. *The milestone track (Matt, Dec 13; 349):* the milestones show as a track in Earth
  Tech's row look, under the score bar (kept: it shows within-rank and negative progress):
  circles at 5 / 10 / 15 / 20 on a row from 0 that fills by rank (empty at 0 or below, every
  circle still shown), a short label under each and the full text on hover (cheats marker
  included); a project's circle fills once reached (this timeline's best), the passive's
  only while it holds, "Requires Act 3" ones dimmed as Earth Tech's not-open row. Nationalist's per-rank alert level is lowered so it matters to the fleet without
  deciding it alone.
