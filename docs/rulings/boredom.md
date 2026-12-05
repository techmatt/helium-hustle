# Rulings: boredom and ideology

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The game's other rulings are in [game.md](game.md); the rules themselves in
[rules/boredom.md](../rules/boredom.md) and [rules/ideology.md](../rules/ideology.md).

- **Boredom is a speed governor, not a punishment (Matt, 2026-11-27; 129).** Through Acts 1
  and 2 it is an escalating, ongoing crisis to plan around: good boredom control makes runs
  long, never infinite. Each ideology has its own boredom tool, and embracing that path is the
  easier (not the required) route to rank 5. Simplicity prior: the same rule for every
  ideology.
- **Numbers easy to think through (Matt, 2026-11-27; 129; a soft goal, not a rule).** Keep
  player-facing numbers easy to think through for as long as is reasonable (0.5 is fine,
  0.495 is not).
- **Escalation (2026-11-27; 129).** After the last boredom phase the growth rate is
  multiplied by a fixed factor each year (`boredom.escalation_per_year`, a placeholder), so no fixed relief outlasts
  it. Boredom phases are restated in years where that reads better (dates: [ui.md](ui.md)).
- **One modifier per axis (2026-11-27; 129).** `m = 1.1^rank`, negative ranks symmetric
  (below 1, never zero); each axis's ×m shows on its Ideologies card. It does exactly two
  things: its tagged buildings (its boredom building among them) cost ÷m, land
  excluded, and built buildings are unaffected; and its boredom tool's effect is ×m. Nothing
  else scales by rank: not energy, general output or upkeep. It replaced every earlier
  per-rank bonus and discount (demand, speculator decay, science output, land, research
  price, boredom growth, overclock duration). *Default (129):* the tags are Nationalist:
  Recreation Dome, Launch Pad, Arbitrage Engine; Humanist: Data Center, Battery;
  Rationalist: Research Lab, Fabricator.
- **Rounding after ÷m (Matt, 2026-11-27; 131, 136).** Every building price rounds to whole
  units internally, after the ideology modifier for a tagged one, untagged ones too, every
  resource (what's shown is what's charged).
  Tool effects (Dream, Theorize) stay exact internally and round only for
  display. Rank thresholds round to two significant figures after the
  geometric formula.
- **Rank thresholds 30% lower (Matt, 2026-12-04; 245; a placeholder in his 25-40%).** Rank 5
  should be somewhat easier, since unskilled players would find the old thresholds too hard
  now that only Fund moves ideology: `rank_base_score` 55 → 38.5, so 39 / 96 / 180 / 310 /
  510 (were 55 / 140 / 260 / 450 / 730). Rank-5 quests (1.5, 1.d) keep their wording.
- **AI Consciousness Act (Matt, 2026-11-27; 131).** Its one boredom entry is Cloud Compute
  ×1.5; the Load Pads and Disrupt Speculators entries are gone. *Default (163, 191):* ×1.5
  of the command's own boredom as it stands.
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
- **Promote is a counter that can also lift a little (Matt, 2026-12-01; 191).** Its term
  (the good's own and the coupling share) counts only up to what speculators and rivals are
  taking off that good, plus a share of the background (`base_demand + noise`;
  `demand.promote_lift`, a placeholder). It never offsets the player's own launch
  saturation, still fades daily and still dampens the pool. Undoing saturation is a later
  upgrade and abilities will raise the lift later: neither is built.
- **Boredom tools (2026-11-27; 129, numbers placeholders, in `content/`).** Nationalist:
  the Recreation Dome, its cap increase ×m (*Matt, 2026-12-01; 191:* its daily relief is
  removed and returns later as a special power; no hook is kept for it). Humanist: Dream, flat relief ×m (replacing an older per-rank factor), costs
  as before. Rationalist: Theorize, a new command spending science for flat relief ×m (its
  relief a free variable by Matt's 130 ruling; *Matt, 2026-12-01; 191:* Dream is a big
  effect on few processor steps, Theorize a small one spread over many, so a Rationalist
  needs many processors on it; a baseline only, the three tools balanced against each
  other in Act 2), its unlock beside Daydreaming's. *Default (129):* Theorize's unlock is the research Thought Experiments
  (Self-Maintenance, shown and revealed with Daydreaming and listed right after it).
- **Only Fund moves ideology (Matt, 2026-12-04; 242, replacing 129's axis nudges).** Using an
  axis's boredom tool (a Dome purchase, a Dream or Theorize run) no longer nudges its score;
  only Fund commands move ideology (another axis's Fund still takes from it). A nudge back
  would be a talent.
- **Refunds (2026-11-27; 129).** Each building type tracks its average price paid; selling a
  bought copy refunds half of it (Matt: share 0.5, every resource), not of today's price, so
  rank swings can't be farmed. Land is refunded as before; free copies refund nothing. Not
  shown in the UI.
- **Major ranks (2026-11-21).** Ideology rank 5 is a major rank (probably 10, 15 and 20 too)
  bringing a discrete major change; the ranks between raise the modifier. Nationalist's
  major effect is empty, open for Matt (162: burst cancellation removed, never approved).
