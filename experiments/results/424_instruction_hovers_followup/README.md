# 424: instruction hovers follow-up

Follow-up to 420 (`../420_focus_multi_general_hovers/README.md`). Three parts: `pick <part>`'s
text, general cards for the eight entries of All instructions that had no hover, and hover
cards on written `focus` and `pick` lines in the editor. Display only: no play change. The
texts are `content/panels.json`'s `programs.<id>_help` rows; the browser check is `check.mjs`,
its readings `check.json`.

## `pick <part>`

Matt's text, word for word: This line picks one part of a "Pick one" row on the Earth Tech
view, as clicking that part does: pick fuel cell array. The line waits until Earth Tech
reaches that row, and the pick lasts until the timeline ends.

## The eight general cards

Each had no hover before. A filter match of one (`set speed pause`, `if energy > 0`) shows the
same card, as does any choice with no card of its own: `load talents`'s `<no saved talents>`
placeholder now shows Load talents' card.

| Entry | Title | Text |
|---|---|---|
| `buy land [up to N]` | Buy land | This line buys land with your credits, as the Buy Land button on the Buildings panel does. Add up to N and the line buys only while you own less than N land in all, then is done: buy land up to 40. |
| `set pads <good> [up to N]` | Set pads | This line switches your idle launch pads to one good, as the Cargo choice on a pad does: set pads helium-3 up to 2. The line switches a pad only while fewer than N pads carry that good, then is done. |
| `pay atlas [N%]` | Pay ATLAS | This line sets how much Insight you share with ATLAS each day, as the slider on ATLAS's card does: pay atlas 50% pays half of what he asks today. With no percent the line matches what he asks every day. |
| `load "<program>" into <tab>` | Load a program | This line loads one of your saved programs into a program tab, as the Library's Load button does: load "Mining" into B. The line never replaces a tab's unsaved edits, and it is done while the tab already holds that program. |
| `assign processors <tab> <N \| all>` | Assign processors | This line sets how many processors a program tab has, as the − and + buttons on that tab do: assign processors B 2. Write all to give the tab every processor no other program uses. The line never takes a processor from another program. |
| `set speed <speed \| pause>` | Set speed | This line changes the game's speed, as the speed buttons do: set speed 3x. A set speed pause line pauses the game until you resume it, and the program carries on from its next line. |
| `if <reading> <comparison> N` | If | This line runs the lines indented under it only when its comparison is true: if credits > 1000. Put an else line after the block for the lines that run otherwise. |
| `while <reading> <comparison> N` | While | This line runs the lines indented under it again and again while its comparison is true: while credits < 1000. The program moves on to the lines after the block once the comparison is false. |

Changes from the staging drafts: the Buy Land button's panel named; `set pads` says when it
switches a pad; ATLAS's control is a slider; `if` drops "Join two comparisons with and or or"
(it read badly; the card stays at two sentences); `while` drops "checks before every pass".

## Written `focus` and `pick` lines

A written line's hover is the text card All instructions shows for a filter match
(`web/src/ui/earthTechCards.tsx`), with the row's status above it and "Locked: …" below, as
Build, Research and Fund lines have:

- `focus industry`: "Focus: Industry", the track's description, then "Ticks Industry and
  unticks every other track: all the Earth Tech you direct goes to it."
- `focus industry, society`: "Focus: Industry" and "Focus: Society", each with its
  description, then one sentence: "This line ticks Industry and Society and unticks every
  other track." In Text every track token on the line opens this one card.
- `pick fuel cell array`: "Pick: Fuel Cell Array", its track, row and description, and where
  the row stands ("Not reached yet: the line does nothing until it is.").

While the view has no Earth Tech (before the first timeline) the row keeps its plain hover
(`lineThing` names nothing; found by the diff review, not exercised by the browser check).

## Browser check

`check.mjs` against a `vite preview` of this commit, from the Act 2 Timeline 4 checkpoint with
cheats on, 19 checks, all passing:

- `pick <part>` shows Matt's text exactly.
- Each of the eight entries shows its card (`help:<id>`), its title and a text opening "This
  line"; `if` and `assign processors` among them. The filter match `set speed pause` shows Set
  speed's card.
- Text: on `focus industry, society`, hovering `industry` and hovering `society` each show
  both tracks' cards and the closing sentence; the `pick` line's part shows its card; a
  one-track `focus aerospace` shows Aerospace's card alone.
- Blocks: the Focus row shows both tracks' cards, the Pick row the part's card.
