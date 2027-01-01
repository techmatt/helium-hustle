# Rulings: the Cortex's setups, switching and drafts

Part of Matt's standing rulings ([index](../rulings-growth.md): what **locked** and **default** mean).
Split from [cortex.md](cortex.md) (517): the Talents library, loading a setup in order, when a
removed or added talent takes effect, and changes made while paused. This page holds the
decisions. How each works: [rules/cortex.md](../rules/cortex.md), *Switching*, *Draft*, *Order*,
and [rules/cortex-setups.md](../rules/cortex-setups.md), *Talents library*; the panel: [ui/cortex.md](../ui/cortex.md), *The Talents library*.

- **The Talents library (Matt, Dec 14; 360).** Talent setups have their own library, apart from
  programs, labeled "Talents" in the Cortex, in the Programs view's Library pattern, but with Overwrite beside
  Load (395; 620: it stays here, though the programs' own row lost its Save). Loading is a free respec into the setup; loading a program never touches talents.
  No cap (the list scrolls). A program's `load talents "<name>"` line does what Load does
  ([programs-meta.md](programs-meta.md), *Metaprogramming lines*). *(defaults, 360)* The panel
  sits in the Cortex's left column above the Grand Theorems; the library is kept through
  falls and, like the program library, it is the player's, not a save's (396:
  [ui-options.md](ui-options.md)); a setup's name follows a saved program's rules. Saving under a
  held name replaces that setup in place, and saves are quiet (Matt, Dec 17; 389,
  392: [programs-library.md](programs-library.md), *Saving under a held name overwrites*, *Saves are quiet*).
  A rename works as a program's, and the `load talents` lines that load the setup follow it (Matt, Dec 31; 620:
  [programs-library.md](programs-library.md), *A rename follows into the lines*). *Default (624):* with Rename on
  the row, its count is the number alone ("12", "12 talents" on hover) and its buttons are narrower, so the name keeps
  some room; the column stays 312 px and the wheel where it was.
- **Talent setups are files on disk too (Matt, Dec 31; 621).** One Export libraries file a setup in `talents\`, with its
  own `old\`, so Import libraries takes a single one; "Open folder" on the panel's title line. The why and the rules are the
  programs' ([programs-library.md](programs-library.md), *A folder on disk holds every saved program*). *(default, 621)*
  A file is not rewritten because the rules revision it names is an older one: the setup in it is the same.
- **Ordered setups and loading (Matt, Dec 7; 290; Dec 20; 432).** A setup keeps the order its
  talents were taken in. One that costs more than the player has is not refused, by the Load
  button outside planner mode or the `load talents` line: it fills in order and stops when the points run
  out, so one saved plan serves at any point total. As points are earned it takes the next talent
  by itself. *(defaults, 290)* A hand take after a load appends to the list, a hand removal drops
  its entry, and a respec empties the list and ends auto-spending; saving while a list is
  loaded saves the whole list; the list ends with the timeline. *(default, 432)* Dec 20's "stops"
  and Dec 7's filling stand together: the load stops for now, and each point earned later takes the
  next talent; a Theorem, costing no point, is still learned as soon as its Axioms are free.
- **A plan says why its points sit unspent (Matt, Dec 30; 598).** His plan "Dreaming" stopped with 7 points free:
  an entry from before that talent became a "Pick one" named no half, and nothing on screen said so.
  Picking a half by hand now fills such an entry, and saving the plan writes the half. Old plans are not
  converted beyond that. What the screen says: [cortex-view.md](cortex-view.md), *The view*.
  *(defaults, 598)* An entry the tree no longer has a place for is skipped and not counted; a plan
  stuck behind a talent it doesn't list names the nearest one the player can take.
- **Planner mode (Matt, Dec 20; 432; Dec 21; 434).** A scratch plan on the tree, saved as a
  setup; it switches itself off: [cortex-view.md](cortex-view.md), *Planner mode*.
- **Switching (Matt, 2026-12-03; 224).** A newly spent point works at once; a removed talent
  stays active until the next retirement, and its point returns only then. The player can queue a
  whole new build any time in a run, with no pausing: it applies at the retirement. Re-adding a
  pending talent cancels its removal, with no new payout. A fall wipes the setup. Start-of-run
  talents pay when bought, at most once a run. The view shows pending removals and additions.
  *(defaults, 224)* A split's switch and a respec wait for the retirement too (a loaded setup
  takes what it can at once, 290); a Theorem is learned at once when the working setup has its
  Axioms; the start-of-run talent is Head Start. A Theorem learned while paused comes back by a
  right-click, as a drafted talent does (Matt, Dec 23; 461). Head Start's grant is given as starting
  credits are, not counted as credits earned (Matt, Dec 3; 234).
- **Nobody gains by switching talents just before retiring (Matt, Dec 31; 635): a standing rule for every later
  talent.** Matt does not want a game where that pays. Knowledge Exchange keeps working through the retirement gap, and that
  is safe: a removed talent works until the retirement and the new setup starts after the gap, so the setup that played
  the run is the one that works in its gap. A talent whose effect falls in or around the gap must keep to this.
- **Changes while paused are a draft (Matt, Dec 15; 376).** Goal: try out and undo Cortex
  choices freely while paused; nothing locks in until play resumes. A draft pays no grant and uses
  up no once-a-run limit (Head Start's), and undoing a pick made in the same pause refunds its point at
  once. Removing a talent committed before the pause follows *Switching*. Unpaused play is
  unchanged. The view marks the uncommitted changes. *(defaults, 376)* A draft opens on a
  Cortex edit while the player has paused (speed 0, no modal holding the clock); the next day
  played commits it, however it is played (Resume, a step, a jump); a retirement while paused
  takes the draft's build with the rest. The view's rates count nothing of a draft.
