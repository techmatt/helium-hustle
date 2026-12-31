# Rulings: program lists

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The rules as implemented: [rules/programs-lists.md](../rules/programs-lists.md).

- **Lists (Matt, Dec 25; 496).** A fixed list written in a program, `NAME = [a, b, c]`, and a line
  that sets a variable to one of its entries, `X = NAME[key]`: two lines in place of an `else if`
  chain with two lines a run. Matt's exception to "never new grammar" ([programs.md](programs.md)).
  - **The list is not a step:** free as a note, never changing while running. It works from
    anywhere in its program and belongs to that program alone, saved and loaded with it; it is not a variable
    and not in the Variables panel. Entries are written out,
    all of one type (616: texts too, in quotes); the name follows the variables' rules and is no variable's.
  - **The lookup is an ordinary `X = value` line,** and the only place a list is read. The key is a
    whole number, a number variable or a reading, rounded down, from 1. No such entry: the line
    fails, says why in plain words, and leaves the variable, whose start value is the player's
    fallback. X has the list's type; no resource turns into its stock.
  - Metaprogramming opens both; inline code takes neither; Blocks shows both as text, with an Edit button (607).
  - **Not now:** entries with labels (`[titanium: 200, circuit boards: 50]`, looked up by name). Nothing
    in the game mentions them, and no form is chosen that would make them awkward. No list length, no
    changing a list while running.
  - *Defaults (496):* a variable that holds a name is red as a key (which leaves `LIST[GOOD]` free for
    labels); a written key of 0 reads and fails, one with a fraction is red; of two lists with one
    name the later is red; a mix names the entry of the type fewer have; an entry may stand twice, a
    comma at the end is red; deleting a list leaves its lookup in place, red; the Variables panel
    refuses a name any tab's list has, and where a loaded program brings one in, that list's line is
    red; a list in a block that never runs still works.
