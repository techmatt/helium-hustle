# Rulings: a program tab's unsaved edits and source

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs-editor.md](programs-editor.md) (426): what a tab holds besides its
lines, its unsaved edits (which a program's `load` never replaces) and its source Library
program. The Library's rows: [programs-panels.md](programs-panels.md); the
tabs' lights: [programs-status.md](programs-status.md).
The `load` line itself: [programs-meta.md](programs-meta.md).

- **A new run never clears a program tab (Matt, Dec 28; 549).** After every kind of ending (a
  retirement by hand, a forced one, a program's `retire` line, a fall, a won timeline, Act 1's end)
  every tab keeps its lines, saved or not, with its source program and its unsaved mark; an
  unapplied Text draft survives too. Still reset: processors (one on Program A, the rest free: 436),
  each program back to its first line with no pass results or notes, and run variables (527). The
  startup program: [programs-startup.md](programs-startup.md). *Default (549):* a tab's undoable
  clears (443) stay with it.
- **A program's `load` never replaces unsaved work (Matt, Dec 17; 395).** If the tab a
  `load "<program>" into <tab>` line names has unsaved edits (its text differs from what was
  last loaded into or saved from that tab; an empty tab never counts; text written from
  scratch and never saved does), the line does not load: it is done, the step only, and its
  own tab's light goes yellow with "<tab> has unsaved edits" (the "no pad ready" pattern); 441: the page may pause on it
  ([programs-status.md](programs-status.md), *Breaks*).
  Saving the tab to the Library, or a manual Load into it, clears the state, and the next
  pass loads normally. A manual Load from the Library asks once first (620:
  [programs-panels.md](programs-panels.md), *Load asks once*), since a stray press lost the edits. The
  state is saved with the game and goes wherever the tab's text goes. *Defaults (395):* a
  line loading into its own tab is held back the same way; a tab already holding the named
  program's lines is done as before (no yellow), and (446) saved from then on; an edit undone
  is not unsaved.
- **An unapplied Text draft counts as unsaved (Matt, Dec 18; 398).** A tab with a Text draft
  typed and not applied yet has unsaved edits for the load block, exactly as applied unsaved
  edits do, until the draft is applied and saved or discarded; the page tells the engine
  (`set_program_draft`). *Defaults (398):* told only when the clock can pass it unapplied
  (typed while running, a failed or held-back auto-apply; paused typing applies in ~300 ms);
  an empty tab's draft counts; a reload drops drafts (they live in the page), so the flag
  clears on load. *Defaults (399):* the Library's manual Load replaces an open draft too, asked first (620)
  (the editor shows the loaded lines); its Save applies the draft first.
- **A tab's source program (Matt, Dec 18; 402).** Each tab remembers its source Library
  program: a Load (manual, startup or a program's `load` line), Save and Save-as set it;
  deleting that program clears it; it is saved with the game (`Program.source`). The tab
  reads "Program B (BasicStart)" clean, "Program B (BasicStart*)" with unsaved edits (395's
  state, a draft included), a long name cut with "…"; with no source, plain "Program B".
  **Ctrl+S** (Blocks and Text; Text applies its draft first, as Save does) saves the open tab
  over its source, holding off the browser's save-page dialog; with no source it focuses
  the "Save Program X as" name. The Library's rows: [programs-panels.md](programs-panels.md).
  395's rule stands: another tab saving over the source leaves a clean tab clean. *Defaults
  (402):* a `load` line done because the tab already holds the program sets the source too
  (unless its source holds the same lines);
  a library imported from browser storage keeps a source by name; Cmd+S works as Ctrl+S;
  (429, 425's recommendation, approved) the key is the letter S on any layout, its place
  counting only for a non-Latin letter (Dvorak's Ctrl+O never saves).
- **Emptying a tab clears it (Matt, Dec 21; 443).** Once a tab's lines are gone (an applied
  Text deletion, the last line removed in Blocks), it is as if nothing was ever loaded: no
  source, no inline mark, no unsaved edits, plain "Program B", no Library row tinted. The
  saved program is untouched. Undo brings back the lines and the source (or inline mark) with
  them, standing against the Library as before. Text deleted by hand while the game runs
  stays a draft until applied, and a draft, empty or not, holds loads back (398). Accepted: a
  tab emptied and rewritten from scratch has no source, so Ctrl+S goes to the Save-as name;
  selecting all and pasting over the text never empties the tab and keeps its source.
- **Clear (Matt, Dec 21; 443).** A Clear button beside Restart, in Text and Blocks, empties
  the open tab at once, the game running or paused, an unapplied Text draft with it; no
  confirmation. The tab keeps its processors. Off when the tab is empty and has no draft. A
  program edit like any other (it ends a hands-free run). The editor's undo reverses it: in
  Blocks, Ctrl+Z reverses only an emptied tab (no full undo history: Matt, Dec 21). Undoing
  an applied clear while the game runs puts the lines and source back in the engine at once;
  only text never applied stays a draft (Matt, Dec 21). *Defaults (443):* the restored
  program starts at line 1; a load that puts lines in the tab ends its undo; the right column's Reset
  clears the same way.
