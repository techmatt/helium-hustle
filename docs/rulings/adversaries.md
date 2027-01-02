# Rulings: adversaries

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) in 306. The Adversaries view and tracker are
[ui-adversaries.md](ui-adversaries.md)'s; the rules, [rules/speculators.md](../rules/speculators.md),
[rules/demand.md](../rules/demand.md) and [rules/atlas.md](../rules/atlas.md).

- **Fewer and more formidable (Matt, Dec 23; 477; every adversary).** "Adversaries are a complex
  entity to understand, so we are erring on the side of fewer, more potent/formidable
  adversaries."
- **Speculators and demand are one mechanic (Matt, Dec 23; 483).** Something simple to understand
  that a one-good seller can't ignore, without being unimaginably punishing. It replaces Attention
  (155, 264), the speculator count, its marks, bursts and splash (162, 310), Promote as a counter
  (191) and the speculators' part of 306's timing.
  - **One kind of speculator:** a crowd on each good's market. No count of speculators present, no
    arrivals, departures or marks. "Speculators" is the only noun for them.
  - **No Attention anywhere,** for either adversary. What ATLAS's card called Attention is his
    **Strength**, read from land, in code, view, UI and help.
  - **Waves on a fixed countdown,** with no randomness and no speed-up. A wave's size follows the
    credits earned this run over the days behind it (every credit that is earned: no grants,
    refunds or the Selene stipend); no growth a wave beyond that. One too small doesn't land.
  - **The first wave waits for the third launch (Matt, Dec 31; 627).** Until a career has met the speculators,
    none lands before its third launch (any launch, in any run; *default:* a fall starts the count over). *Why:* waves follow credits earned, so a player selling
    cloud compute met them before launching anything, while their popup says they trade ahead of your launches.
    An explicit exception, for the first meeting alone; Market Analysis opening later with it is intended.
  - **Where they go:** 80% (Matt, Dec 27; 525; was 60%) by each good's share of launch pay since the
    last wave, the rest evenly over every good; all evenly with no launches.
  - **They leave** by a small share a day, always. Each working Arbitrage Engine removes a fixed
    number a day from every good's crowd, each worth the same.
  - **One demand level a good:** a launch lowers it, a Promote closes part of its gap to the maximum,
    and it drifts back to the middle. Demand is the level × the
    market swing, divided by the crowd. Goods don't affect one another.
  - **Each run starts fresh:** the level at rest, no crowds, no credits counted.
  - **What hangs off it:** the Vigilance talent and Patriotic Cover make waves smaller, the
    Serenity one has ATLAS ask for less Insight, and none weakens ATLAS. Speculator Analysis makes engines remove more, Speculator Dossier
    spaces waves further apart, Threat Forecasting shows the next wave and its split.
  - *Defaults (483):* demand moves at once after each launch and each Promote, so launches of a good
    on one day pay less each; the reading `wave target <good>` replaces `burst target`; the
    Broadcast Tower's nudge is a flat rise in every level each day, never lifting one past 1; a Speculator
    Dossier finished mid-countdown doesn't move the wave already coming; the talents' ids keep the
    word `attention` (a talent setup names them), which no player sees.
