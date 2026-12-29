# Rulings: the Cortex's view and planner mode

Part of Matt's standing rulings ([index](../rulings-growth.md): what **locked** and **default** mean).
Split from [cortex.md](cortex.md) (434), which holds the Cortex's other rulings (setups and switching: [cortex-setups.md](cortex-setups.md)). What the view
shows as built: [ui/cortex.md](../ui/cortex.md).

- **Planner mode (Matt, Dec 20; 432).** Goal: plan a talent build and save it for later,
  before the points exist. A "Planner mode" checkbox up by Respec. On, the tree shows a
  scratch plan, starting empty, and the center shows "∞" with the points the plan uses
  under it. The real talents are untouched and nothing in the game changes: leaving the
  mode shows the real tree exactly as it was; the plan is display state only until a setup
  is loaded for real. Same rules, no budget: the tree's lines, pick-one sockets and bridges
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
  mode a right-click takes it out. Respec there reads "Clear plan" and empties the plan.
  An empty plan saves. A node of several ranks would show one number a rank.
  **It switches itself off (Matt, Dec 21; 434):** planner mode turns off once the player
  has left the Cortex view and time is running (both: paused on another panel keeps it on;
  so does time running while the Cortex is open). Turning off, by this rule or by the
  checkbox, keeps the scratch plan: ticking the box again shows it as it was. Only Clear
  plan or a page reload empties it; a retirement or a timeline reset does not (the plan is
  page state, in no save). *(default, 434)* Time is running at any speed above 0, so a
  modal holding the clock counts as paused.
- **The view (Matt).** The Cortex mock becomes the real takeover view, keeping its look, wired
  to the engine's state; Insight shows in Resources with an "Insight to next talent point" meter (Matt, Dec 13; 355), and under it "N unspent points" while any are free in the build (Matt, Dec 15; 373: nothing at 0).
  **Less text (Matt, Dec 15; 373):** a talent's tooltip heads with its name only, in its
  sector's color (no sector or layout line); an end node's cost line says it grants an Axiom.
  **Axioms shown by branch (Matt, Dec 18; 404; Dec 19; 408):** an **Available Axioms** box
  above the Grand Theorems, shown only while an Axiom is free, lists only the branches with
  one free ("◆ Rhetoric ×1  ◆ Logic ×2", branch colors) and the "(N held from Earth Tech)" aside. A Theorem card has no "N Axioms" text line.
  **Axiom marks: full color always, glow when active (Matt, Dec 21; 434, replacing 408's
  dim diamonds).** Every Axiom mark draws in its branch's full color at all times; state is
  brightness alone. A mark glows when the player holds a free Axiom of that branch, or when
  that Axiom is paying for the learned Theorem the mark sits on; otherwise it is full color,
  flat. Every surface but the plaques (below): the Available Axioms box, the free-Axiom mark on
  the core and the five capstones on the wheel; in planner mode the rule reads the plan's own
  Axioms. **A plaque has one set of diamonds (Matt, Dec 22; 455, replacing 434's rule there):**
  one a branch, on top and larger, the cost line's gone; a hollow outline in the branch's color
  while that Axiom isn't free, filled and glowing while it is free or paying for this Theorem,
  the two easy to tell apart at a glance in every branch color. **(Matt's answer, Dec 21)** The core shows five
  diamonds, one a branch, each glowing while its branch has one free, then the count. On a capstone the glow is on its
  diamond, not the node's halo: the halo keeps meaning "owned", as on every other talent,
  so an owned capstone whose Axiom is spent has its halo and a flat diamond, and one whose
  Axiom is free has its halo and a glowing diamond; a locked one's diamond is full color,
  flat, on the gray disc; a buyable one still pulses. *(defaults, 434)* An owned capstone's
  corner badge is in the branch color and glows with the diamond; the diamond in the two
  Axiom hovers follows the rule ([ui/cortex.md](../ui/cortex.md), *Axiom marks*). An Axiom's hover (a box entry, each diamond on a Theorem's
  plaque) is "◆ Rhetoric Axiom" (symbol and name in the branch color, never "The … Axiom") and
  the held and free counts, nothing else; an end node's cost line reads "Grants a ◆ Vigilance
  Axiom", likewise colored. **Header lines (Matt, Dec 19; 408):** while something is queued
  for the retirement, "Active now: 5 talents · At next retirement: −1 talent, 1 point back to
  spend", each part only when it applies ("+1 talent", "1 part switched") *(defaults, 408: a
  talent is a rank or a Theorem; spending more reads "N more points spent"; a draft's own
  additions, starting at Resume (381), count in neither; one that can't start then, no point
  free yet or after a respec, counts, 458)*; an open draft
  reads "Draft: 3 changes, applied when you resume". Save writes the plan as shown, a draft
  included, and commits nothing (408).
  An ordinary nav tile with its icon opens it once the unlock is done (Matt, Dec 7; 290; order: [ui-nav.md](ui-nav.md), *Nav*). The Cortex shows no
  Insight cheat buttons (Matt, Dec 14; 360): the +100 / +1,000 / +10,000 grants live with the
  other cheats (the Menu's Settings, Cheats); Respec stays.
  **The hint box (Matt, Dec 21; 434)** outside planner mode reads exactly: "Left-click adds a
  point; right-click takes one back. A removed talent works until your next retirement. A
  saved setup loads in order as points come." (`cortex.help`; planner mode's text is 432's.)
