# The generalist's Insight, ATLAS and calendar

How the generalist ([generalist.md](generalist.md)) makes Insight, what it reckons one is worth and
which of ATLAS's actions it pays for (601). The code: `agents/generalist/insight.rs`. Numbers are
strategy, not rules; the knobs `insight_procs` and `appease`: [rulings/sim-knobs.md](rulings/sim-knobs.md),
[rulings/sim-knobs-act2.md](rulings/sim-knobs-act2.md). The reads behind them:
[601's write-up](../experiments/results/601_sim_players_insight_and_final_rules/README.md); the newest full read of the
players: [659's](../experiments/results/659_sim_players_plan_timelines/README.md).

**Processors on Introspect** (`introspect_seats`; Matt's counts: skilled 2 to 3, medium 1 to 2, casual
no more than medium). Once Introspect is open the tier keeps one fewer than its most (`insight_procs`: skilled 3, medium
2, casual 1; an `insight` timeline 6; at least one), and the last as well while a step of it, at an Insight's worth below and less its
energy, earns more than a step of the credit command. They come after main's one and Fund's seats and before Dream's, the market's and the
grid's, and run on the boredom tool's tab: `introspect 3 days, dream 2 days` on five processors is three on Introspect and two on
Dream a day on average. None while the run is too poor to launch or the target waits on energy.

**What an Insight is worth** (`insight_worth`), in credits: what the next talent point returns, spread over
the Insight that point asks. A point returns 6% (`POINT_RETURNS`) of what the timeline earns a day, over the days it still
plays and, for the share of Insight a new timeline starts with, the days the next timeline plays (gaps out). The last
timeline's pace counts, if more. So an Insight is worth most early in a timeline and least once the next point is dear. The 6% is between what
points were read to return: 3 to 4% of credits a point for casual and medium, 9% for skilled, between about 6 points and 10
(careers with points at a fifth of their price). Read again after 635's stronger talents: 3% cost skilled 16 and 26 fleet in timelines 2 and 3,
12% read level to 11 worse, and medium hardly moved (657).

It is the one price of an Insight wherever the player weighs one: the last Introspect seat, a project's Insight reward, so whether
Artificial Cognition is built again after timeline 1 ([generalist-projects.md](generalist-projects.md)), and ATLAS's price.

**ATLAS** (`weigh_atlas`; Matt, Dec 30): medium and skilled pay only for an action that would cost more than its price;
casual never pays. At each look the next action is weighed: all new Insight goes to him while paying in full would save
more than his price, else none, and none on the eve of its landing, when the player looks again. What an action would cost is its size, falling evenly to nothing over its days, over the days this run
still plays under it (a retirement's gap outlasts any effect), on:

- the Land tax: the credits the run earns a day (its average, or what came in since the last look if more, at most twice it);
- Grid disruption: the energy its buildings make, at 2 credits;
- Lunar fracking: the regolith they dig, at the price a good it makes is counted at.

Energy or regolith that a full store already throws away costs nothing to lose. His price is the Insight he asks for the action at an
Insight's worth. An action worth paying for may land before enough new Insight is made: what he was given counts in proportion.
`hh-sim timelines` prints each kind's actions paid and not, with the estimate against the price
([simulator-measuring.md](simulator-measuring.md)).

**The calendar** (`Calendar`): the days this timeline has run, those left to the arrival and those it lasts, gaps in. It counts from the
timeline's first day, not from 2100 (a timeline starts in 2120). Whatever reads a pace over the timeline uses it: whether a ship can be
paid for by the arrival (`ship_reach`), Earth Tech directed a day (`fringe_years`), the days a project still returns over, and the
`want_year` arm.
