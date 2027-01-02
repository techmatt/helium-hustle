# Programs: locked lines and what unlocks them

Part of the `programs` module ([programs.md](programs.md): lines, processors, *Running*); split from it in 618.

**Locked lines.** A line whose need this run hasn't met is kept, never refused, by
`set_program`, a loadout or the `load` verb; when run it is passed over free, like a note (a
locked `if` with its whole chain, a locked `while` or `until done` with its body), and runs once unlocked (`programs::locked`; the view's per-line `locked` says why). Needs: program
logic (every line but a plain command; *Unlock*, below), Conditional Logic (the blocks, their readings, `research
cheapest`), Metaprogramming (*Unlock*, below), a panel reading's panel (431), the fund
verb's switch, and the line's command, building (`build`, `run`; the Mass
Driver for `set mass driver`), research item (shown) or Earth Tech track (`focus`, 495: every one named open), or Chorus Tech (a pick of its, the reading `cores`, and a `research` or `fund` line on what gives cores; 664:
"not open yet", naming nothing); not another `fund` line's project (405: it
runs, a wait until the project opens; [programs-verbs.md](programs-verbs.md)). A locked
thing reads "requires X" (401, `programs::thing_locked`, the view's per-line `requires`): a
quest, research item, building or project by name, a flag by the row that grants it
("Rapid Cycling (Earth Tech)" where that row shares the thing's own name, 521), an
event's gate by its condition ("4 shipments"), a hidden research item by the first of its
`visible_when` and group `reveal_when` that fails. Display only (the hover card, ui-cards).

**Unlock.** Every line but a plain command (a pad line naming a good isn't one), a text line and `breakpoint` needs the career flag `program_logic`: set (and logged)
the first day `logic_unlock_processors` processors work, as programs start to run, or held
with Conditional Logic. Two researches open the rest, each a career flag kept for good (452;
[research.md](research.md)). A block line or one of Metaprogramming's names its research
from the start, whatever else it waits for:
- **Conditional Logic** (`logic_if`): `if`, `else if`, `else`, `while`, `until done:`, `continue`, `break`, every
  reading but the run and timeline numbers, and `research cheapest`. Reason: "requires
  Conditional Logic".
- **Metaprogramming** (`metaprogramming`, `programs::meta_open`): the lines `load "<program>"`,
  `load {...}`, `load talents`, `assign processors`, `set speed`, `retire`, `focus`, `pick`
  and `send science` (`Verb::meta`), a `var` line, a variable anywhere in a line, the readings Run
  number and Timeline (`Reading::meta`), any `%` on a reading, and the startup program.
  Reason: "requires Metaprogramming". Owned in Act 1 (563), `retire`, `focus`, `pick`, `send
  science`, `timeline var` and a line reading Timeline stay locked until Act 2 ("requires Act 2",
  `checks::ACT_2_LOCKED`) and `load talents` until the Cortex; the editors list none of them there,
  nor Run number (the view's `variable_lives` leaves out the timeline). The rest run.

The view's `if_open` says whether Conditional Logic is open.
