# 615: which red lines have a click-to-fix

The rule: [programs-text.md](../../../docs/rules/programs-text.md), *Fixes*. The browser check: `check.mjs`.
Every fix is offered only when the line reads with it, so a row under *With a fix* still has none when
something else in the line is wrong.

## With a fix

| Typed | The message | The fix |
|---|---|---|
| `SET X = 1` | no SET: write X = 1 | `X = 1` |
| `reserve = 1` | a variable's name is in capitals | `RESERVE = 1` |
| `list = [1, 2]` | a list's name is in capitals | `LIST = [1, 2]` |
| `load pads 100` | a number to keep in reserve goes after above | `load pads above 100` |
| `sell cloud compute 10` | a repeat count goes first | `10x sell cloud compute` |
| `fund humanists up to 2` | an ideology is funded up to a rank | `fund humanists up to rank 2` |
| `var LIST = [1, 2]` | a list takes no var | `LIST = [1, 2]` |
| `if land < 5` | land reads as free land | `if free land < 5:` |
| `if not cutter complete`, `if cutter researched`, `if class d theorems complete` | not goes after the name; write ... complete, or researched | the clause as the message gives it |

## Names a form, no fix

| Typed | Why none |
|---|---|
| `if processors < 2` | Two forms: `total processors`, `free processors` (Matt: no fix) |
| `x = 1` | `X` is no variable's name either: a name takes two characters |
| `set pads titanium`, `set pads titanium up to 3` | The message gives two forms, or the number is missing |
| `launch pads above 100` | `above` belongs to `load pads`: which was meant isn't known |
| `assign processors B all - 1` | The message's line is an example, its tabs not the player's |
| A colon on a line that opens no block; `idle # note` | The message names a rule, not a line |
| Any message with a `<placeholder>` (`run smelter`: `run <building> <N \| all>`) | What fills it isn't known |
| `if foundation grant completed > 1` | `complete` takes no comparison, so what the number was for is lost |
| `if class d theorems researched = 1` | The same |
| A `var` line below another instruction | It has to move, not change |
| Anything in braces but a variable's misspelling or a missing variable | The message is about the line inside |