- **Promote lifts demand, only engines remove speculators (Matt, Dec 24; 485).** *Why:* a Promote that
  removed a speculator let a one-good seller aim every Promote at the only crowd that matters, so
  selling several goods was barely rewarded, and engines were cheap for what they did. Each tool gets
  one job: **Promote answers your own launches, Arbitrage Engines answer speculators.** Selling
  several goods should clearly pay.
  - *Matt's numbers:* a Promote removes none; a wave is one speculator per 600 credits of the past 2
    years, in step with credits, no baseline or cap; each working engine removes 0.15 a day (525
    below; was 0.5) from every good's crowd, 25% more with Speculator Analysis, its cost and upkeep as they were.
  - *The one exception:* a Rhetoric talent has each Promote remove 0.2 from its good. What raises a
    Promote's lift (Market Cornering, the Broadcast Tower's add-on) never raises that.
  - *What engines and Promotes keep of launch pay,* by pads and goods, as measured:
    [485's write-up](../../experiments/results/485_promote_engines_split/README.md), at its numbers (before 525);
    `hh-sim market` reads it at today's.
  - *Kept from 483's bars:* ten pads of a good need about five times two pads' Promotes to hold one
    demand level.
  - *Default (485):* the speculators' card lists Promote among its counters only while the talent is
    held, with what each removes.
- **Promote is worth doing in Act 2, never a must (Matt, Dec 30; 586).** Each closes 1.5% of the gap (was
  1%) to a ceiling of 125% (was 100%), the demand cap with it, for 2 credits and 1 energy (was 3 and 2);
  Trade Promotion costs 1,000 science (was 1,500). *Why:* milder than
  [576's read](../../experiments/results/576_promote_balance_read/README.md) recommended (2%, 500 science): close to neutral is fine in
  Act 2, because Act 3 and later need room to scale. The two together are accepted unread. Only
  Promote takes a level past 100%; the level a good drifts back to doesn't rise. *(default, 586)* The
  market swing still multiplies the level up to the same cap, so demand itself can touch 100% on a
  high swing at any level near it.
- **Stronger speculators (Matt, Dec 27; 525).** Waves every 45 days (was 90), 80% of each by launch pay (was
  60%), and an engine removes 0.15 a day (was 0.5). *Why:* a loose first run of timeline 4 (two Helium-3
  pads, two engines, no Promote) earned 97.9K credits, so few projects stayed worth saving for. Selling
  several goods should pay clearly more, and two engines should reduce the speculators without wiping them out.
  One speculator per 600 credits stays (twice the waves is already twice the speculators), as do the engine's
  cost and its 2 energy upkeep (Matt may raise the upkeep later). A casual player losing more of timelines
  2 to 4 is accepted.
- **Small crowds go, and the market gates (Matt, Dec 28; 548).** A crowd under 1 becomes 0, judged in
  the morning when the crowds thin; the split stays, though a small wave's even share can be under 1. Market
  Awareness costs 250 science, since it opens the potent Arbitrage Engines. Market Cornering
  Analysis opens with Trade Promotion: it only strengthens Promote.
- **Speculators in Act 2 (Matt, Dec 9; 310).** Speculators stay a real, scaling problem in
  Act 2 that counters help with but never solve, and launches stay a main income. They follow
  all credits earned (met early), so a richer run needs more engines. Disrupt Speculators is
  removed. No trivial solve; Act 1 is a tutorial, not a balance target.
- **Adversaries by act (Matt, Dec 6; 273).** Adversaries stay light in Act 2 and are a real
  threat from Act 3. ATLAS at epic land is the exception (Matt, Dec 9; 307): ignoring him then
  is genuinely painful.
- **Every adversary but CIPHER (Matt, Jan 1; 666: [cipher.md](cipher.md), a constant hold no player can ignore) acts on a
  countdown (Matt, Dec 9; 306; design doc's Adversaries tab).**
  For every adversary, speculators included: it acts on a countdown that is always shown
  while it runs (377: ATLAS's card shows no line before his starts). Both countdowns are fixed:
  nothing the player does speeds one up and nothing is rolled (Matt, Dec 23; 477 for ATLAS, 483 for
  the speculators). **Balance rule** (not CIPHER's): a player who ignores an adversary still does okay, not great;
  beating it takes work, and beating it at least partly always pays (its read:
  [experiments-costs-careers.md](../experiments-costs-careers.md), *An adversary's cost*). What an adversary does
  grows with your success: credits for the speculators, land for ATLAS. Act 1 is a
  tutorial with no balance target, so its numbers may change freely, each change recorded.
- **Threat Forecasting (Matt, Dec 9; 306).** Research bought each run (a run's research, kept
  only by side quest 2.f Early Warning; Matt, Dec 26; 501), opened when the first adversary is met (beside the Market Analysis group's reveal),
  priced like that group's cheaper items. It shows each met adversary's next action
  beside the countdown; for speculators, the next wave's size as it stands today and its split
  across the goods (Matt, Dec 23; 483; it may change before the wave). Programs can read it once Conditional Logic is owned (452).
  *Default (306):* it opens on either `speculators_arrive` or `atlas_arrives` this run.
- **ATLAS (Matt, Dec 9, 306; his cycle and price, Matt, Dec 23, 477; his tax and his share, Matt, Dec 30, 594).** A rival mining AI driven
  purely to maximize returns. He has judged you a rival big enough to get in the way of his
  plans, so he acts first. He is to be predictable, readable and formidable, and paying him
  consistently should be a real cost.
  - *First met in a career:* a full-screen scene about him, told by HELIOS
    (Matt's text and art since 314), at his first notice, then his card
    ([system-cards.md](system-cards.md), *A card for each new system*).
  - **Notice (Matt, Dec 9; 307):** he shows up only at epic land, when the whole world takes
    note of you specifically (many miners do well; he notices only you): the first time in a
    timeline you own more than a fixed amount (`atlas_notice_land`, 120, shown to the player).
    He stays noticed for the timeline. No entity count: the left panel shows his countdown.
  - **A fixed cycle (Matt, Dec 23; 477):** Land tax, then Grid disruption, then Lunar fracking,
    then round again, with no randomness, one action every six months. More land never changes
    how often he acts. The cycle starts at his notice, the Land tax landing a full interval later,
    and runs on through retirements and their gaps by the calendar, never shifting. A fall
    clears it.
  - **Fixed when announced (Matt, Dec 23; 477):** as each action lands (and at the notice) the
    next one's price, peak and duration are set from the land owned then, and stay fixed until it
    lands; land bought later counts from the one after. In a retirement gap there is no land.
    His strength runs evenly from 0 at 90 land to 1 at 300, and no talent weakens it (Matt, Dec 23;
    483); a Serenity talent cuts the price as it is announced. Announced under 90 land, an action has no price and no effect: his turn passes.
  - **Effects (Matt, Dec 23; 477):** a peak on the landing day, falling evenly to 0 over its
    duration; one effect a type, two types may overlap. Land tax (Matt, Dec 30; 594: it bites every day it lasts and grows with
    your land, where a dearer land price could be waited out) takes a share of every credit the run earns,
    never of a grant, a one-time reward, a refund, the Selene stipend or credits held, and everything that
    counts credits earned counts them after it, so a speculator wave gets a little smaller; Grid disruption takes a share of every energy source's output (Matt, Dec 15;
    377); Lunar fracking cuts regolith production, bought regolith untouched. *Matt's numbers:*
    1 Insight a day at 90 land and 8 at 300; the Land tax's peak 25% at 90 land and 60% at 300, as Grid disruption's; the other sizes and the durations are
    placeholders ([rules/atlas.md](../rules/atlas.md)).
  - **Paying him (Matt, Dec 23; 477):** the player sets the share of new Insight that goes to
    him, 0% unless set (Matt, Dec 30; 594: the player learns to raise it), paid before the stock and never from it, until the price is met;
    then all new Insight is the player's until he names the next price. The setting doesn't
    move. Paid in full, the action is 90% weaker, and a part counts in proportion. Paying
    shortens nothing, there is no overpaying, and it can be caught up any time before he acts.
    The setting is the career's; a fall returns it to 0%. `pay atlas` with no percent means 100%. A program's `pay atlas <variable>` over
    100 is capped at 100, as `send science <variable>` is (Matt, Dec 23; 483).
  - **He acts whether or not Insight is open (Matt, Dec 9; amendment #10402).** Until it is (the
    Artificial Cognition project's first build opens Introspect), his appeasement control shows
    the requirement in its place ("Complete Artificial Cognition to share Insight with ATLAS").
  - *Nothing neutralizes him for good.*
  - *The generalist* pays him only for an action that would cost more than its price, and casual never
    (Matt, Dec 30; 601: [../generalist-insight.md](../generalist-insight.md)). Every written set that makes Insight pays him 100% (Matt, Dec 23; 477), by its
    economy tab's `pay atlas` line, early in each of his cycles (594), as the expert does at a look.
  - *Defaults (477):* six months are 183 days, 4 and 9 months 122 and 274; land owned is the free
    land plus the land under paid copies (307); he acts before the landing day's Insight is
    made; Grid disruption takes up to the energy there after the upkeep-free buildings produce,
    before programs and upkeep (306); the Strength on his card is at today's land; the `atlas ask` reading is the Insight he still wants before his
    next action.
