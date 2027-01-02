# Programs: the startup program

The saved program every run starts on. Split from [programs-verbs.md](programs-verbs.md).
Rulings: [rulings/programs-startup.md](../rulings/programs-startup.md).

## Startup program

**A run that starts with it** (564; `Run.startup_loaded`): the startup program loaded into Program A at
the run's start, or, on the run's first day (day 0), any step by hand left Program A holding it as saved, with no Text
draft over it (Matt, 573; `programs::settle_start`): its edits saved over it or undone, a Load (a "New game from…" start's
is one), a new Startup mark. An emptied Program A holds nothing. Only a load into Program A or a changed mark that leaves it
not holding the program takes that back; an edit or a load into another tab (570) doesn't. A program's own `load` line is no
step by hand. From day two on nothing changes it. The quests Letting Go and The Base Runs Itself ask for it, in a run begun after they open (595; [events-conditions.md](events-conditions.md)).

With Metaprogramming researched, the player may mark one saved program as **startup**
(`Career.startup`, a library slot; absent while none; action `set_startup {loadout}`, null
clears; refused before Metaprogramming or for no such slot). The mark is kept through retirements
and a timeline's end; renaming its slot keeps it, deleting its slot clears it, deleting an
earlier slot moves it up with its slot.

At the start of every run (`timeline::run_start`, a new run's step 13 in
[career.md](career.md): after a retirement, a fall or a won timeline alike) with Metaprogramming, the startup program loads
into the first tab (Program A), as `load_loadout` does (a load the tab can't take leaves it as it
was). **Never over unsaved edits** (549, Matt; `programs::load_startup`): while Program A has some (395's, a Text
draft included), it keeps and runs its own lines, and its light is yellow with "Program A has
unsaved edits" from the run's first day until it has none (saved, loaded over, cleared or edited
back: `Program.startup_held`); a program failing every run still shows red, with that reason too. Unsaved lines that are the startup
program's own, with no draft over them, aren't held back, as for a `load` line. With none marked, Program A runs what it
holds. A start that left it out is the view's `startup_missed`
(667; `loadouts::startup_missed`): `unsaved` while `startup_held`, or `refused` when the tab couldn't take its lines (`Run.startup_missed`), until something is loaded there, the
tab holds the program after all or another is marked; else null; the page's red notice says it ([../ui/programs.md](../ui/programs.md)). The Retirement panel lists the startup program only where it will load. Processors are as in any new run (436: one on Program A, the rest free,
[programs.md](programs.md)), so a startup program that wants more takes them with its own
`assign processors A <N>` line, its first, say; its lines take their days like any program's. The view's `startup` and `meta_open`; the Library's Load/Save list shows a
Startup button per saved program once Metaprogramming is researched and a "startup" tag on the marked
one.

**The mark is the Program library's, not a save's** (435; the web client's doing, the
engine's rule above unchanged). The page keeps the marked slot beside its library copy
(`hh.library.startup`; `store.ts` `keepStartupMark`) and, on every game it loads (any
slot's, a checkpoint, "New game from…", a backup's game),
sends one `set_startup` when that game's mark differs. So the program chosen last stays
the startup program, none included; what the loaded run's Program A holds stays at least until the
next run's start, but for a **"New game from…" start** (476: Act 2 start, Mid-Act 2, Act 3 start): as it opens, before its first day, the page loads the marked program into Program A
by one `load_loadout`, the Library's Load (the tab counts as saved); all three own
Metaprogramming (563), so its lines run; with none marked,
Program A stays as the start has it. A loaded game with no Metaprogramming takes no mark (the action is
refused): the page's waits, its Library row still tagged and able to unmark it, moved with
the library as the engine moves its own (`startupMark.ts` `markAfterChange`), and is sent
once it is researched. In a game with Metaprogramming each change to its mark is copied to storage
at once, the live autoplayer's too. A game that refuses the stored library keeps its own
mark with its own library, the stored pair set aside (`hh.library.startup.refused`). The mark in the files: [ui/saves.md](../ui/saves.md).
