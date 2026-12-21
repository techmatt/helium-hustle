# Rulings: the Cortex, Insight and Introspect

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
A new part (223). The rules as built: [rules/cortex.md](../rules/cortex.md); the mock it grew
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
- **Planner mode (Matt, Dec 20; 432).** Goal: plan a talent build and save it for later,
  before the points exist. A "Planner mode" checkbox up by Respec. On, the tree shows a
  scratch plan, starting empty, and the center shows "∞" with the points the plan uses
  under it. The real talents are untouched and nothing in the game changes: leaving the
  mode shows the real tree exactly as it was; the plan is display state only until a setup
  is loaded for real. Same rules, no budget: prerequisites, pick-one sockets and bridges
  apply as on the real tree, so a plan is always a legal tree; only the point limit is
  lifted. Left-click adds, right-click removes. The Grand Theorems panel previews the
  plan's Theorems. Save in planner mode saves the plan as a setup of any size; Load there
  pulls a saved setup into the plan to edit and does not change the real talents. Every
  talent is plannable: nothing is hidden for not being reached yet (the Cortex has no
  hiding rule; if the tree ever hides or gates a talent, planner mode shows it and says so). Each placed talent
  shows its number; removing one renumbers the rest; reordering is remove and re-place.
  Plain numbers only, nothing marking which the player can afford now (Matt chose the
  simpler UI). The setups list shows a setup's size as before; the hint box and
  [ui/cortex.md](../ui/cortex.md) say what the mode does and how a too-large setup loads.
  *(defaults, 432)* A Theorem goes in a plan with a number, paid by the plan's own
  capstone Axioms (never Earth Tech's, so a plan is legal in any timeline); in planner
  mode a right-click takes it out. The plan and the checkbox last until the page reloads;
  Respec there reads "Clear plan" and empties the plan. An empty plan saves. A node of
  several ranks would show one number a rank.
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
- **Matt's tree (Matt, Dec 5; 266).** Five sectors in ring order Serenity, Logistics, Logic,
  Rhetoric, Vigilance, each drawn in its own shape (a loop, a supply line, a binary tree, a
  fan, a ladder), five bridges at mid-radius between neighbors, five pair Theorems (2 Axioms)
  and Epiphany (all 5) listed beside the radial; the talents, numbers and names are his list
  (`content/cortex_effects.json`, rows [rules/cortex.md](../rules/cortex.md), *Effects*).
  Standing rules with it:
  - A talent never grants a building or a project (it may modify them), and adds no program
    functionality. Each branch ends in a capstone granting one Axiom. **Typed by branch (Matt,
    Dec 5; 270):** an Axiom is of the branch that gives it (a capstone its own; Earth Tech's
    Axiom nodes the branch each names); a pair Theorem costs one of each of its two branches,
    the Unified Theorem (Epiphany) one of each of the five.
  - An "OR block" is an exclusive pick (a split socket); a "Y split" is a fork whose two arms
    are both takeable, either opening the next node.
  - **Rhetoric opens with a Y split (Matt, Dec 15; 373):** two entries, a daily credit
    income and a Sell Cloud Compute boost (credits and less boredom), either opening the
    hub (sale prices), which opens the rest as before. Both arms are takeable (Matt's
    answer: a Y split, not an OR block), like Logistics' opening.
  - A growth cut scales only the growth above ×1 (a ×1.15 step at −10% becomes ×1.135); "grows
    X% slower" does the same for a daily rate.
  - **No longer placeholders (Matt, Dec 15; 373):** the talents and their numbers are final,
    unmarked (no `"placeholder"` on the rows, no tooltip line). Only Matt's names are used; an
    unnamed node stays unnamed. No story gates (Matt, 2026-12-08): the three never opened and
    were removed; a later act's beats can grant Axioms directly, with no node in the tree.
  - One grammar: every drawn line is a prerequisite and every prerequisite is drawn; Y splits
    rejoin in a V; picks are split sockets; no scrolling.
  - *(defaults, 266)* "Gathering" is buildings' output of the six basic goods (Regolith, Ice,
    Helium-3, Titanium, Circuit Boards, Propellant); "Science gain" is Research Lab output's
    multiplier. A contribution talent divides the project's cost in that resource. Introspect's
    +25% is the Insight yield multiplier; a command's extra output (Deep Sleep's Insight,
    Introspect's Science) is added after it. Ideology decaying slower across a retirement cuts
    the daily loss. Epiphany boosts buildings' production (every resource but Energy and
    Credits) in each run once the career has retired, decaying smoothly by the run's days
    (×0.75 a year). Head start is a start-of-run grant. Lean grid's cut is the Data
    Center's price only.
