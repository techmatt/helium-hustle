# Programs: the library and the editor's lists

Part of [programs.md](programs.md): the saved programs a career keeps, how a tab's lines
stand against them, and the lists the editor offers.

**Loadouts.** The library (`Career.library`, kept across retirements) holds the saved
programs, as many as are saved (360: no cap), each a display name (trimmed, 1 to `loadout_name_max`
characters) and its lines. Saving copies a program's lines into a new slot or over one; a new
save under a name already held replaces the first loadout of that name in place (389: no
duplicate; duplicates already held, from an import, stay until deleted); loading replaces a program's lines with a slot's, as `set_program` does,
processors unchanged. Its `var` lines carry its variables' start values
([programs-variables.md](programs-variables.md)). A saved program keeps every line, locked, note and unparsed ones too, and its blank lines (492; not in its count of lines).

**Renaming** (620; `rename_loadout`, `loadouts::Rename`). A name another saved program has is refused (capitals count);
the same name changes nothing. The `load "<program>" into` lines that load the program under its old name
([programs-verbs.md](programs-verbs.md), *A `load` line's name*) take the new one: in every saved program, in every
tab (with the lines it was last saved with and those `undo_clear` puts back), in the code of `load {...}` braces, and
in a line kept as text that reads as a `load`. It is no edit: `Program.saved`, pointers, variables and a hands-free run
stand. A text a variable holds stays, and so does code in braces that a name with a double quote in it would break. A game saved
before the rename (a named save, a restart point) keeps the old name in its tabs' lines, which then name nothing. The page puts a Text draft through the same rule (wasm `renamed_draft`).
`rename_talents` does all this for a setup and the `load talents "<setup>"` lines.

**The order shown** (620, display only; the view's `library_order`): the startup program, then by name, capitals
aside, a number in a name by its size (Phase2 before Phase10). The Library and the `load` choices use it; slots, and
"the first" of two names, go by the order saved.

**Unsaved edits (395).** Each tab keeps how its lines stand against the library
(`Program.saved`): `never` loaded or saved, the `same` lines as last loaded into it or saved
from it, or edited since (`was`, with those lines). A tab has unsaved edits when it holds
lines and they are not the ones last loaded or saved (never-saved lines count, an empty tab
never, an edit undone doesn't; 492: a change of blank lines alone does). `save_loadout` from the tab and `load_loadout` into it (the
Library's Load, the startup program) make its lines the saved ones, and so does a `load`
line that finds them there already (446; 492: if only blank lines differ, a tab with unsaved edits keeps its
own and stays unsaved, 493: any other takes the load's); `set_program` and
`edit_program` are edits. (398) A tab also has unsaved edits, empty or not, while
`Program.draft` is set: the page's Text editor holds a draft of it not applied yet
(`set_program_draft`, sent when that changes; no program edit). The `load` verb never replaces unsaved edits
([programs-verbs.md](programs-verbs.md)), its inline form (410) and a load into `this` (442, the line's own tab) included; `load_loadout` always replaces (the page asks first, 620), and a run's
start loads the startup program over saved lines only (549, [programs-startup.md](programs-startup.md)). A new run's tabs
stand as they did; a new game's start empty, `never`.

**An emptied tab is a cleared tab (443).** An edit (`set_program`, `edit_program`), or a program's
`load {} into` line (491, which also sets its processors to 0), that takes a tab's last lines leaves it as if nothing was ever loaded: `never`, no source, no inline mark;
after an edit its processors and draft flag stay. What it took (`Cleared`: the lines, how they stood, their
source or mark) joins the tab's `Program.cleared` until a load that puts lines in the tab drops the list; a source in it follows the Library's
slots as the tab's own does. `undo_clear` puts one back ([programs-actions.md](programs-actions.md)).

**The editor's lists** (376, display only): every command, building, research item, project,
Earth Tech track and resource unlocked at any point this career (`Career.unlocked`, noted at
each day's end and each retirement (386) by `career::note_unlocked`, kept through retirements and falls), not only
what this run has; one not available now is `unavailable` (grayed, still choosable) and its
line is locked ([programs-locked.md](programs-locked.md), *Locked lines*). The instructions panel keeps a line whose only lock is its thing
from earlier this career (`programs::feature_locked` none).
Two kinds are listed before they were ever open (495), read from the state, not noted: a project a revealed
ideology milestone opens (`career::project_known`) and the parts of a
row the Earth Tech screen names (`earth_tech::row_shown`).
