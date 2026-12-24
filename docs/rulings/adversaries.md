# Rulings: adversaries

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) in 306. The Adversaries view and tracker are
[ui-adversaries.md](ui-adversaries.md)'s; the rules, [rules/attention.md](../rules/attention.md).

- **Fewer and more formidable (Matt, Dec 23; 477; every adversary).** "Adversaries are a complex
  entity to understand, so we are erring on the side of fewer, more potent/formidable
  adversaries."
- **Adversaries and their Attention (Matt, 2026-11-28; 155; candidate, design doc's
  Adversaries tab, *Entities*).** The speculators are a count of concrete entities; zero is
  the goal. ATLAS has no entity count (Matt, Dec 9): his own state, his countdown shown in its
  place. **The adversary value is called Attention everywhere (Matt, 2026-12-05; 264)**: code,
  state, view, params, content, UI and docs, never "pressure". It is the notice your success
  draws (credits draw speculators, land owned past his mark in Act 2 draws ATLAS), hidden from the
  tracker: for the speculators it sets the odds of a new one arriving (the formula sets the
  odds, not the outcome). Speculators act and stack (effects add; tiers are count thresholds).
  They drift away on their own as Attention falls, in place of a decay number (310: no
  counter removes one; Disrupt Speculators is gone). Open: arrival odds and drift as
  functions of Attention, per-entity effect sizes, count tiers. *Defaults (155):* Attention
  decays proportionally; a burst scales linearly with the count. All placeholders. (310:
  the n-th speculator's mark is first × n^power, below.)
- **Speculators scale with the economy and splash (Matt, 2026-11-28; 162).** Manageable at
  typical early year-counts, critical late in a long run if ignored. Attention rises with
  credits earned, not cargo. A plain count, "Speculators: N" everywhere (no "funds"), a pool
  per market; "Speculators" is the noun for the count and the pool's units alike (Matt, 165).
  A burst adds its full size to its target and `size × splash_scale(count) × u` to each other
  good (`u` per good), so the chart moves unpredictably; the scale is minor at 1, major when
  many pile up. Engines drain a flat amount from every pool a day; the counters work on
  splashed pools unchanged. No Nationalist burst cancellation (never approved).
- **Speculators in Act 2 (Matt, Dec 9; 310).** Speculators stay a real, scaling problem in
  Act 2 that counters help with but never solve, and launches stay the main income. They stay
  drawn by all credits earned (met early). **Disrupt Speculators is removed**; Speculator
  Analysis instead softens how much speculators weaken Promote, and Speculator Dossier opens
  with it. **Promote is weaker while speculators are present:** it wins back less of what they
  take, the more of them are here. **Arbitrage Engines stay linear** (each worth the same);
  speculators scale with credits fast enough that holding them takes ever more engines. No
  trivial solve; calibrated on the Act 2 generalist only (Act 1 is a tutorial). *Bars (310's
  prompt),* the generalist on fresh seeds in four arms (no counters, engines only, Promote
  only, both), timelines to each seed's first win: engines and Promote each pay back clearly
  more than they cost; no arm keeps speculator losses near zero; launches stay the largest
  income in every arm. Matt's goal wins if the numbers conflict. *Defaults (310):* the n-th
  mark is `first × n^power` (1.5); Promote's term × `1 / (1 + weakening × count)` (0.15),
  Speculator Analysis halving the weakening, the pool dampening (×0.9) unchanged; losses are the credits speculators took from launches over
  launch credits ("near zero": under 5%); "pay back clearly": an arm's credits gain over no
  counters, paired by seed and timeline, at least 1.5× the counter's cost outside its SE. The read and each
  choice: [310's write-up](../../experiments/results/310_speculator_balance/README.md).
- **Adversaries by act (Matt, Dec 6; 273).** Adversaries stay light in Act 2 and are a real
  threat from Act 3. ATLAS at epic land is the exception (Matt, Dec 9; 307): ignoring him then
  is genuinely painful.
- **Every adversary acts on a countdown (Matt, Dec 9; 306; design doc's Adversaries tab).**
  For every adversary, speculators included: it acts on a countdown that is always shown
  while it runs (377: ATLAS's card shows no line before his starts).
  Higher Attention shortens the gap between its actions and slows how fast each action's
  effect fades, each up to a cap (params). What it does next is rolled when its last action
  lands. ATLAS is the exception on all of that but the countdown shown: his cycle is fixed
  (Matt, Dec 23; 477, below). **Balance rule:** a player who ignores an adversary still does okay, not great;
  beating it takes work, and beating it at least partly always pays (its read:
  [experiments-costs.md](../experiments-costs.md), *An adversary's cost*). What an adversary demands
  always grows with its Attention. The speculators move onto this timing rule; Act 1 is a
  tutorial with no balance target, so their numbers may change freely, each change recorded. *Defaults (306):* the countdown runs in countdown days at `speed =
  min(gap_cap, 1 + Attention / gap_attention)` a day, its length rolled at the last action
  (shown as days at today's speed); effects fade `slow = min(fade_cap, 1 + Attention /
  fade_attention)` times more slowly (the speculators' effect is their pools); the speculators
  keep their count (arrivals, drifts) and a burst still needs one present. Act 1's
  speculator numbers (306): the burst gap's old roll is the countdown's length; new
  `speculator_gap_attention` and `speculator_fade_attention` 5000, both caps 2.
- **Threat Forecasting (Matt, Dec 9; 306).** Research bought each run (a run's research, not
  kept), opened when the first adversary is met (beside the Market Analysis group's reveal),
  priced like that group's cheaper items. It shows each met adversary's next action
  beside the countdown; for speculators, the good leading the burst draw so far (it may change
  before the burst). Programs can read it once Conditional Logic is owned (452).
  *Default (306):* it opens on either `speculators_arrive` or `atlas_arrives` this run.
- **ATLAS (Matt, Dec 9, 306; his cycle and price, Matt, Dec 23, 477).** A rival mining AI driven
  purely to maximize returns. He has judged you a rival big enough to get in the way of his
  plans, so he acts first. He is to be predictable, readable and formidable, and paying him
  consistently should be a real cost.
  - *First met in a career:* a full-screen story card in his own cold, transactional
    voice (Matt's text and art since 314), at his first notice.
  - **Notice (Matt, Dec 9; 307):** he shows up only at epic land, when the whole world takes
    note of you specifically (many miners do well; he notices only you): the first time in a
    timeline you own more than a fixed amount (`atlas_notice_land`, 120, shown to the player).
    He stays noticed for the timeline. No entity count: the left panel shows his countdown.
  - **A fixed cycle (Matt, Dec 23; 477):** Land rush, then Grid disruption, then Lunar fracking,
    then round again, with no randomness, one action every six months. More land never changes
    how often he acts. The cycle starts at his notice, Land rush landing a full interval later,
    and runs on through retirements and their gaps by the calendar, never shifting. A fall
    clears it.
  - **Fixed when announced (Matt, Dec 23; 477):** as each action lands (and at the notice) the
    next one's price, peak and duration are set from the land owned then, and stay fixed until it
    lands; land bought later counts from the one after. In a retirement gap there is no land.
    His strength runs evenly from 0 at 90 land to 1 at 300 (the talents' growth factor
    applies). Announced under 90 land, an action has no price and no effect: his turn passes.
  - **Effects (Matt, Dec 23; 477):** a peak on the landing day, falling evenly to 0 over its
    duration; one effect a type, two types may overlap. Land rush is a plain percentage on the
    land price; Grid disruption takes a share of every energy source's output (Matt, Dec 15;
    377); Lunar fracking cuts regolith production, bought regolith untouched. *Matt's numbers:*
    1 Insight a day at 90 land and 8 at 300; the other sizes and the durations are
    placeholders ([rules/atlas.md](../rules/atlas.md)).
  - **Paying him (Matt, Dec 23; 477):** the player sets the share of new Insight that goes to
    him, 100% unless changed, paid before the stock and never from it, until the price is met;
    then all new Insight is the player's until he names the next price. The setting doesn't
    move. Paid in full, the action is 90% weaker, and a part counts in proportion. Paying
    shortens nothing, there is no overpaying, and it can be caught up any time before he acts.
    The setting is the career's; a fall returns it to 100%.
  - **He acts whether or not Insight is open (Matt, Dec 9; amendment #10402).** Until it is (the
    Artificial Cognition project's first build opens Introspect), his appeasement control shows
    the requirement in its place ("Complete Artificial Cognition to share Insight with ATLAS").
  - *Neutralizing him for good* is Act 3+: nothing for it now.
  - *The generalist* and every written set pay him 100% unless a knob or line says otherwise
    (Matt, Dec 23; 477).
  - *Defaults (477):* six months are 183 days, 4 and 9 months 122 and 274; land owned is the free
    land plus the land under paid copies (307); he acts before the landing day's Insight is
    made; Grid disruption takes up to the energy there after the upkeep-free buildings produce,
    before programs and upkeep (306); his Attention is his strength at today's land, so Low
    profile does nothing to him; the `atlas ask` reading is the Insight he still wants before his
    next action.
