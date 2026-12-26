# Rulings: the Cortex, Insight and Introspect

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
A new part (223). The rules as built: [rules/cortex.md](../rules/cortex.md); the talents as built,
generated from content: [tables/talents.md](../tables/talents.md); the mock it grew
from: [ui-views.md](ui-views.md), *Cortex mock*.

- **The Cortex is real (Matt, 2026-12-03; 223; the design doc's Cortex and Long arc tabs).**
  Phase 2's F; its talents are Matt's tree since 266.
- **Introspect (Matt).** A program instruction: a small Insight yield and an energy cost each
  run (one per processor running it, 430). Its rate comes from how many processors point at it, so it competes with
  programs.
- **Insight is the raw resource (Matt).** Talent point n costs a·rⁿ Insight (placeholders,
  r = 1.15). Talent points are a function of total Insight: spending them never consumes
  Insight, so respec is free. Each node costs 1 point per rank.
- **The point pace (Matt, Dec 8; 295).** About 10 talent points a
  timeline under conservative assumptions: one processor running only Introspect through
  every played day of a full timeline, no yield bonuses (the unlock's point on top). `a` is
  set so that much Insight buys 10 points, measured on the sim player's timelines 2 and 3 and
  rounded to a clean number ([scaffold-cortex.md](../scaffold-cortex.md)). If it proves
  too strong, Matt nerfs it later.
- **The unlock's point (Matt, Dec 7; 290).** Artificial Cognition's first completion gives
  one free talent point (`unlock_points`), kept for good, so the Cortex opens with a point to
  spend. The Cortex tile shows a green dot while an unspent point could go to an open talent.
- **Humanist rank multiplies Insight yield (Matt;** placeholder +2.5% per positive rank).
- **The Talents library (Matt, Dec 14; 360).** Talent setups have their own library, apart from programs, labeled "Talents" in
  the Cortex: a "Save talents as [name] Save" box on top, then a row per saved setup with its
  talent count, Load, Overwrite (395: beside Load) and a "…" menu (Rename, Delete), the Programs view's Library
  pattern. Loading is a free respec into the setup; loading a program never touches talents.
  No cap (the list scrolls). A program's `load talents "<name>"` line does what Load does
  ([programs-meta.md](programs-meta.md), *Metaprogramming lines*). Setups saved in program slots before
  carry over as setups named after the slot (trivial support). *(defaults, 360)* The panel
  sits in the Cortex's left column above the Grand Theorems; the library is kept through
  falls and, like the program library, it is the player's, not a save's (396: [ui-options.md](ui-options.md)); a setup's
  name follows a saved program's rules. Saving under a name already held replaces that
  setup in place, and a save shows no notice, its row flashing instead (Matt, Dec 17; 389,
  392: [programs-library.md](programs-library.md), *Saving under a held name overwrites*, *Saves are quiet*).
- **Ordered setups and loading (Matt, Dec 7; 290).** A setup
  keeps the order its talents were taken in. A setup bigger than the points held loads: it
  takes what it can in its saved order, and as points are earned takes the next talent by
  itself. *(defaults, 290)* A hand take after a load appends to the list, a hand removal drops
  its entry, and a respec empties the list and ends auto-spending; saving while a list is
  loaded saves the whole list; the list ends with the timeline.
- **Order, and a setup that costs more than the player has (Matt, Dec 20; 432).** A setup
  has an order: the order its talents were placed. Loading one that costs more than the
  player has (the Load button outside planner mode, the `load talents` line) fills in order
  and stops when the points run out; it is not refused. So one saved plan serves at any
  point total. *(found, 432)* Setups stored an order and loaded this way since 290; one
  without an order takes tree order, no conversion. *(default, 432)* The Dec 7 ruling stands
  beside it: the load stops for now, and each point earned later takes the next talent; a
  Theorem, costing no point, is still learned as soon as its Axioms are free.
- **Planner mode (Matt, Dec 20; 432; Dec 21; 434).** A scratch plan on the tree, saved as a
  setup; it switches itself off: [cortex-view.md](cortex-view.md), *Planner mode*.
- **What carries (Matt).** All Insight is kept across retirements; a retirement never touches
  the Cortex. A fall resets the Cortex and Insight. A third timeline record (beside credits and
  ideology, same strip) carries f × the best timeline's Insight into each new timeline (in
  config; later Earth Tech upgrades raise it). *(Matt, Dec 8; 295, replacing 5%)* f = 20%, so
  at least a few of the pace's points carry into the next timeline (about 3).
  - *(default, 223)* "The best timeline's Insight" is the Insight held when it ended, the
    carried share included.
- **The unlock (Matt, Dec 5; 258).** The first completion of the
  Artificial Cognition global project (Act 2's quest 2.2) opens Introspect and the Cortex for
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
  Head start; Steady supply covers only processed goods, so it doesn't overlap Logistics'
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
- **The Proving Grounds talent replaces Low profile (Matt, Dec 23; 481).** In place (the same
  node, place, cost and lines), unnamed: each Proving Grounds makes 0.5 more Earth Tech a day,
  energy unchanged.
- **No "Locked: needs" on a talent (Matt, Dec 23; 481).** A locked talent's or bridge's tooltip
  says nothing about being locked, planner mode too: players know how talent trees work, and the
  hover highlights the connections. Other screens' "Locked: requires X" lines stay.
- **No talent may plainly eclipse another (Matt, Dec 22; 455);** Axioms and Theorems are exempt.
  Two effects changed for it: gathering of every good became Ice Extractors +50%, and Credits per
  ideology rank became Insight, flat (no yield bonus multiplies it; played days only). With them:
  Calm industry's upkeep cut is 15%, and Refinery, now unnamed, is Propellant output alone, meant to
  beat Overclock's Energy for launch-heavy and Fuel Cell builds and lose otherwise. **Raised to +50%
  (Matt, Dec 23; 472)** so a base of many Fuel Cells gets a lot of power cheaply, with propellant to
  spare; Overclock stays.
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
    since 497), unmarked. Only Matt's names are used; an
    unnamed node stays unnamed. No story gates (Matt, 2026-12-08): the three never opened and
    were removed; a later act's beats can grant Axioms directly, with no node in the tree.
  - One grammar: every drawn line opens a talent and every line that does is drawn;
    picks are split sockets; no scrolling.
  - *(defaults, 266)* "Gathering" is buildings' output of Regolith, Ice and
    Helium-3 (449; the talent over all six basic goods went in 455); "Science gain" is Research Lab output's
    multiplier (projects' daily science too, 486). A contribution talent divides the project's cost in that resource. Introspect's
    +25% is the Insight yield multiplier; a command's extra output (Deep Sleep's Insight,
    Introspect's Science) is added after it. Ideology decaying slower across a retirement cuts
    the daily loss. Epiphany boosts buildings' production (every resource but Energy and
    Credits) in each run once the career has retired, decaying smoothly by the run's days
    (×0.75 a year). Head start is a start-of-run grant. Lean grid's cut is the Data
    Center's price only.
- **The view (Matt).** The takeover view, its header lines, the Available Axioms box and the
  Axiom marks (434: full color always, glowing when active): [cortex-view.md](cortex-view.md),
  *The view*.
- **Switching (Matt, 2026-12-03; 224).** A newly spent point works at once; removing a
  talent marks it pending: it stays active until the next retirement and its point returns
  only then. The player can queue a whole new build any time in a run (removals plus
  additions funded by the points they will free); it applies at the retirement, no pausing.
  Re-adding a pending talent cancels its removal (no new payout). A fall wipes the setup as
  before. Start-of-run talents pay when bought, at most once a run. The view shows pending
  removals and additions. *(defaults, 224)* A split's switch and a respec wait for the
  retirement too (a loaded setup since 290 takes what it can at once: *Ordered setups*); a Theorem is learned at once when the working setup has its
  Axioms (one learned while paused comes back by a right-click, as a drafted talent does: Matt, Dec 23; 461); the start-of-run talent is Head start. Its grant is granted as starting
  credits are, not counted as credits earned (Matt, Dec 3; 234).
- **Changes while paused are a draft (Matt, Dec 15; 376).** Goal: try out and undo Cortex
  choices freely while paused; nothing locks in until play resumes. While paused, spending,
  removing and re-spending points is free and counts for nothing yet: no grants (Head
  start's goods unpaid) and nothing used up (its once-a-run limit unspent). Resuming commits
  the draft: its points take effect, Head start pays then and its limit counts from then.
  Undoing a pick made in the same pause refunds its point at once; removing a talent
  committed before the pause follows *Switching* (active until the retirement, point back
  then). Unpaused play is unchanged. The view marks the uncommitted draft changes.
  *(defaults, 376)* The client opens the draft (`cortex_draft`) on a Cortex edit while the
  player has paused (speed 0, no modal holding the clock), and the next day played commits
  it, however it is played (Resume, a step, a jump); a retirement while paused takes the
  draft's build with the rest. The view's rates count nothing of a draft.
- **The generalist (Matt: a plain rule with its reason).** *(default, 223)* Two rows in its
  table: Introspect (once open) on two thirds of the earning steps (498; a third before), and points along one path, then whatever opens in the tree's order, with a Grand Theorem
  whenever its Axioms are free. *(defaults, 449, 484, 498)* Skilled's path: `logic-root`, War Footing,
  `serenity-cap`, Rhetoric's credits and sale price talents, then Logistics to its capstone, the
  propellant pick on the way. Medium's
  and casual's (`simple_talents`): `logic-root`, Head start, `serenity-cap`, then Rhetoric to its
  capstone, without War Footing: which talent pays for ships is something to know.
