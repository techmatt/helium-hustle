# Rulings: line results, breaks and the program tabs' lights

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [programs-panels.md](programs-panels.md) (517): what the page shows of a run: each line's
result this pass, the breaks, the tabs' lights and processor counts.

- **Line results this pass (Matt, Dec 20; 413).** Each executable line keeps its most recent
  result this pass: **success** (it did its job; a build or buy already at its `up to` target
  counts; 417: a `buy` that bought none because already full), **partial** (a Sell or Buy
  that did only part of its count; 417: "partial: bought 1 of 3, at cap",
  [programs-blocks.md](programs-blocks.md)), **failed**
  (unaffordable, locked, refused: whatever the rules call a failure); not run yet this pass,
  none. Blocks that never fail (`if`, `while`, `until done`) get none of their own; inside
  Until done each pass overwrites the results of the lines it re-runs. All clear when the
  pointer wraps to the top (and on a load or reset), but the visible notes (543, below). Display only: never saved, never
  changing the sim. Shown by tinting the row's existing ⠿ drag handle (green success, amber
  partial, red failed, its usual grey with none), its hover the reason; no new elements, borders
  or columns, so no row changes width; the orange current-line border and pink can't-run
  background stay.
  *The whole row says it (Matt, Dec 23; 468):* the row's own hover, in the right column and in Blocks,
  gives the same last result this pass and its reason ("Failed this pass: no Mass Driver
  built."), at every speed; a line not reached, "Not run yet this pass." (543: unless its note is kept); Text's gutter and
  notes the same. A failure gives its real reason, never "couldn't run". *Matt, Dec 23
  (468, amendment #17392):* a block line's row says its last check ("Last check this pass: true."), its handle
  still grey; after a reload every row reads "Not run yet this pass." until its line runs.
  *Matt, Dec 20 (413's design question, both as asked):* the wrap marks the pass over and the next
  day's step clears it, so the finished pass shows whole while the pointer waits at
  the top (cleared at the wrap itself, the last line's result would never show); Restart,
  Reset, a load and a reloaded save clear at once. Partial is any repeated command line whose
  pass ran some runs and not others (430: also one day's runs, some doing something, some failed or
  skipped); a run the tab light counts neither full nor failed (an
  output past its cap, no pad ready, a `load` held back) is amber "skipped"; a `pick` or
  `fund` waiting is success; a locked line passed over is red "failed: locked (...)".
- **A line's visible note stays until the line runs again (Matt, Dec 28; 543; replaces 413's clearing at
  the wrap for these notes).** A failed, partial or skipped line's note ("failed: needed 20 Titanium, had
  19.5") stays until that line runs again: the same trouble only updates its text, with no blink in between; a
  success clears it. It survives the wrap and each round of an `until done:` or `while` block. An edit
  to that line, Restart, Reset, a load into the tab and a new run clear it. Full strength on the
  day it happened, softer after that but still clearly readable. The same wherever a line's reason shows without hovering:
  Text's notes and the rows' slot in Blocks and the right column; no row changes size. The dots,
  tints and current-line marker keep showing the last day. Hovers agree with the note ("Failed on an
  earlier pass: needed 20 Titanium, had 19.5."). Above 10x a line that failed and then succeeded
  within the redraw shows none. *Matt (543, amendment #19903):* a partial line's note is amber
  ("partial: bought 1 of 3, at cap"), in the rows only where its reason is a shortage; a build's reason keeps the
  "have N" slot meanwhile, "Have N" in the hover. *Defaults (543):* a change to its count is an edit,
  its indent or blank lines are not (its hover and handle still tell this pass's result: 458); a repeated
  line's day all in full clears the day before's; a line jumped keeps its note; a locked line shows its lock
  instead, and passing it over drops the old note; a line skipped with no note before (no pad ready, a load held
  back) still has none; a reloaded save has none until its lines run.
- **Breaks (Matt, Dec 20; 416).** *Break on load failure:* a global setting in Menu →
  Settings, on by default, kept with the other settings. A `load "<program>" into <tab>`,
  `load {lines} into <tab>` or `load talents` line whose result is failed (red, 413) triggers
  it (a `load talents` before the Cortex is open is a locked line, skipped free with its passive note, not a failure:
  Matt, Dec 27; 532), and so does a load into a tab held back by that tab's unsaved edits (Matt, Dec 21; 441:
  the line stays amber and done, play unchanged); no other amber skip does, nor any other
  verb's failure. Once per line: after a break the same line doesn't break again until that line or
  its program changes, or the run restarts; a held-back one also once that tab's unsaved edits
  are gone (saved, discarded or otherwise) and new ones hold it back (441). *`breakpoint` (amendment #15805; named `break` until 463):* a Control Flow line,
  text `breakpoint`; free like a note (never the day's line, so it never shifts timing); fires at the end of any
  day a program passes it, whatever the setting (its card: "pauses the game at the end of any
  day a program passes it", Matt, Dec 20; 429); allowed inside `load {…}` braces, named on
  the inline load's card (Matt, Dec 20; 429). *Either break:* pauses the game (as Space would); opens
  Programs on the tab holding the line, scrolled to it, the line highlighted as the current
  line, a load's reason beside it; a notice at the top, "Paused: load failed —
  <reason>.", "Paused: load skipped — Program B has unsaved edits." (441) or "Paused: breakpoint",
  no link to Settings. Never in sims or headless runs; still
  with Autoplay on. During a space battle (Space locks its view) it pauses at once and opens
  Programs when the battle ends. Neither touches the hands-free marker. *Defaults (416):* the
  page pauses at the end of the day the line failed or was passed (the engine plays whole
  days); a jump or the autopilot never breaks; the once-per-line memory is the page's, so a
  reload, a loaded save or a new career breaks afresh; the highlight lasts while paused on
  it and, at a `breakpoint`, the tab's lines are unchanged; a break opens Programs in the mode last used (Text
  frames the line too); the pause is no player speed change, so a Text draft is not applied
  (391). A `breakpoint` firing never breaks a hands-free run; adding or
  removing one after day 0 is still a program edit that ends it, no exemption (Matt, Dec 20).
  *Defaults (441, staging questions unanswered):* the notice names the tab "Program B", as its
  light does, without its Library program; a line's failures and its held-back skips are
  remembered apart, so it may break once for each; on one day a failure breaks before a
  held-back load, and either before a `breakpoint`.
- **A load that broke runs again once it is fixed (Matt, Dec 31; 645).** As the game resumes from a break on a load, the
  program runs that line again on its next step if the line was changed while paused, or is unchanged and would work now (its program
  saved or renamed, the edits that held it back saved or discarded, its variable set right). Else play goes on: resuming
  with nothing fixed is how a player skips the line. A changed line that still fails breaks again, with its new reason; an
  unchanged one that wouldn't work is never retried, so a break can't repeat by itself. The retry costs its
  day and undoes nothing of the failed one; that line alone runs, wherever it stands, and the lines after it follow as they would
  have. Programs that broke on one day each go back to their own line. None if the line was deleted, its program replaced, cleared or
  loaded over, or restarted, or a new run began. Once the line will run again the notice reads "Fixed: this line runs again when
  you resume.", and goes back if the fix is undone; no new button. It is an action in the game's record, and no program
  edit, so it leaves a run hands-free. *Defaults (645, staging questions unanswered):* a reload forgets it with the break;
  a load made another line runs if that takes a day (no block line, note, other free line, locked line or one that doesn't
  read); typing over the line or its name changes it, but emptying the line in Text deletes it once that applies; a debug jump
  retries nothing and ends the break; a held-back load's notice changes likewise; both stay up through other actions until play goes on,
  unless closed; the line stays framed through edits.
- **Program tabs at a glance (Matt, 2026-11-26; from programs-editor.md, 402).** Each of the right column's program tabs
  shows its processor count beside its letter (`A ⚙2`); a tab with none shows just its
  letter, dimmed. A tab with processors has a status light left of the letter, judged on
  the last day played, by its runs (430): green, every run in full; yellow, some runs were short, failed
  or skipped; red, nothing useful ran (empty, no runs today, every run failed, or a line
  that doesn't read); yellow too on Program A while its unsaved edits hold the startup program back (549). Its hover says why ("2 processors · 6 of 8 runs in full · Buy
  Regolith: needed 10 Credits, had 4"). The engine judges it (the view's `status`, from a per-day
  tally of runs); the open tab's "N assigned (M free)" line stays. *Defaults (114):* skipped
  is an output that would pass its cap or `load`/`launch pads` with no pad ready (another verb with its goal
  met is done, in full; so is `load pads` with no good over its reserve, 561); a
  failed run is short (no command runs part way); a locked line or a processor not running (Data Centers unpaid)
  makes it yellow too; no runs (also before the first day with processors) is red; an
  edit keeps the day's tally; the hover names the first line in trouble, in line order (581: failed or skipped,
  then locked, then the two below). *Default (393, replacing 114's "counts as run"):* every pad line with nothing to load or
  launch is that skip, the old command lines too (but 561's at its reserve, above). *Matt (561, amendment
  #20569):* a pad line short of energy or propellant is that skip too, not a failure, and the light's hover and
  the line's result name what was short ("Load Pads: needed 20 Energy, had 12"; 581, *default:* was "short on
  energy"), not "no pad ready". *Matt (651):* so is a Launch Pad's unpaid upkeep, when a pad
  the line asks for would have been ready but for it; *default:* to `launch pads`, a full pad short of energy or
  propellant too is ready. *Defaults (561):* no
  note beside a line that only skipped, as with no pad ready; pads left full after a launch that ran are not named.
  *Default (293):* `pick` on a row not reached yet is gray "skipped", counted in full and
  not named as trouble in the hover.
- **One reason, everywhere (Matt, Dec 30; 581).** Why a line was skipped, locked, failed or fell short is one
  reason in the same words wherever it shows: the light's hover, the row, its handle, Text's gutter and
  notes. The engine sends it, and the short form for a place with little room; no place words its own.
  It says the most specific thing known, naming what is missing and the amounts ("you have 3 pads, and this
  line asks for 5"). What a line does, when it is done and what the colors mean are unchanged. *Matt, Dec 30
  (587):* the light's hover never names a line skipped by an `if` (or an `else`, `while`, `continue` or `break`), since
  that is a program working as written; the row, its handle and Text still say why it was skipped. *Defaults
  (581, staging questions unanswered):* the light's hover also names a line short of its count, though the light
  stays green; a refusal shared with a panel's notice ("no
  Mass Driver built") keeps its text in the engine.
- **Processors on the Programs view's tab row (Matt, Dec 20; 418).** Each Programs-view tab
  ends with the right column's badge (the same ⚙N and styling, one component): "● Program A
  (PhaseB) ⚙1"; a tab with no processors shows none, as on the right. The open tab's "N
  assigned (M free) − +" control (the right column's, reused, its ", R running" note too) sits
  on the tab row beside Restart and changes that tab's processors. Only the tab row changes:
  program rows don't reflow; in a narrow bar the tabs wrap, Restart and the control stay on
  one line (amendment #15873).
