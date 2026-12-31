# Programs: lists

A fixed list written in a program, and the line that sets a variable to one of its entries (496,
Matt, Dec 25). Variables: [programs-variables.md](programs-variables.md); the text form:
[programs-text.md](programs-text.md); the ruling:
[../rulings/programs-lists.md](../rulings/programs-lists.md).

```
PROJECT_LIST = [foundation grant, lunar cartography, cutter]
ACTIVE_PROJECT = PROJECT_LIST[run number]
fund ACTIVE_PROJECT
```

Code: `modules/programs/lists.rs`.

## The list, `NAME = [a, b, c]`

`Op::List`, JSON `{"op": "list", "name": ..., "entries": [...]}`, each entry a `VarValue` as a
variable's value is. **It is not a step:** free as a note, so no day, no processor run, no result,
and it never holds an `until done:` open. It sets nothing and never changes while programs run.

- **Its program's own.** The lookup finds the list in its program's lines as it runs: anywhere in
  them, below the lookup or in a block that never runs included. Another tab's list is not seen, so two
  tabs may each have a list of one name. It is saved, loaded, exported and undone with the lines, and
  is not in the Variables panel.
- **Entries** are written out, at least one, all of one type: numbers, names of ideologies,
  resources or projects, with what a variable of that type may hold (no land, no processors), or (616) texts in
  quotes (`GOALS = ["max ideology", "build ships"]`; a comma inside the quotes is the text's). The
  same entry may stand twice. No variable, reading or list may stand as one, and no empty entry (a
  comma at the end). The type is the entries'; in a mix the error names the first entry not of the type most have
  (on a tie, of the first entry's).
- **Names** follow the variables' rules (`variables::name_allowed`). A name is a variable's or a
  list's, never both: the line writing a list under a declared variable's name is red, and the Variables
  panel refuses a new variable under the name of any tab's list. A second line for one name in one program is
  red; the first stands.

## The lookup, `X = LIST[key]`

`Op::Lookup`, JSON `{"op": "lookup", "variable": ..., "list": ..., "key": {"number": N}}` or
`{"reading": ...}`: an `X = value` line like any other (its day, once per processor running). It is
the only line that reads a list: not a target (560: nor `prioritize`'s goods, which are written out), a condition, a count or an `up to`.

- **The key** is a whole number, a number variable or any reading an `X = <reading>` line takes,
  rounded down. Counting starts at 1. A written number with a fraction is red, and so is a variable of
  another type.
- **No such entry** (0 or less, or past the end), or a key that reads nothing now: the line
  **fails**, the variable stays as it was, and the result's `why` says so ("PROJECT_LIST has 4
  entries, and run number is 5"; "COUNT rounds down to 0" for one with a fraction). A variable starts at its `var` line's value, so that value is the
  fallback until a line changes it. A written `0` reads, and fails so.
- **X must have the list's type.** A resource entry never turns into its stock for a number
  variable, as `X = titanium` does.

## Checks

What the line alone shows (a name, the entries, the key) is `check_line`'s. What its program or the
variables show (`Lists::error`: a list this program doesn't write, a name written twice or a variable's, a type
that doesn't fit, a list's name where a variable's goes) turns the line into an `unparsed` one, red
with the reason, in every way lines come in (`lists::settled`): so deleting a list in Blocks leaves the
line that read it in place, red. Each edit reads such lines again, so one reads once its list is back, or once
the other list of its name is gone. A red list line keeps the
lines that read it red too, each naming it.

**Unlock:** Metaprogramming, as variables; before it both lines are locked. **Inline code** takes
neither line. **An edit while running** is any program edit; the next lookup reads the new list. A
sim's program file with such an error doesn't load (`Lists::first_error`; a type that doesn't fit, as the
set or loadout is put in the game).
