# Cortex view

The Cortex takeover (`web/src/ui/Cortex.tsx`, the wheel and its clicks; `cortexTree.ts`, the nodes and
what the engine says of them; `CortexSocket.tsx`, a node's drawing; `CortexTip.tsx`, the hover text; `CortexTheorems.tsx`, the plaques; drawing in
`cortexLayout.ts`, `cortexDecor.ts`, `cortexGlyphs.ts`, `cortexCss.ts`), opened by the Cortex nav tile once the quest Artificial Cognition is done. It
renders `view.cortex` (`crates/hh-core/src/view/cortex.rs`; the rules:
[rules/cortex.md](../rules/cortex.md); Matt's rulings: [rulings/cortex-view.md](../rulings/cortex-view.md),
the rest of the Cortex's in [rulings/cortex.md](../rulings/cortex.md))
and sends the Cortex actions. It computes no rule: which talents open, what a removal would
strand and what a Theorem costs all come from the engine.

## The view

- **The bar:** Insight and its yield, talent points free of those earned, the lines for a
  loaded setup ("Dreaming: 6 to take"; its hover says why it waits, 598: `web/src/ui/planWait.ts`), an open draft and what the next retirement changes, the
  meter to the next point, then the **Planner mode** checkbox and **Respec**.
- **The tree** (449, 455): five sectors around the core, each laid out tier by tier outward: two
  entrances, tiers 2 to 4, Knowledge Exchange (one open book in all five), the capstone at the
  rim. A bridge sits between its two sectors, dashed to the talent at each end. Every line is
  straight and works both ways: a talent at either end opens the other. None crosses another or
  runs under a talent it doesn't join (`scripts/unit/cortex.mjs` checks both against content). Every
  talent is always drawn. Nothing is hidden for not being reached yet: a talent out of reach is
  dim (locked), and its hover outlines every talent that would open it (`near`), with no line saying it is locked (481). Left-click adds a rank, right-click takes one back (461: a Theorem too, until it works: learned while paused, or waiting). The core shows
  the free points and, above them, a diamond a branch and the count of free Axioms.
- **The hint box** (`content/panels.json`, `cortex.help`; in planner mode
  `cortex.help_planner`) sits beside the wheel until a click says something else.
- **The left column:** the Talents library (`TalentsLibrary.tsx`), the Available Axioms box
  while an Axiom is free, and the Grand Theorems case.

## Axiom marks

Matt's ruling of Dec 21 (434), and of Dec 22 (455) for the plaques. Every Axiom mark draws in its
branch's full color at all times (the `--cx-<branch>` token); nothing fades or grays one. A mark
**glows** (`.cx-ax-glow`; a capstone's diamond, `.cx-ax-lit` on its node) while the player holds
a free Axiom of that branch, and is flat otherwise. In planner mode the rule reads the plan's own
Axioms. The marks:

- **A plaque's diamonds** (`.cx-stud`, one a branch, on top): the plaque's only set. One is a
  hollow outline while its Axiom isn't free, and filled and glowing (`.cx-stud-full`) while it is
  free or is paying for this Theorem (learned, or unlearned and still working until the next
  retirement). Each has its Axiom's hover card. Under the text a plaque says its standing only
  when it has one: "learn" (it can be), "Learned" (alone while it works, else when it starts, or
  "in this draft"), that it is unlearned but works until the next retirement, or its number in a
  plan.
- **The Available Axioms box:** it lists only branches with one free, so its marks all glow.
- **The core:** five diamonds in ring order, then the count free.
- **The five capstones:** the diamond glyph, both rings and the corner badge of an owned one
  keep the full color even while the node is locked (a locked one still has the gray disc
  and takes no click). The glow is on the diamond (and an owned one's badge), not the halo:
  the halo says owned, as on every talent, so an owned capstone whose Axiom is spent has
  its halo and a flat diamond, and one that can be bought pulses.
- **The hovers:** the diamond in "Grants a ◆ Vigilance Axiom" on a capstone's tooltip and in
  the Axiom hover card's heading. The card counts the plan's Axioms in planner mode ("The
  plan holds 1 · 1 free").

Scripts: each mark carries `data-lit` (`1` glowing); a capstone, `data-axiom-glow`.

## The Talents library

Its title's line ends with Open folder ([programs.md](programs.md), *The folder on disk*). "Save talents as [name] Save", then a row per saved setup: its name (cut when long, whole in its hover), its size ("12", hover "12 talents":
its ranks and Theorems), Rename (the box as in [menu.md](menu.md), *The Menu*), Load, Overwrite and a "…" menu (Delete). The list scrolls. A save shows
no notice: the row it wrote flashes, and a refused one says why. Load is a free respec
into the setup; while the player has paused it is a draft edit, as any Cortex edit is: `store.ts` sends
`cortex_draft` first when the speed is 0 and no modal holds the clock.

**A setup larger than the points held loads.** Load is never refused for size: the setup's
talents are taken in their saved order, and the load stops when the points run out. The setup
stays loaded as the plan the bar names, so each point earned later takes the next talent in
order by itself. One saved setup therefore serves at any point total. A program's
`load talents "<name>"` line does the same. A Grand Theorem costs no point, so one in the
setup is learned as soon as its Axioms are free, even while earlier talents wait for points.

## Planner mode

Matt's ruling of Dec 20 (432): a way to lay out a build before the points for it exist, and
save it for later.

- **On**, the tree shows a scratch plan, empty to start. The core shows "∞" and, under it,
  the points the plan uses; the marks above show the plan's free Axioms. The Respec button
  reads "Clear plan" and empties the plan.
- **The real talents are untouched.** A plan is the page's display state
  (`cortexPlanner.ts`): it is in no game state, and no edit of it is an engine action. Leaving
  the mode shows the real tree exactly as it was. Neither the plan nor the checkbox is
  written to a save; a retirement or a timeline reset leaves the plan as it is.
- **It switches itself off** (Matt, Dec 21; 434) once the player has left the Cortex view and
  time is running: both, so a pause on another panel keeps it on, and so does time running
  with the Cortex open (`plannerAway`, called by `App.tsx`; time running is a speed above 0,
  so a modal holding the clock counts as paused). Off, by this or by the checkbox, the plan
  is kept: ticking the box again shows it as it was. Only Clear plan or a page reload
  empties it.
- **Same rules, no budget.** The tree's lines, pick-one sockets and bridges apply as on the real
  tree, so a plan is always a legal tree; only the point limit is lifted. Left-click adds,
  right-click removes. The engine answers each click (`engine.cortexPlan`, wasm `cortex_plan`:
  the plan after the edit and its view, or why the edit is refused).
- **Numbers.** Each placed talent shows its number, the order in which it was placed (a node of several ranks, none today, would show one a rank). Removing
  one renumbers the rest; reordering is removing and placing again. After a removal a talent
  that opened from the removed one moves behind the talent that holds it up now, so the
  numbers stay an order a load can take. The numbers are plain: nothing marks which talents
  the points held would reach.
- **Grand Theorems** preview the plan: a Theorem lights when the plan's own capstones give its
  Axioms, a left-click adds it to the plan with its number, and a right-click takes it out
  (planner mode only). Axioms held from Earth Tech do not count in a plan, so a saved plan is
  legal in any timeline.
- **Save** ("Save plan as") saves the plan as a setup of any size, an empty one too; Overwrite likewise. **Load**
  pulls a saved setup into the plan to edit and does not change the real talents. A setup that
  is not a legal tree in its own order (an imported one) is read as one: its talents in
  order, one moved later when the talents that open it come after it, and what the tree can
  never take left out. A Theorem the setup paid for with Earth Tech's Axioms is left out too;
  the hint line says how many talents a load left out.

Scripts: the checkbox is `#cortex-planner`; a placed node carries `data-plan-number` on its
`.cx-plan-num` badge, a planned Theorem on its plaque; the root carries `data-planner`.
