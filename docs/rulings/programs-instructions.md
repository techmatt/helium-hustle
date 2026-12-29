# Rulings: the instructions panel and pickers

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs-editor.md](programs-editor.md) (426): the All instructions panel and
what the editor's option lists hold. The editor itself: [programs-editor.md](programs-editor.md).
The panel's hovers and the right column: [programs-panels.md](programs-panels.md).

- **"Show all forms" (Matt, Dec 26; 509).** The list shows one entry per instruction, in its
  simplest useful form. A checkbox by the filter, **"Show all forms"**, off by default and
  remembered, adds the longer forms, each indented under its instruction, nothing else moving:
  the `fund` lines with an amount, on one resource and `up to rank K`; `research cheapest`, and
  `research cheapest below N` (Matt, Dec 27; 523); the
  several-tab `assign processors`; `load {…}` and `load {}`; the two list lines under `<variable> =
  <value>`; `timeline var` and `forever var` under `var <NAME> = <value>` (Matt, Dec 27; 527); `else if` under `if`. Short options that fit on the line stay (`[up to N]` on `build`,
  `buy land`, `set pads`; `[good]` on the pad lines). `<tab | this>` is `<tab>`, the hover explaining
  `this`. **The filter searches every form, box or no box.** Each form has its own hover; completion
  and errors know them all. `else`, `else if` and `break` still show only where they'd read at the
  cursor; `fund <project>` inserts the plain line, the longer form `max`. *Defaults (509):* `focus
  <track>, <track>` is a longer form too (Matt, Dec 29; 560: and `prioritize <good>, <good>`); remembered per browser.
- **All instructions panel (2026-11-23; compact, Matt, Dec 11, 334).** Right of the program
  in both modes, the one place to add there (Blocks has no Add bar, nor since 348 the right
  column): a click adds a line in Text, a block in Blocks, below the caret's or selected
  row. **One entry per instruction shape**, grouped as Commands; Build; Pads; Buildings
  on/off; Timeline; Research and projects; Metaprogramming (Matt, Dec 14, 359: `load`,
  `assign processors`, `set speed`, `retire`; 360: `load talents`; 452: listed once that research is owned); Control flow, in **two columns** (359)
  where the window is wide enough that no entry wraps, else one, 1280 included (Matt, Dec 26, 509; with "Show all forms" on, by the longest form shown): the editor keeps its width and the text its size.
  **Optional parts in brackets** on the one entry (359; labels are terse shorthand, the line
  inserted the full form, Matt, Dec 14: `set pads <good> [up to N]` inserts `up to 2`): `build <building> [up to N]`,
  `pay atlas [N%]` (Matt, Dec 14; 360: `if` and `while` without
  "[and | or …]"; `load "<program>" into <tab>` and `assign processors <tab> <N | all>` (393: no "spare"), no word "program");
  `while ...`, `continue`, `breakpoint` and `#`, with `else`, (438) `else if ...` and (463) `break` only where legal at the cursor, so the list doesn't grow with content;
  commands stay concrete, but for Buy and Promote, one shape each (`buy <resource>`,
  `promote <good>`, 351). A shape inserts its line filled with defaults, the player picking
  the rest in the row's dropdowns (Blocks) or words (Text). **A filter box** at the top
  matches things by name and inserts them filled in ("solar": `build solar panel`). Only what the player can use right now: nothing locked
  (no amber entries; 2026-11-23, replacing 070's amber default); a locked choice picked in
  a row is amber. Hover: beside the list, never over the hovered line, the note "Insert
  below the cursor" and the entry's card, kept on screen (420, 424: a shape's is its verb's text
  card, a filled-in line's the live panel card: [programs-panels.md](programs-panels.md)). Click: a new row below the cursor's line with its indent, cursor
  moved there; an `if` adds an empty indented line with the cursor on it. Spec:
  [docs/ui/programs-instructions.md](../ui/programs-instructions.md). *Defaults (334):* a shape names its first thing,
  preferring one usable now (a building or research affordable, a part reached and
  unpicked); counts and amounts 2; `send science` at the funnel now; `if` at `> 0`;
  `while credits < 1000:`; the filter matches every typed word, a thing by its name; Enter
  inserts the first match. *Defaults (070, 311):* `if` and `while` go in at the cursor
  line's indent (one deeper under a block line; blocks nest since 311), `else` and (438) `else if` at their
  `if`'s (the deepest that reads), and each gets a body line too; an empty cursor line is
  filled in place. *Defaults (293):* `run <building> <N | all>` names buildings with upkeep (376:
  every one unlocked this career, an owned one first);
  the **Timeline** group holds `set mass driver <good | no cargo>` once a Mass Driver is unlocked (376:
  at any point this career) and,
  with Metaprogramming and a timeline running, `focus`, `pick` and `send science`; the
  hovers of their filled-in lines are the Mass Driver's card and small text cards (the
  track, the row and whether reached or picked, the funnel). *(360)* `load talents` is a Metaprogramming line.
  **Load with an empty library (Matt, Dec 17; 391):** `load <program> into <tab>` and
  `load talents` are listed (here and in Blocks' pickers) whenever their feature is open
  (unlock gates unchanged), even with nothing saved; then the name dropdown holds one entry,
  "<no saved programs>" / "<no saved talents>", and a line left on it does nothing and is
  done (never stalls `until done`).
- **Blocks' dropdowns under headings (Matt, Dec 18; 402).** Build, Research and Fund list
  their choices under their panel's section headings, in its order (Buildings' categories,
  Core and Capacity first; Research's categories; Projects' Global, Ships, Forever), a
  heading only where its group lists something; which items show is unchanged; Text is
  unchanged. *Default (402):* command lines get none (the Commands panel has no sections;
  Buy's and Promote's targets are already their own dropdowns); `cheapest` stays on top.
- **Pickers list everything unlocked this career (Matt, Dec 15; 376).** Goal: design
  programs before things are available right now. Every option list in the editor (Blocks'
  dropdowns for build, run, research, fund, buy, set pads, focus, pick and the like, and the
  instructions panel, Text's autocomplete) lists everything unlocked at any point this
  career, not just what is available now; in Blocks one not available now is grayed but can
  still be chosen. At run time a line naming one not available now is skipped as the
  interpreter already treats a line it can't carry out (no new failure mode). The career's
  unlocked set is saved state; the "New game from…" starts fill it with what a player
  would have unlocked by then. **What a panel names ahead counts as known too (Matt, Dec 24; 495),** grayed
  though never open: a rank-5 milestone's project once the milestone is revealed (one still "??" adds nothing), an
  Earth Tech track its screen shows, a "Pick one" row's options once its name shows; a track the
  screen hides stays out. A `focus` line on a track not open is passed over as any locked line. *Defaults (376):* noted at each day's end and (386) each retirement (`Career.unlocked`:
  buildings buyable, commands unlocked, research shown, projects open, Earth Tech tracks
  open, resources shown), kept through falls; the reading lists count a resource shown
  earlier; a line's own kind still has to be open (program logic, Conditional Logic,
  Metaprogramming), only its named thing may be from earlier; "skipped" is the
  existing *Locked lines* pass-over (a building, command or research item not
  unlocked or shown this run; 405: a `fund` line whose project isn't open waits);
  the Act N starts are the debug checkpoints, whose careers are played, so their set is the
  player's own.
