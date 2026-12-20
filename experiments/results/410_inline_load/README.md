# 410: inline code in `load`

Rules revision 159 (play unchanged; the golden fingerprint did not move).

- `browser_check.mjs`: the done-when check against `vite preview` (Text and Blocks). Its last
  run, Dec 19: all 19 checks passed. In Text, `load {introspect; fund nationalists} into B`
  on Program A loads those two lines into B, which reads "Program B (inline)", and
  `load {if energy > 5}` is red with "in the braces: plain lines only: no if, while, else or
  until done". In Blocks, a Load row with its picker on "code…" does the same, and `if energy > 5`
  typed in the box stays there with "doesn't read" beside it (the reason in its hover).
- Sim players and library programs: no one-line Library program is loaded anywhere today.
  `PhaseAIntrospect` does not exist in the repo, and every `load "<program>" into` line in
  `configs/sim/` loads a program of several lines with `while` or `if` blocks, which braces
  can't hold. So none was changed.
