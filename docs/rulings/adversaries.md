# Rulings: adversaries

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) in 306. The Adversaries view and tracker are
[ui.md](ui.md)'s; the rules, [rules/attention.md](../rules/attention.md).

- **Adversaries and their Attention (Matt, 2026-11-28; 155; candidate, design doc's
  Adversaries tab, *Entities*).** The speculators are a count of concrete entities; zero is
  the goal. ATLAS has no entity count (Matt, Dec 9): his own state, his countdown shown in its
  place. **The adversary value is called Attention everywhere (Matt, 2026-12-05; 264)**: code,
  state, view, params, content, UI and docs, never "pressure". It is the notice your success
  draws (credits draw speculators, land claimed in Act 2 draws ATLAS), hidden from the
  tracker: for the speculators it sets the odds of a new one arriving (the formula sets the
  odds, not the outcome). Speculators act and stack (effects add; tiers are count thresholds).
  Counters remove them (Disrupt Speculators drives out one speculator), and they drift away on
  their own as Attention falls, in place of a decay number. Open: arrival odds and drift as
  functions of Attention, per-entity effect sizes, count tiers. *Defaults (155):* Attention
  decays proportionally; the n-th speculator's mark is first × step^(n−1); a burst scales
  linearly with the count. All placeholders.
- **Speculators scale with the economy and splash (Matt, 2026-11-28; 162).** Manageable at
  typical early year-counts, critical late in a long run if ignored. Attention rises with
  credits earned, not cargo. A plain count, "Speculators: N" everywhere (no "funds"), a pool
  per market; "Speculators" is the noun for the count and the pool's units alike (Matt, 165).
  A burst adds its full size to its target and `size × splash_scale(count) × u` to each other
  good (`u` per good), so the chart moves unpredictably; the scale is minor at 1, major when
  many pile up. Engines drain a flat amount from every pool a day; the counters work on
  splashed pools unchanged. No Nationalist burst cancellation (never approved).
- **Adversaries by act (Matt, Dec 6; 273).** Adversaries stay light in Act 2 and are a real
  threat from Act 3.
- **Every adversary acts on a countdown (Matt, Dec 9; 306; design doc's Adversaries tab).**
  For every adversary, speculators included: it acts on a countdown that is always shown.
  Higher Attention shortens the gap between its actions and slows how fast each action's
  effect fades, each up to a cap (params). What it does next is rolled when its last action
  lands. **Balance rule:** a player who ignores an adversary still does okay, not great;
  beating it takes work, and beating it at least partly always pays. What an adversary demands
  always grows with its Attention. The speculators move onto this timing rule; Act 1 is a
  tutorial with no balance target, so their numbers may change freely, each change recorded. *Defaults (306):* the countdown runs in countdown days at `speed =
  min(gap_cap, 1 + Attention / gap_attention)` a day, its length rolled at the last action
  (shown as days at today's speed); effects fade `slow = min(fade_cap, 1 + Attention /
  fade_attention)` times more slowly (the speculators' effect is their pools); the speculators
  keep their count (arrivals, drifts, Disrupt) and a burst still needs one present. Act 1's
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
  - *First action in a career:* a full-screen story card in his own cold, transactional
    voice (draft text; Matt does text and art later), then the action lands.
  - *Attention* from land bought (each Buy Land, by hand or program), from Act 2
    (`swarm_revealed`), as the rivals' before. No entity count: the left panel shows his
    countdown. Attention resets at a fall.
  - *Actions*, never the same one twice in a row; effects stack. Land rush: the land price
    rises by the player's last purchase price, the extra fading by 50% a year (placeholder).
    Grid disruption: a daily energy drain sized by Attention, fading by 80% a year
    (placeholder). Lunar fracking: disables copies of one building type (Regolith Excavator,
    Ice Extractor, Refinery, Solar Panel or Launch Pad), up to a number set by Attention, for a
    while.
  - *Appeasement:* he asks for Insight each day, the ask shown and growing with Attention. A
    daily rate, set like project funding (UI slider and a program verb), sends it from new
    Insight before it reaches the stock; it defaults to the current ask. Paying the ask holds
    his Attention still that day; paying part holds back that share of the day's rise; paying
    more lowers it. Holding him down should cost real Insight (talent points) but be how a
    player keeps buying land at high rates.
  - *Neutralizing him for good* is Act 3+: nothing for it now.
  - **He acts whether or not Insight is open (Matt, Dec 9; amendment #10402).** ATLAS acts on
    his own schedule whether or not Insight is open. Until it is (the Artificial Cognition
    project's first build opens Introspect), his appeasement control shows the requirement in
    place of the rate ("Complete Artificial Cognition to share Insight with ATLAS").
  - *The generalist* learns to set the rate: pay the ask, and more while it is buying much
    land ([generalist.md](../generalist.md)).
  - *Defaults (306):* his countdown and card show once he is met (his countdown first ran
    out, career flag `atlas_met`), and his first action lands the day after the card; his
    Attention rises only from land (no daily growth of his own) and decays by a small fraction
    a day; Land rush's size is the last land price paid in Act 2 this timeline (before any, the
    current price before his extra); Lunar fracking's target is drawn by config weight among
    the listed types the player owns (all of them when none), its copies `floor(base + per ×
    Attention)`, held off while the player's own switch setting stands; Grid disruption takes
    up to the energy there after Solar Panels produce, before programs and upkeep (no unmet
    demand counted); the rate is the career's (kept through retirements, back to following the
    ask at a fall), capped at a multiple of the ask; Insight pays only once he is met; the days
    settle as an account, closed once paid up (the rates summed) or after `atlas_backlog_days`
    (programs make Insight in lumps, not daily, so lumps pay the days since it opened):
    share of its rise held = min(1, paid / its asks summed), each Insight past them takes
    `lower_per_insight` off; a fall clears everything of his but the met flag (the card once a
    career).
  - *Open (for Matt):* on a day with no land bought, paying the ask buys nothing (nothing rose
    to hold back), so the default rate spends Insight for nothing on quiet days.
