# The oracle

The ladder's ceiling (`crates/hh-sim/src/agents/oracle/`): the program author steered by
rollouts on copies of the game. The other players and the rules every player follows:
[agents.md](agents.md); its spec's cost: [experiments.md](experiments.md#costs).

`score.rs` (profiles, rollouts, the score), `strategy.rs` (the strategy table, tactics),
`retire.rs` (the retirement rule), `mod.rs` (knobs, each look). Its spec is
`experiments/ceiling.json` (beside the author), not the ladder: its careers take minutes.

The reasonable upper bound on a dedicated human, not an optimum: no per-tick search, no speed
model. The author plays every look (looking at most every `max_gap`); the oracle sets its
**goals** (`author::Directives`, each field's doc says what it changes): a building to save
for, research first, a project pushed, an axis funded, Dream held against boredom
(`sustain`), all research, the market program, diversified pads, hoarding, and the main
program run last (`main_last`). It chooses them by **rollouts**: the
author, cloned, plays a copy of the game under the goals, and the score picks. The real game
looks exactly when the author would (plans fall due at its next look) and rollouts look as
often, so a rollout of the current goals is what will happen.

- **Strategy** (without a plan: `ceiling.json`'s oracle and `axes --fixed`; each run's start,
  every `replan` ticks, so an uncommitted oracle may start Friends in High Places' campaign up
  to `replan` days late; a committed one also re-chooses at once
  when Friends in High Places starts or ends and when its campaign's project completes): standing bundles, a fixed table
  (`strategies`, its rows documented there; `strategy=k` pins row k): the author's own,
  *trade* variants, trade + sustain, research or Foundation Grant, and trade + each axis
  funded. Each is played `long` ticks through retirements. The quests profile, while 1.5 Friends in High Places is
  under way, tries one campaign per axis (`campaign`: trade, Dream held, the axis funded, then
  its rank-5 project) and keeps the best.
- **On a plan** (`plan=<name>`, Matt's ruling 2026-11-28; the skilled tier until 191,
  when the planner under the author took it): no fixed table and no tactics. At each phase
  switch of the plan (`agents/plan.rs`) and every `replan` ticks it plays the plan beside
  one change each to the current phase (`strategy::plan_options`: a lab more or fewer, each
  visible research first, the side-by-side projects reversed, the bank off, the funding
  reserve) for `long` ticks and keeps the best; a rollout scores as below, plus 1,000,000
  for each of Blueprint Archive and Lunar Cartography it finishes in run 1. A kept change
  stays in its plan for the rest of the career, later runs included. While an act capstone
  is open (180) it makes no more changes: its horizon can't see a run-3 build-out pay. A
  phase's `hold` also stops the prestige retirement. The same plan without rollouts is the cheaper
  skilled proxy (`author:plan=skilled`, [agents.md](agents.md) *Plans*).
- **Committed** (`commit=k`, 130; 1 Nationalist, 2 Humanist, 3 Rationalist, the author's
  knob too; `hh-sim axes` plays them on the axis's plan, 148, whose `axis` sets the same
  commitment and whose phases replace the 131 rule below): without a plan, every strategy
  carries `Directives::commit` (only the axis's boredom tool:
  Dream, Theorize, or Recreation Domes bought from half the cap; its tool's research, and
  Basic/Advanced Blueprints then Geopolitical Intelligence, first, with no science to
  projects while those wait; its tagged buildings
  scored ×3/2), rows funding another axis are skipped, and while Friends in High Places is under way its
  campaign is the only strategy. For the projects Friends in High Places' start opens (131): while 1.4
  Supply Line is under way, two Research Labs come first and it buys nothing else
  until its credits and regolith, after the purchase, cover Blueprint Archive's and Lunar
  Cartography's unpaid costs (the bank, at most each resource's cap); once open, both are
  funded side by side at the caps (credits: all on hand), run-1 science to them first.
  Fund's processors are seated before the tool's, so a long run's growing tool count never
  takes them.
  Retirement: while Friends in High Places is under way neither the prestige rule nor a stale run retires
  it (boredom ends each run); otherwise as below ([simulator.md](simulator.md), `axes`). Rollouts keep their foresight (130's choice: reseeding
  rollouts' streams would not hide the run's already-scheduled bursts, so not cheap).
- **Tactics** (every `every` ticks, and once its target is bought): one change each to the
  target (every unlocked building), the research (once the strategy's is done), the project
  (when the strategy names none) or hoarding (from `hoard_at` credits on hand); all screened
  over a third of `horizon`, the best `width` over all of it, the two best together. A change
  must beat keeping the goals by `margin` per mille.
- **Score**, in credits (`score.rs`): credits earned, the run's closing income over the days
  it has left (at most `tail`), and the profile's weights on what the career keeps, on each
  open milestone met (4,000 plus `early` 100 a tick sooner) and on its progress squared
  (`progress.rs`). Credits weighs credits alone.
- **Retirement** (`retire.rs`), tried every 100 ticks from day `min_run`: it plays the run out
  on a copy and retires once the run's average credits a day is the best it will see. Never
  before `min_run` (a retirement re-rolls the markets, which a peeking player farms);
  `first_margin` loosens the first one in a profile that scores milestones.

It plays about 70 ticks a second on one thread (137, 54 before its fixes: a committed skilled
career of ~2,800 ticks in ~39 s; a rollout ~60 ms; the older "30" was for other careers and
content), and a grid's idle threads play its rollouts
(docs/simulator.md, `axes`). Its time is rollouts: views ~60%, ticks ~30% (137's profile). Results and what blocks each milestone:
[experiments/results/011_oracle_planner/](../experiments/results/011_oracle_planner/README.md).
