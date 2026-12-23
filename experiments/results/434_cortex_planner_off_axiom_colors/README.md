# 434: planner mode switches itself off, Axiom marks in full color, the hint text

Three Cortex view changes (Matt, Dec 21). UI only: no rule or content number moves, and
`RULES_REVISION` stays 166. Matt's screenshot: `20261221_cortex_1.png` in
`C:\Code\gdrive-sync\helium-hustle\screenshots\feedback\`.
What the view shows now: [docs/ui/cortex.md](../../../docs/ui/cortex.md); the rulings:
[docs/rulings/cortex-view.md](../../../docs/rulings/cortex-view.md).

## What was built

1. **Planner mode switches itself off** (`plannerAway` in `web/src/ui/cortexPlanner.ts`,
   called by `App.tsx` on each render) once the Cortex is not the open view and the speed is
   above 0. The plan was already kept when the box was unticked; nothing about that changed.
2. **Axiom marks.** The fade was 408's (`.cx-stud-dim`: opacity 0.25 and 60% gray on a
   plaque's top diamonds for a branch with no free Axiom); before it the studs were always in
   full color, and that look is back. A glow (`.cx-ax-glow`) now carries the state. The
   surfaces, and what each was before:
   - a plaque's top studs (faded when not free);
   - a plaque's cost-line diamonds (all dark gold, whatever the branch);
   - the Available Axioms box (in color already; its marks now glow, since it lists only
     free ones);
   - the core (one dark diamond and a count; now a diamond a branch, then the count);
   - the five capstones (diamond and rings faded while locked; the corner badge of an owned
     one gold). The glow is on the diamond and the badge; the halo still says owned, as on
     every talent (Matt's answer to this item's question, after a first build that put the
     glow on the halo);
   - the two hovers that draw an Axiom: a capstone's tooltip line and the Axiom hover card
     (a text "◆" in an ink-mixed color; now the drawn diamond in the branch color). The card
     also counts the plan's Axioms in planner mode, where it read the real ones before.
3. **The hint box** reads the new text; `cortex.help_planner` is unchanged.

## The done-when, checked

`check.mjs` (against `vite preview`, the `act2_timeline4` checkpoint, 1600 × 900), 43 checks,
all passing:

- With planner mode on and three talents planned: paused on another panel and back, the mode
  is still on; a day played with the Cortex open, still on; a day played on another panel,
  then back: the box is unticked, the real tree is drawn and the real talents are unchanged.
  Ticking the box shows the same three, numbered as placed. Clear plan empties it.
- After a respec's retirement (no talents, no Axioms): all 40 marks are in their branch's
  color at full opacity, none glowing, in both themes.
- With Logic bought whole (one free Logic Axiom): the marks that glow are exactly Logic's, on
  the studs, the cost diamonds, the box, the core and the Logic capstone; every other mark is
  full color and flat.
- In planner mode an empty plan lights nothing though the real tree holds a free Logic
  Axiom, and a plan with Logic whole lights Logic's marks.

- A capstone's halo follows its state in every case above (on for the owned Logic capstone,
  off for the four locked ones), never its Axiom; its rings never glow.

Not checked by the script: an owned capstone whose Axiom is spent (halo on, diamond flat: the
same two conditions, read apart), a stud's glow on a learned Theorem (the code path is the same
class, `have || works || free`), and the Axiom hover card's diamond (a capstone's tooltip
mark is checked: Logic's glows, Serenity's is flat).

## Known weak spot

The Logistics diamond on the core is orange on the orange orb: it reads by its dark outline
(a light one while it glows), less clearly than the other four.
