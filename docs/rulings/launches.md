# Rulings: launches

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) (517). The rules as built: [rules/shipments.md](../rules/shipments.md);
No-cargo pads and why no pad launches itself: [act1.md](act1.md); speculators and demand:
[adversaries.md](adversaries.md).

- **Launches and command credits are both viable (Matt, Dec 28; 550, softening 310's "launches are the main
  income").** Command credits are more than a way to get started: good play may use them at
  times. Neither launches nor command credits should fully eclipse the other; each should be a viable
  strategy in some situations. Launches' share of a skilled player's credits (310's 60%+: the Act 2
  generalist's, speculators on and both counters played, up to each seed's first win) is tracked, not a target. **Prices don't differ by act (Matt,
  Dec 24; 489):** launches pay the same base prices in Act 1 and Act 2, with no act factor. Act 1 is just a
  tutorial: where its own numbers lose their meaning at a new price, they move (Supply Line). *310's mix:* Treaty energy
  cut to 0.1 credits (0.25 since 486, Matt); Rhetoric's credits halved; Proving Grounds unchanged.
  Command credits don't fade with what a run has sold (Matt, Dec 24; 488): Sell Cloud Compute (0.5 boredom) and Run Simulations (none) pay their card's
  number, times the credit factor all credits take, the whole run. With the Laser Uplink's ×2, a
  later run mostly on them earns more credits than one led by launches, but fewer launches leave a smaller fleet (551). No hidden factor holds the share up ([../rulings.md](../rulings.md)).
- **Credits are meant to be hard to get (Matt),** and about 90% of his own come from launches. **Loading is meant to be the
  limit on launches:** the processors a player gives to Loads (513).
- **Base prices ×0.75 (Matt, Dec 27; 525):** Helium-3 21, Titanium 12.6, Circuit Boards 31.5, Propellant 8.4, in
  every act, and the goals counted in credits with them (Supply Line and six achievements). *Why:* a loose
  first run of timeline 4 earned 97.9K credits; credits should take more investment, so that projects stay
  worth saving for. Project and ship costs stay as they are for now.
- **Buying titanium to ship to Earth isn't an efficient trade (Matt, Dec 24; 495),** hence Buy Titanium's
  price; buying propellant to ship may pay for very skilled players, accepted for now.
- **Launch pads return (Matt, Dec 18; 403).** After a launch a pad is returning for
  `launch_cooldown` days: it neither loads nor launches (one timer, both effects), keeps its good,
  and is not idle. Intent: shipping all a good makes takes several pads of it (pads ≈ 1 + rate ×
  timer / pad capacity). A pad holds 100 from the start, in
  every act (Matt, Dec 26; 513), and returns in 20 days (501), 10 with Rapid Cycling (513). The Mass Driver has none (Rapid Cycling halves its launch's energy instead, Matt, 550); fuel, manual launches and
  new runs (pads start ready) are unchanged.
- **A Mass Driver launch is a launch (Matt, Dec 26; 513).** It counts wherever a rule or text says
  "launch": Big Launch's goal and reward (it can use the first-launch price up), the +20% launch pay
  of Rapid Cycling and Aerospace R5, achievements, launch counts. Only text that says "pad launch"
  or "pads" leaves it out: Momentum Tether, the return time, the Cortex's boredom talent.
- **A pad launch costs energy (Matt, Dec 18; 405).** Each pad launch draws `energy_per_pad`
  (50, Matt's number) besides its propellant, the full amount however little cargo is aboard
  (manual too); a pad can launch only with that much energy on hand, and Launch Pads
  checks pad by pad, so energy can run out partway (the pad keeps its cargo). A full
  pad's card shows an energy shortfall as it does a propellant one. Momentum Tether halves it (513).
- **One Load, one pad (Matt, Dec 26; 513).** A Load Pads run places one Load in all, 4 cargo (541; 5 with
  Shipping Efficiency); what doesn't fit goes on to the next pad. The relation he wants: one
  processor keeps two full-size pads busy (20 Loads of 5, 20 days away).
- **Cargo is loaded in whole units only (Matt, Dec 31; 651).** Load Pads and the Mass Driver take the whole units
  on hand, over the line's reserve where it has one; the fraction stays in the stockpile. A Load's own size is
  rounded down too, after everything that raises it, and so a Mass Driver segment's day. Less than one unit
  counts as run out. What one pad can't take still goes on to the next. *Defaults (651):* the rounding shows in
  the Load's hover as a step of its own; a pad that held a fraction before the rule takes the rest of that unit to fill.
- **Easier early launches (Matt, Dec 28; 541).** The first launches of a run were too painful to get out. Loading and
  fuel ease there, and the late game stays about as hard as 513 made it:

  | What | Was | Now |
  |---|---|---|
  | Cargo a Load places | 3 | 4 |
  | Shipping Efficiency's Load | 5 | 5 |
  | Shipping Efficiency's cost | 500 science | 250 science |
  | Propellant a pad launch burns | 20 | 16 |
  | Momentum Tether | halves propellant and energy | the same, so 8 propellant |
  | Selene stipend | credits | the same credits, and 20 propellant |

  Shipping Efficiency is cheaper because it now adds 1 cargo a Load, not 2: half the price keeps its payback. 16 was
  chosen so that half of it is a whole number. First Light's once-a-career 20 propellant stays, a little over one launch.
