# Rulings: adversaries

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) in 306. The Adversaries view and tracker are
[ui-adversaries.md](ui-adversaries.md)'s; the rules, [rules/attention.md](../rules/attention.md).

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
  lands. **Balance rule:** a player who ignores an adversary still does okay, not great;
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
  priced like that group's cheaper items. It shows each met adversary's next action and target
  beside the countdown; for speculators, the good leading the burst draw so far (it may change
  before the burst). Programs can read it once Process Telemetry is bought (new readings).
  *Default (306):* it opens on either `speculators_arrive` or `atlas_arrives` this run.
- **ATLAS (Matt, Dec 9; 306).** A rival mining AI driven purely to maximize returns. He has
  judged you a rival big enough to get in the way of his plans, so he acts first.
  - *First met in a career:* a full-screen story card in his own cold, transactional
    voice (Matt's text and art since 314); since 307 it shows at his first notice,
    his first action a full countdown later.
  - **Notice (Matt, Dec 9; 307, replacing land bought):** he shows up only at epic land,
    when the whole world takes note of you specifically (many miners do well; he notices only
    you). A fixed amount of land owned, X (`atlas_notice_land`, shown to the player): he first
    notices you the first time in a timeline you own more than X, set near what a strong
    player owns about three quarters through the second-to-last run of timeline 4 or later.
    No entity count: the left panel shows his countdown.
  - **Strength (Matt, Dec 9; 307):** follows how far your land owned is past X, in some
    proportional way; no Attention decay like the speculators'. Once noticed he stays noticed
    for the timeline (resets at a fall), but is weak until your land nears X again (land
    resets each run). Ignoring him should hurt; paying him off should clearly be worth it.
    *Bars (307's prompt):* over timelines after he first notices, the generalist ignoring him
    loses 15-25% of the fleet strength it directly makes against ATLAS inert; paying, within
    about 5% of inert, beating ignoring by more than the Insight it costs; Matt's goal wins if
    these numbers conflict with it.
  - *Actions*, never the same one twice in a row; effects stack. Land rush: the land price
    rises by a multiple of the player's last purchase price set by Attention, the extra fading.
    Grid disruption: a daily energy drain sized by Attention, fading. Lunar fracking: disables
    copies of one building type (Regolith Excavator, Ice Extractor, Refinery, Solar Panel or
    Launch Pad), a share set by Attention, for a while. Sizes and fades: `configs/`.
  - *Tuning (307):* X is the skilled player's (the generalist's) median land at that point;
    his effects linger across runs; the ask stays under in-run Insight income; paying a
    little over the ask holds him off entirely. Each choice and its read:
    [307's write-up](../../experiments/results/307_atlas_notice/README.md).
  - *Appeasement:* he asks for Insight each day, the ask shown and growing with his strength.
    A daily rate, set like project funding (UI slider and a program verb), sends it from new
    Insight before it reaches the stock; it defaults to the current ask. Its shape stands
    (307): from new Insight, the account, paying part counts, overpaying helps more; fitted to
    the land driver as calm (below). Holding him down should cost real Insight (talent
    points).
  - *Neutralizing him for good* is Act 3+: nothing for it now.
  - **He acts whether or not Insight is open (Matt, Dec 9; amendment #10402).** ATLAS acts on
    his own schedule whether or not Insight is open. Until it is (the Artificial Cognition
    project's first build opens Introspect), his appeasement control shows the requirement in
    place of the rate ("Complete Artificial Cognition to share Insight with ATLAS").
  - *The generalist* learns to set the rate: it pays a little over the ask, enough for the
    most calm ([generalist.md](../generalist.md)).
  - *Defaults (307):* land owned is the free land plus the land under paid copies; strength
    = `attention_scale × max(0, land − wake_share × X) / X` (× the talents' growth factor),
    so he wakes before X (**Matt, Dec 15; 377:** `wake_share` 50%, the land that draws him
    once he has noticed half the land where he notices; was 60%); his Attention is his strength less the calm, no decay;
    his card shows once he is met (the first notice in a career, career flag `atlas_met`) and
    his countdown starts at each timeline's notice, his first action after a full countdown
    (306's next-day action left a payer no time to pay); the ask is
    `ask_per_attention ×` his strength (before calm); an account that settles sets the calm,
    `min(calm_max, calm_per_ask × paid / asked)`, held until the next settles; Land rush's
    size is `last price × Attention × land_rush_per_attention`; Grid disruption drains a share
    of each day's energy output, every energy source's (Matt, Dec 15; 377: was Solar Panels'
    alone) (`per_attention × Attention`, the shares stacking to a cap)
    and Lunar fracking holds off a share of the target's running copies (rounded up, capped),
    so his actions bite a small and a large economy alike and partial calm is partial harm
    (absolute sizes made a part payer lose the whole grid, then the Insight that paid him;
    fracking's rounding up still takes one copy from a part payer);
    Insight pays only once he has noticed the player this timeline. *Defaults (306), still standing:* Land rush's price is
    the last land price paid in Act 2 this timeline (before any, the current price before his
    extra); Lunar fracking's target is drawn by config weight among
    the listed types the player owns (all of them when none), held off while the player's own
    switch setting stands; Grid disruption takes
    up to the energy there after Solar Panels produce, before programs and upkeep (no unmet
    demand counted); the rate is the career's (kept through retirements, back to following the
    ask at a fall), capped at a multiple of the ask; the days settle as an account, closed
    once paid up (the rates summed) or after `atlas_backlog_days` (programs make Insight in
    lumps, not daily, so lumps pay the days since it opened); a fall clears everything of his
    but the met flag (the card once a career).
  - *306's open question* (paying on a day with no land bought bought nothing) is gone with
    the land-bought driver: the ask follows his strength, so every day paid buys calm (307).
