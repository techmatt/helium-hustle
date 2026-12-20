# 409: funded project lines; Modular Construction to Act 3

Dec 19, rules revision 158. No balance read was run (an edit item, light testing).

## Funded lines

The engine already took nothing on a met cost (`drain`'s `need`, `fund_excess`'s `need`) and
kept rates across a repeatable project's completions; this item adds the view's `funded`
(`projects::funded_lines`) and the card's "✓ Funded" mark. Play unchanged by it.

## Modular Construction (parked P1)

`visible_when` is now `never` (was flag `swarm_revealed`), and `never` also beats an earlier
run's purchase (`research::research_gates_hold`). The row stays in `content/research.json`.

What moved:

- The sim players buy every research they see except `NEVER_BUY`
  (`crates/hh-sim/src/agents/builder.rs`), so every Act 2 sim career bought it (1000 science,
  0.05 off building price growth) and now can't. Nothing in the agents, `configs/sim/`,
  `scenarios/`, programs or `web/scripts` names it, so no code needed adapting.
- Pins moved: the ladder's author, casual and hands-off games (both seeds each) and
  `HANDSOFF_PIN`; random and greedy, the generalist and econ pins did not. The hands-off
  loadout test still passes its own checks.
- The golden game's fingerprint did not move (it never reaches Act 2's research); only the
  content hash did.
- The debug checkpoints were rebuilt (Act 2's two and the Act 1 ones, by revision).
