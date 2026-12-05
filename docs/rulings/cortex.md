# Rulings: the Cortex, Insight and Introspect

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
A new part (223). The rules as built: [rules/cortex.md](../rules/cortex.md); the mock it grew
from: [ui-views.md](ui-views.md), *Cortex mock*.

- **The Cortex is real, its talents placeholders (Matt, 2026-12-03; 223; the design doc's
  Cortex and Long arc tabs).** Phase 2's F: the tree's shape kept, every talent a boring
  placeholder; talent contents come later, from Matt.
- **Introspect (Matt).** A program instruction: one processor step, a small Insight yield, an
  energy cost. Its rate comes from how many processors point at it, so it competes with
  programs.
- **Insight is the raw resource (Matt).** Talent point n costs a·rⁿ Insight (placeholders; the
  mock's a = 10, r = 1.15 are fine). Talent points are a function of total Insight: spending
  them never consumes Insight, so respec is free. Each node costs 1 point per rank.
- **Humanist rank multiplies Insight yield (Matt;** placeholder +2.5% per positive rank).
- **Loadouts (Matt).** The Cortex setup is part of a loadout (the same loadouts programs use),
  with free respec between saved setups.
  - *(default, 223)* A setup is saved into a library slot by its own action (`save_cortex`) and
    loaded by its own (`load_cortex`); loading a program (by hand, the `load` verb or the reset
    plan) never changes the Cortex, and saving a program over a slot keeps its setup. A setup
    that doesn't stand with the points held now (after a fall) is refused whole, not trimmed.
- **What carries (Matt).** All Insight is kept across retirements; a retirement never touches
  the Cortex. A fall resets the Cortex and Insight. A third timeline record (beside credits and
  ideology, same strip) carries f × the best timeline's Insight into each new timeline, f
  starting at 5% (placeholder, in config; later Earth Tech upgrades raise it).
  - *(default, 223)* "The best timeline's Insight" is the Insight held when it ended, the
    carried share included.
- **The unlock (Matt, Dec 5; 258, replacing 224's Society row).** The first completion of the
  Artificial Cognition global project (Act 2's quest 2.2) opens Introspect and the Cortex for
  good, kept through falls. The project is back every later timeline; rebuilt, it boosts the
  Cortex for that timeline (placeholder: Insight +25%). ([act2.md](act2.md), *Act 2's main
  quest line*.)
- **Shape (Matt).** The tree keeps the mock's shape and grammar (five sectors, forks, split
  "Pick one" sockets, bridges, end nodes granting Axioms, Grand Theorems bought with Axioms,
  story gates).
- **Placeholder effects, kept cheap to remove (Matt).** Every node, bridge and Theorem has one
  generic effect, +N% to one stat from a short list of multipliers the engine already has, all
  from one data table labeled placeholder (`content/cortex_effects.json`), so real talents
  later are a table edit, not a code removal. Story gates stay locked.
  - *(default, 223)* The list: Insight yield (a new key, the one stat the engine lacked), boredom
    growth, Solar Panel energy, Research Lab science, launch pay. Each sector leans on one
    (Serenity boredom, Logistics energy, Logic Insight, Rhetoric launch pay, Vigilance
    science); talents' old mock texts are gone, the name kept.
- **The view (Matt).** The Cortex mock becomes the real takeover view, keeping its look, wired
  to the engine's state; Insight shows in Resources with an "Insight to next point" meter.
  *(default, 223)* Its left-column button shows once the unlock is done; the debug grants of
  Insight show only with Cheats on; the old debug toggles (the mock's button, story beats) are
  gone.
- **Switching (Matt, 2026-12-03; 224).** A newly spent point works at once; removing a
  talent marks it pending: it stays active until the next retirement and its point returns
  only then. The player can queue a whole new build any time in a run (removals plus
  additions funded by the points they will free); it applies at the retirement, no pausing.
  Re-adding a pending talent cancels its removal (no new payout). A fall wipes the setup as
  before. Start-of-run talents pay when bought, at most once a run. The view shows pending
  removals and additions. *(defaults, 224)* A split's switch, a respec and a loaded setup
  wait for the retirement too; a Theorem is learned at once when the working setup has its
  Axioms; the placeholder start-of-run talent is Bulk Orders (+50 credits, regolith, ice and
  titanium a rank, beside its +5% Solar Panel energy). Its grant is granted as starting
  credits are, not counted as credits earned (Matt, Dec 3; 234).
- **The generalist (Matt: a plain rule with its reason).** *(default, 223)* Two rows in its
  table: Introspect (once open) on about a quarter of the
  earning steps (3 beside the earner's 10), and points along Logic, Serenity, Logistics then Rhetoric, each to its end, with a
  Grand Theorem whenever its Axioms are free.
