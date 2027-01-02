# Which page covers what

Every page of `docs/` in a line, by what you are looking for. `rules/` and `rulings/` have their own
indexes, linked here. A new page elsewhere under `docs/` gets its line in this list
(`scripts/warning_checks.py`, *docs*, names one that has none).

**The rules as built**
- [rules/README.md](rules/README.md): the index of the rules pages, one a mechanic, and the content ids fixed in code.
- [tables/README.md](tables/README.md): the generated lists of talents, Earth Tech, achievements and ideology milestones.
- [rules-history.md](rules-history.md): each `RULES_REVISION`, newest first; older: [256-280](rules-history-256-280.md), [231-255](rules-history-231-255.md), [204-230](rules-history-204-230.md), [176-203](rules-history-176-203.md), [130-175](rules-history-130-175.md), [101-129](rules-history-101-129.md), [61-100](rules-history-61-100.md), [1-60](rules-history-1-60.md).

**Matt's rulings**
- [rulings.md](rulings.md): the index's game page; [rulings-growth.md](rulings-growth.md) boredom, ideology, the Cortex and Earth Tech; [rulings-battle.md](rulings-battle.md); [rulings-programs.md](rulings-programs.md); [rulings-tools.md](rulings-tools.md) the engine, sims, art and UI.

**Pacing and story**
- [principles.md](principles.md): balance targets, milestones M1-M14 and the judge.
- [scaffold.md](scaffold.md): the closed-form relations of clocks, boredom and run length; [scaffold-battle.md](scaffold-battle.md) scouts and the arrival, [scaffold-cortex.md](scaffold-cortex.md) talent points, [scaffold-targets.md](scaffold-targets.md) Matt's pacing targets, [scaffold-stretch.md](scaffold-stretch.md) a lever not built.
- [arc.md](arc.md) and [arc-act2.md](arc-act2.md): the design doc's beats, the quest that carries each, its status.
- [storyline.md](storyline.md): the story as the game tells it, and how to read the design doc.

**Text**
- [text-rules.md](text-rules.md): how every player-facing sentence is worded; [text-pass.md](text-pass.md): running a text pass and its tools.

**Screens** (the page's own docs: [web/README.md](../web/README.md); which file draws what: [web/SCREEN.md](../web/SCREEN.md))
- [ui/battle.md](ui/battle.md) the battle's model, [ui/battle-view.md](ui/battle-view.md) how it is drawn, [ui/battle-summary.md](ui/battle-summary.md); [ui/space.md](ui/space.md), [ui/ship-popup.md](ui/ship-popup.md) (a finished ship's popup); [ui/reserves.md](ui/reserves.md) the Projects page's Reserve panel.
- [ui/cortex.md](ui/cortex.md), [ui/earth-tech.md](ui/earth-tech.md), [ui/chorus.md](ui/chorus.md), [ui/timeline.md](ui/timeline.md), [ui/menu.md](ui/menu.md) (the splash screen, the Menu), [ui/saves.md](ui/saves.md) (slots, checkpoints, files, where each is kept).
- [ui/programs.md](ui/programs.md) rows, modes and the Library; [ui/programs-text-mode.md](ui/programs-text-mode.md) typing in Text, completion, a red line's fix; [ui/programs-hovers.md](ui/programs-hovers.md), [ui/programs-instructions.md](ui/programs-instructions.md), [ui/programs-variables.md](ui/programs-variables.md).
- [art/README.md](art/README.md): the reference looks kept in git.

**Changing the engine**
- [architecture.md](architecture.md): crates, invariants, `Fx`, config, modules, saves; [architecture-view.md](architecture-view.md): the view and its cost.
- [extending.md](extending.md): the files each kind of addition touches; [extending-programs.md](extending-programs.md): the same for the program language.
- [rules-changes.md](rules-changes.md): landing a play change, the pins, what moves which constant.
- [effect-audit.md](effect-audit.md): effects that change nothing or disagree with their text.
- [scenarios.md](scenarios.md): named starting states; [checkpoints.md](checkpoints.md): the Menu's saved careers.
- [build-machine.md](build-machine.md): build speed, profiling, disk, how the test lanes run.

**Simulating**
- [simulator.md](simulator.md): `hh-sim`'s commands; [simulator-ab.md](simulator-ab.md) one number, two values (`ab`), [simulator-measuring.md](simulator-measuring.md) reading balance, [simulator-humans.md](simulator-humans.md) human play logs.
- [experiments.md](experiments.md): grid reads, specs and measures; [experiments-costs.md](experiments-costs.md), [experiments-costs-careers.md](experiments-costs-careers.md) and [experiments-costs-battle.md](experiments-costs-battle.md) what a read costs and its recipe; [experiments-baseline.md](experiments-baseline.md) before/after reads.
- [farming.md](farming.md): many careers on remote workers.
- [seeds.md](seeds.md): the ledger of spent seeds; older: [seeds-5291-6548.md](seeds-5291-6548.md), [seeds-4595-5290.md](seeds-4595-5290.md), [seeds-0-4594.md](seeds-0-4594.md).

**The sim players**
- [agents.md](agents.md): the roster and how each looks.
- [generalist.md](generalist.md), the default: [growth](generalist-growth.md), [Insight, ATLAS and calendar](generalist-insight.md), [objectives a timeline, and Warn Earth](generalist-plans.md), [programs and prices](generalist-programs.md), [projects](generalist-projects.md), [research](generalist-research.md), [ships](generalist-ships.md).
- The expert: [author.md](author.md) its program, [planner.md](planner.md), [strategies.md](strategies.md), [strategies-search.md](strategies-search.md).
- [handsfree.md](handsfree.md): the hands-free benchmark; [handsfree-improving.md](handsfree-improving.md).

**Known bugs**
- [qa-findings.md](qa-findings.md) fixed rows ([older](qa-findings-older.md)), [qa-deferred.md](qa-deferred.md) left for Matt, [qa-wont-fix.md](qa-wont-fix.md). The checker: [web/QA.md](../web/QA.md).
