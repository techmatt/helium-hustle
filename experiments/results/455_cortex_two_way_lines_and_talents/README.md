# 455: Cortex lines both ways, four talents, one set of plaque diamonds

Matt's changes from play (Dec 22). Rules revision 177. An edit item: no balance reads.

- **Lines.** A talent opens from any talent it shares a line with (`CortexNode::near`, built at
  load; `cortex::opens_from` is the one reader). `req` in `content/cortex.json` stays the drawing's
  record of which end is nearer the core. Low profile to the Fund Nationalists talent is gone.
- **Tests** (`crates/hh-core/src/tests/cortex_tree.rs`): one to five capstones at 6, 11, 17, 22, 28;
  no talent cheaper than with lines followed only outward; Matt's example on the real tree, in a
  plan and loaded; two talents never hold each other up.
- **Talents.** Keys gone: `gathering_mult`, `refined_output_mult`, `credits_per_day_per_rank`. New:
  `propellant_output_mult`, `insight_per_day_per_rank`. The Ice pick names `ice_extractor_output_mult`,
  which Earth Tech's ice row already used.
- **Sim players.** Only the Big Earner set leaned on a changed effect (2 Credits a day a rank); it
  now takes the socket's other part, +10% credit gain.
- **The page** is checked by [check.mjs](check.mjs) against `vite preview` (its header: how to run).
