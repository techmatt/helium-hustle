# Rulings: the Cortex, Insight and Introspect

Part of Matt's standing rulings ([index](../rulings-growth.md): what **locked** and **default** mean).
A new part (223). The rules as built: [rules/cortex.md](../rules/cortex.md); the talents as built,
generated from content: [tables/talents.md](../tables/talents.md); the mock it grew
from: [ui-views.md](ui-views.md), *Cortex mock*.

- **The Cortex is real (Matt, 2026-12-03; 223; the design doc's Cortex and Long arc tabs).**
  Phase 2's F; its talents are Matt's tree since 266.
- **Introspect (Matt).** A program instruction: a small Insight yield and an energy cost each
  run (one per processor running it, 430). Its rate comes from how many processors point at it, so it competes with
  programs.
- **Insight is the raw resource (Matt).** Talent point n costs a·rⁿ Insight (a = 875;
  r = 1.5, Matt, Dec 30; 598). Talent points are a function of total Insight: spending them never consumes
  Insight, so respec is free. Each node costs 1 point per rank.
- **The point pace (Matt, Dec 30; 598, replacing 295's about 10 points).** Each point costs 50% more
  than the last. One processor on Introspect through every played day of a timeline, no yield bonuses,
  earns about 5 points, 7 with the two free ones (the unlock's and Know Thyself's); Matt's own timeline 1 (69,800
  Insight, about three processors with +80% yield: 20 points at the old price) would have had 11.
  *Why:* 20 points by 2197 of timeline 1 took him little effort. The relations:
  [scaffold-cortex.md](../scaffold-cortex.md).
- **Logic's Insight talent gives +50% (Matt, Dec 30; 598; was +25%):** with each point half as dear again,
  ×1.5 Insight buys about one more point at any income, which is what the talent costs.
- **The unlock's point (Matt, Dec 7; 290).** Artificial Cognition's first completion gives
  one free talent point (`unlock_points`), kept for good, so the Cortex opens with a point to
  spend. The Cortex tile shows a green dot while an unspent point could go to an open talent.
- **Humanist rank multiplies the Insight made (Matt; 515:** [ideology.md](ideology.md)).
- **Setups, the Talents library, switching and drafts while paused:**
  [cortex-setups.md](cortex-setups.md).
- **What carries (Matt).** All Insight is kept across retirements; a retirement never touches
  the Cortex. A fall resets the Cortex and Insight. A third timeline record (beside credits and
  ideology, same strip) carries f × the best timeline's Insight into each new timeline (in
  config; the Hands-free timelines row raises it: [achievements.md](achievements.md), *Row rewards*). *(Matt, Dec 8; 295, replacing 5%)* f = 20%:
  at the pace above about 2 points carry into the next timeline.
  - "The best timeline's Insight" is the Insight **made** in it, none it started with (Matt, Dec 27;
    534): [act2.md](act2.md), *Carried is never gained*.