- **The view (Matt).** The Cortex mock becomes the real takeover view, keeping its look, wired
  to the engine's state; Insight shows in Resources with an "Insight to next talent point" meter (Matt, Dec 13; 355), and under it "N unspent points" while any are free in the build (Matt, Dec 15; 373: nothing at 0).
  **Less text (Matt, Dec 15; 373):** a talent's tooltip heads with its name only, in its
  sector's color (no sector or layout line); an end node's cost line says it grants an Axiom.
  **Axioms shown by branch (Matt, Dec 18; 404; Dec 19; 408):** an **Available Axioms** box
  above the Grand Theorems, shown only while an Axiom is free, lists only the branches with
  one free ("◆ Rhetoric ×1  ◆ Logic ×2", branch colors) and the "(N held from Earth Tech)" aside. A Theorem card has no "N Axioms" text line: its top
  diamonds light for each branch with an Axiom free and stay dim otherwise *(default, 408:
  lit on a learned card)*. An Axiom's hover (a box entry, each diamond on a Theorem's cost
  line) is "◆ Rhetoric Axiom" (symbol and name in the branch color, never "The … Axiom") and
  the held and free counts, nothing else; an end node's cost line reads "Grants a ◆ Vigilance
  Axiom", likewise colored. **Header lines (Matt, Dec 19; 408):** while something is queued
  for the retirement, "Active now: 5 talents · At next retirement: −1 talent, 1 point back to
  spend", each part only when it applies ("+1 talent", "1 part switched") *(defaults, 408: a
  talent is a rank or a Theorem; spending more reads "N more points spent"; a draft's own
  additions, starting at Resume (381), count in neither)*; an open draft
  reads "Draft: 3 changes, applied when you resume". Save writes the plan as shown, a draft
  included, and commits nothing (408).
  An ordinary nav tile with its icon opens it once the unlock is done (Matt, Dec 7; 290; order: [ui.md](ui.md), *Nav*). The Cortex shows no
  Insight cheat buttons (Matt, Dec 14; 360): the +100 / +1,000 / +10,000 grants live with the
  other cheats (the Menu's Settings, Cheats); Respec stays.
- **Switching (Matt, 2026-12-03; 224).** A newly spent point works at once; removing a
  talent marks it pending: it stays active until the next retirement and its point returns
  only then. The player can queue a whole new build any time in a run (removals plus
  additions funded by the points they will free); it applies at the retirement, no pausing.
  Re-adding a pending talent cancels its removal (no new payout). A fall wipes the setup as
  before. Start-of-run talents pay when bought, at most once a run. The view shows pending
  removals and additions. *(defaults, 224)* A split's switch and a respec wait for the
  retirement too (a loaded setup since 290 takes what it can at once: *Ordered setups*); a Theorem is learned at once when the working setup has its
  Axioms; the start-of-run talent is Head start (266: +100 of every basic good a rank). Its grant is granted as starting
  credits are, not counted as credits earned (Matt, Dec 3; 234).
- **Changes while paused are a draft (Matt, Dec 15; 376).** Goal: try out and undo Cortex
  choices freely while paused; nothing locks in until play resumes. While paused, spending,
  removing and re-spending points is free and counts for nothing yet: no grants (Head
  start's +100s unpaid) and nothing used up (its once-a-run limit unspent). Resuming commits
  the draft: its points take effect, Head start pays then and its limit counts from then.
  Undoing a pick made in the same pause refunds its point at once; removing a talent
  committed before the pause follows *Switching* (active until the retirement, point back
  then). Unpaused play is unchanged. The view marks the uncommitted draft changes.
  *(defaults, 376)* The client opens the draft (`cortex_draft`) on a Cortex edit while the
  player has paused (speed 0, no modal holding the clock), and the next day played commits
  it, however it is played (Resume, a step, a jump); a retirement while paused takes the
  draft's build with the rest. The view's rates count nothing of a draft.
- **The generalist (Matt: a plain rule with its reason).** *(default, 223)* Two rows in its
  table: Introspect (once open) on about a quarter of the earning steps (3 beside the earner's
  10), and points along one path: first `logic-root`, `logistics-head` and `serenity-cap` (297,
  296's one-talent read), then 266's search (Rhetoric, Logic, Logistics, Serenity, then
  Vigilance, each whole, the bridges last; a split's part named), with a Grand Theorem whenever
  its Axioms are free.
