# The Programs view: typing in Text

The Text mode's keys, completion and click-to-fix (split from [programs.md](programs.md) in 615, which has the
modes, the rows and the Library). Rulings: [rulings/programs-editor.md](../rulings/programs-editor.md). What
each word's hover says: [programs-hovers.md](programs-hovers.md). `TextEditor.tsx` unless named.

**Tab and Shift+Tab** (390). Over selected lines each gains or loses two spaces (`programEdit.ts`,
`indentText`); Shift+Tab also un-indents the caret's line; with no lines selected Tab types two spaces, or
takes a completion (below).

**Enter and Backspace in Text** (492; `programEdit.ts`, `enterKey`, `backspaceKey`): Enter keeps the
line's indent, a level deeper at the end of a line that opens a block; Backspace at the start of an indented
line's text goes a level back; both undo as typing. **An `else` lines up** (641; `elseLine`, `elseIndent`; `lineUp` here): the
colon ending an `else` or `else if <condition>` moves the line to the indent of the nearest `if` or `else if` above that is less
indented and not closed since (by a line no deeper, a note too). It stays where its indent, between two uneven levels, already
reads as the deeper one's `if` (656). Enter on one with no colon does so too: the new line, then the
colon if the line reads once lined up, then the move of both lines, each an undo step. A line once moved waits for a typed colon
(`lined`). Only a typed key counts: no paste, no instruction put in, no colon in a note or an open quote. **Colons**: the line last typed in gets its
missing colon once the caret leaves it (`leaveLine`: a key, a press anywhere), if the engine reads it, as
an undo step of its own; after an undo no line is due one until typed in. Lines put in
at once (a paste) get theirs on Apply, in one step, but the caret's line, on leaving it.

**Completion** (461). In Text, with the caret at a line's end and nothing selected, gray text
after it shows the rest of the word (`programComplete`, the engine's: [programs-text-help.md](../rules/programs-text-help.md),
*Completion*), asked for on every keystroke. Tab takes it, typed in as any edit, so Ctrl+Z takes
it back in one step; typing on ignores it; Esc hides it until the next key (the view stays
open); Shift+Tab un-indents as ever. It is drawn in the colored layer (`.te-ghost`), never in the
text area's value, so nothing copies, applies or saves it.

**A number being typed** (461) holds the paused auto-apply while the caret is at it
(`numberHalfTyped`: a repeat count and its `x`, an `up to`'s, a comparison's), so "1x" on the way to
"12x" is never applied; Apply is offered meanwhile, and leaving the number or the field applies.

## A red line's fix

(615, Matt.) Where the engine knows the one replacement for a red line (`programFixes`:
[programs-text-help.md](../rules/programs-text-help.md), *Fixes*), the notes column shows that in place of the
reason, underlined, as a button (`.te-fix`): the line as it would read, or "add var RESERVE = 0" for a missing
variable. (616) So does a line warned that nothing sets the text it compares with, in amber, a ⚠ before it. Asked for once
each time the text is parsed, and only with a red or warned line in it. A line with no fix keeps its reason or warning.

- **A click** (`takeFix`) types it in as any edit, so one Ctrl+Z takes it back and it applies as typing does. (With an
  added `var` line applied, then undone, the line still reads: the game holds the variable to the run's end, 527.) The
  caret and the scroll stay where they were, but for a start value nothing gives: its 0 is selected, to type over.
  A block line put right comes with its colon, so that no second step follows.
- **Its hover** (`helpText.ts`, `fixTip`): "Click to change this line to ..." and why the line is red; for a missing
  variable a short help box, *Add a variable*, with the line, how long each kind of variable lasts, and the reason last.
- **How long each kind lasts** is one text, the `variables.lasts_*` rows, in three places: that box, the hover of
  a line's `var`, `timeline var` or `forever var` ([programs-hovers.md](programs-hovers.md)), and the `var` cards of All instructions
  (`lifeLines`). Each leaves out `timeline var` before Act 2 (the view's `variable_lives`).

## Clear and its undo

**Clear** (443) empties the open tab at once, running or paused, a Text draft with it; the tab
then reads plain "Program B" and no row is tinted. In Text it deletes as typing would, so the
browser's own undo brings the text back, and the page sends `undo_clear` with it
(`TextEditor.tsx`, `drops`): the lines and source are back in the engine at once, running or
paused, any text never applied a draft over them. So does undoing a deletion by hand that was
applied. Blocks' only undo is Ctrl+Z (Cmd+Z), outside a typing field, on an emptied tab; it
also works in Text on a tab emptied in Blocks or before the view opened. A line added from All
instructions in Text goes in as typing too, so undo takes it back.
