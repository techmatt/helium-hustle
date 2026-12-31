# Programs: text variables

Split from [programs-variables.md](programs-variables.md) in 618 (declaring, lifetimes, the other types, `X = value`).

**Text** (616, Matt): a variable that names a goal the other programs read, or what to load.

- **Always in double quotes**, curly ones read as straight. Any characters but a double quote, a line
  break or a tab, at most a line's `line_text_max` (`variables::text_ok`); empty is a text. Kept and shown as typed.
- **Compared by `=` alone**, with a quoted text (the clause's `text`) or another text variable, capitals
  aside: `if GOAL = "Max Ideology"`. No joining, and nothing is read inside the quotes.
- **It stands where a quoted name does:** `load NEXT into B`, `load talents SETUP` (the line's `var`, its
  `target` none), and nowhere else. The one rule ([programs-variables.md](programs-variables.md), *Where a name goes*) holds: the line does what it would with that text typed
  in, read as it runs, by the rule for a quoted name ([programs-verbs.md](programs-verbs.md), *A `load` line's name*). A text that names nothing saved, an empty one
  too, is the right type with the wrong value: the line fails, its `why` naming the text.
- **What one could hold** (`variables::Texts`): with no joining, every text is written out, in its `var` lines,
  its `X = "..."` lines, a list it is set from, the same for any variable it is copied from, or it is what it holds now.
  The lines read are those of the programs that declare the variables ([programs-variables.md](programs-variables.md),
  *Which variables are declared*), so a program found by `load NEXT` may give
  NEXT more: they are read again until nothing new turns up. Where a tab holds such a program with unsaved
  edits, its saved lines count too (617): they are the ones the `load` line loads.
- **The typo warning:** a condition comparing it with a text it could never hold reads and runs, false, with the
  warning (`variables::never_holds`, [programs-fund.md](programs-fund.md), *Fund up to N*): Nothing sets GOAL to "max ideolgy".