- **The unlock (Matt, Dec 5; 258).** The first completion of the
  Artificial Cognition global project (Act 2's quest of that name) opens Introspect and the Cortex for
  good, kept through falls. The project is back every later timeline; rebuilt, it boosts the
  Cortex for that timeline (placeholder: Insight +25%). ([act2.md](act2.md), *Act 2's main
  quest line*.)
- **The connections (Matt, Dec 22; 449; they replace 266's connections and sector shapes and
  373's Rhetoric opening).** Goal: real choices, few forced talents. Every branch has two
  entrances, tiers 2 to 4, then Knowledge Exchange, then the capstone; any one line to a
  talent opens it (both ways since 455, below), and a capstone costs 6 points everywhere (one to five: 6, 11, 17, 22, 28).
  A bridge is a crossing: opened from either neighbor, it opens the talent at its other end,
  at its own effect and 1 point. The table is [tables/talents.md](../tables/talents.md).
  **Knowledge Exchange** is the same node in all five (name, icon, effect), moved out of the
  capstones, which give their own bonus and their Axiom. New with it: War Footing (the sliders
  and `fund ... max` follow it), Passive Thermal Regeneration, Cold Fabrication, and a bigger
  Head Start; Steady Supply covers only processed goods, so it doesn't overlap Logistics'
  gathering talent. No special handling for
  old saved setups or saves. The view: laid out radially, tier by tier outward, no line crossing another or running under a talent it doesn't join.
- **Lines work both ways (Matt, Dec 22; 455).** A talent opens if any talent it shares a line
  with is owned at full rank, whichever is farther from the core, bridges included; the
  entrances still open from the core. A removal is refused while it would leave an owned talent
  with no path of owned talents back to the core. The same everywhere: the tree, drafts, planner
  mode, a loaded setup, `load talents`, the sim players; a locked talent's hover
  outlines every talent that would open it, and lists none (481, below). The capstone costs above stand, and no single talent
  got cheaper (both tested). The long curved line in Vigilance, to the Fund
  Nationalists talent, is gone from the rule and the view.
- **The Proving Grounds talent replaces an older one (Matt, Dec 23; 481).** In place (the same
  node, place, cost and lines): each Proving Grounds makes 1 more Earth Tech a day (0.5 until 635),
  energy unchanged.
- **Weak talents raised, no strong one cut (Matt, Dec 31; 635).** Lean Grid was worth about 0.7 of a Data Center at any
  size, far under Calm Industry; the bridges should be a bit more powerful, and the other weak talents rise with them. Raised:
  Lean Grid, Peer Review, Patriotic Cover, Radio Silence, Inner Laboratory, Live-Fire Testing, Civic Investment, Human Touch,
  Cool Reason, Flag Bearer, Light Sleeper, Deep Sleep, Room to Spare ([tables/talents.md](../tables/talents.md)). Every
  other talent, and every line, cost and capstone, stays. **Lean Grid** covers both kinds of Data Center: their price, and a
  flat 1 off each copy's Energy, as Cold Fabrication's, before any percentage cut and never below 0; land untouched. It
  replaces 266's default that its cut is the Data Center's price only.
- **Every talent has a name (Matt, Dec 31; 626),** in `content/cortex.json`, and one without is a load error. A name
  shows in the talent's hover and in Stats, never on the tree; a Grand Theorem's plaque, beside the tree, keeps its name. A line
  that sends the player to a talent (Insight's bar, the Cortex bar's "next") gives the name, then the effect, since the
  tree doesn't show which one it is. So does a line with no size of the bonus: Retirement's list, but for a talent that grants
  starting goods, whose rows are its amounts (Head Start), and the alert level's daily rise.
- **No "Locked: needs" on a talent (Matt, Dec 23; 481).** A locked talent's or bridge's tooltip
  says nothing about being locked, planner mode too: players know how talent trees work, and the
  hover highlights the connections. Other screens' "Locked: requires X" lines stay.
- **No talent may plainly eclipse another (Matt, Dec 22; 455);** Axioms and Theorems are exempt.
  Two effects changed for it: gathering of every good became Ice Extractors +50%, and Credits per
  ideology rank became Insight, flat (no yield bonus multiplies it; played days only). With them:
  Calm Industry's upkeep cut is 15%, and Full Tanks is Propellant output alone, meant to
  beat Overclock's Energy for launch-heavy and Fuel Cell builds and lose otherwise. **Raised to +50%
  (Matt, Dec 23; 472)** so a base of many Fuel Cells gets a lot of power cheaply, with propellant to
  spare; Overclock stays.
- **The Overclock talent makes each run worth 10%, not 5% (Matt, Dec 29; 577; was 2 days longer).** On
  output and materials alike, for each run made while it is held; the limits stay, so it saves
  processors: three runs reach +30%. Overclock itself: [buildings.md](buildings.md).
- **Weak talents get stronger (Matt, Dec 25; 497).** With science scarcer
  ([game.md](game.md), *Research is potent but costly*), rows of Logic, Rhetoric, Serenity and
  Vigilance changed in place, no line, cost or capstone moved. Two picks are new: Science gain **or** a cheaper Buy
  Science, and boredom off each full launch **or** a stronger Theorize. A **full launch** is a pad
  leaving with a full pad's cargo, by a program or by hand, never the Mass Driver's (the text says
  "pad"); its relief is flat, no ideology or Dream multiplier. The cut on
  research bought in an earlier timeline is gone, for one on all research. Rhetoric's Insight a rank may be toned down later (Matt).
- **Matt's tree (Matt, Dec 5; 266).** Five sectors in ring order Serenity, Logistics, Logic,
  Rhetoric, Vigilance, five bridges at mid-radius between neighbors, five pair Theorems (2 Axioms)
  and Epiphany (all 5) listed beside the radial; the talents, numbers and names are his list
  (as built: [tables/talents.md](../tables/talents.md); the rule: [rules/cortex.md](../rules/cortex.md), *Effects*).
  Standing rules with it:
  - A talent never grants a building or a project (it may modify them), and adds no program
    functionality. Each branch ends in a capstone granting one Axiom and its
    branch's own bonus. **Typed by branch (Matt,
    Dec 5; 270):** an Axiom is of the branch that gives it (a capstone its own; Earth Tech's
    Axiom nodes the branch each names); a pair Theorem costs one of each of its two branches,
    the Unified Theorem (Epiphany) one of each of the five.
  - An "OR block" is an exclusive pick (a split socket).
  - A growth cut scales only the growth above ×1 (a ×1.15 step at −10% becomes ×1.135); "grows
    X% slower" does the same for a daily rate.
  - **No longer placeholders (Matt, Dec 15; 373):** the talents and their numbers are Matt's (some
    since 497), unmarked. No story gates (Matt, 2026-12-08): the three never opened and
    were removed.
  - One grammar: every drawn line opens a talent and every line that does is drawn;
    picks are split sockets; no scrolling.
  - *(defaults, 266)* "Gathering" is buildings' output of Regolith, Ice and
    Helium-3 (449; the talent over all six basic goods went in 455); "Science gain" is on all science
    made ([projects.md](projects.md), *Made, never bought*). A contribution talent divides the project's cost in that resource. The Introspect talent's bonus is the Insight yield multiplier; a command's extra output (Deep Sleep's Insight,
    Introspect's Science) is added after it. Ideology decaying slower across a retirement cuts
    the daily loss. Epiphany boosts production (every resource but Energy and
    Credits) in each run once the career has retired, decaying smoothly by the run's days
    (×0.75 a year). Head Start is a start-of-run grant.
- **The view (Matt).** The takeover view, its header lines, the Available Axioms box and the
  Axiom marks (434: full color always, glowing when active): [cortex-view.md](cortex-view.md),
  *The view*.
- **The generalist (Matt: a plain rule with its reason).** *(default, 223)* Two rows in its
  table: processors kept on Introspect once it is open (Matt's counts by tier, 601: [../generalist-insight.md](../generalist-insight.md)), and points along one path, then whatever opens in the tree's order, with a Grand Theorem
  whenever its Axioms are free. *(defaults, 449, 484, 498)* Skilled's path: `logic-root`, War Footing,
  `serenity-cap`, Rhetoric's credits and sale price talents, then Logistics to its capstone, the
  propellant pick on the way. Medium's
  and casual's (`simple_talents`): `logic-root`, Head Start, `serenity-cap`, then Rhetoric to its
  capstone, without War Footing: which talent pays for ships is something to know.
