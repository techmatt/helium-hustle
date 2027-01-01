# Program line results

Part of the `programs` module ([programs.md](programs.md): lines, processors, *Running*);
split from it in 430. All of it is display only: no rule reads it. The results of *This
pass* and *Kept* are never saved and never in a fingerprint; today's outcomes, the tab's tally and the
gutter's record (`Program.repeats`) are saved with the state, so a fingerprint holds them.

**Today.** Each line's outcome today (`state::LineOutcome`): it ran if any run
did, else as its last run went; a false `if`'s, `else if`'s or `while`'s body, and a passed `else`'s or `else if`'s, are
`jumped` (a passed `else if` has no outcome of its own, as an `else`). The tab's tally of the day (`StepTally`) counts runs: taken, in full, failed (the
tab's light: `view::programs::status`).

**This pass.** Each line's last result this pass (413; `state::LineResults`, the view's `results`),
from its runs this pass (`state::Runs`: a repeated line's over all its days; a run that did nothing
and is no trouble counts as `idle`, with why: at its cap, or at its reserve): success with
every run in full, failed with none that did anything and a failure (a locked line passed
over too), skipped with none and no failure (runs the tab's light counts neither full nor
failed), partial with some ("partial: built 2 of 3, needed 30 Regolith"; the view's `ran` of
`count`); none for an `if`, `else if`, `while` or `until done`, whose last check is kept
apart for the row's hover, as is a line passed over (468; the view's `passed`). (417) A `buy` with no room for one more
(its output would pass its cap) is success ("already full"; the view's `at_cap`), one that
filled up partway partial ("bought 1 of 3, at cap"). `warn earth` with the alert bar full is a success the same way
("Alert is full", 658). A Buy Energy
that bought only what fits (525) is a success. A move to the top marks the pass over;
the next day's step clears the results first (one that wraps while passing free lines goes on
into the new pass and clears them at once, keeping the locked lines it passed itself; an edit
wrapping the pointer past the end marks the pass over too). A failed `build` or `buy land` notes what it was short of, as a command does (a
price past its cap: that storage), and so does a pad line skipped short of energy or propellant (561; kept for
its pass over a repeated line's later days). (468) Any other failure keeps its reason as it failed, for the rest of the
pass (`LineResult.why`): no Mass Driver built, no timeline running, a load's ([programs-verbs.md](programs-verbs.md), *Load failures*). A `set pads` line that did what it could, its good still short of N, says why there too, though it is done (569). A repeated line's gutter record (`Program.repeats`) is by
day: a day failed when no run did anything and one failed, skipped when every run was
skipped at its cap, partial when only some runs did.

**The reason.** (581; `view::line_reason`: the view's `says`, a text line's `TextLine::says`, the
light's `status.tip`.) Why a line didn't do what it asks for is worded once, by the engine, and shown
alike by the tab's light, the line's hover, its handle, its dot in Text and its note; a row's slot
shows a short form the engine sends too (`Note.short`). Each sentence is a `Said`
(`said.rs`): a `content/panels.json` row (`line.*`, `light.*`) and what fills it; the client only fills
it (`web/src/said.ts`). It is the most specific of what is known, in this order: its lock ("locked
(requires X)"); what it was short of ("needed 30 Titanium, had 12", or "needs more storage for 30 Titanium
(it holds at most 20)"); a `buy` that filled up partway; the refusal's own words ("no Mass Driver built",
"you have 3 pads, and this line asks for 5"); a Launch Pad's unpaid upkeep (651), else no pad ready; an output with no room ("would add 5
Titanium, but storage has room for 2"). A line of several runs leads with how many did something. A line
passed over names the line that sent the program on ("the if on line 3 was false"; `state::Jump`).

The light names one line: the first that failed or was skipped, else a locked one, else one short of its
count, which doesn't change its color. It never names a line passed over (587).
After a reload only today's shortages are left to name, in the same words, by the light and the line alike;
any other trouble reads as its general sentence.

**Kept.** (543; `LineResults::kept`, the view's `kept`) The note beside a line: its last result
when that was failed, partial, or skipped as its output would pass its cap or a `pick` or `fund` waits. It
outlives the pass, and goes by the day: a repeated line's day all in full clears it. The
line's next run replaces or clears it, passing it over locked clears it, and a jump over the
line leaves it. In an edit it moves with its line, and goes if the line changed in anything
but its indent and blank lines.

**What it read.** (614; `LineResults::reads`, `LineSays.read`) Beside an `if`, `else if` or `while`: what each
clause compared the last time it was checked, in the reading's own unit, whichever clause decided. A `while`
is checked again as its body ends, and that check counts. A yes-or-no clause has none, a `% N` one its
remainder, and a reading with nothing to read "had no value". It is never written as equal to the number it was held against
when it wasn't. It outlives the pass and moves with its line in an edit; a change to the line, a restart, a load
into the tab, a new run and a reload take it away.
