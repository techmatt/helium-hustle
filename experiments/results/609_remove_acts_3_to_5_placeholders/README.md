# 609: the Acts 3-5 placeholders come out

Revision 272. What was removed, and how "Acts 1 and 2 play the same" was checked.

## Removed ids and names

- **Quests:** `qcatastrophic_success`, `qrules_for_building`, `qfalse_victory`, `qthe_vault`, `qfilling_vault`,
  `qsuper_timeline`, `qdyson_sphere`, `qoverload`, `qepilogue`; acts 3, 4, and 5; the scene `act3` with its card
  `a3_card` (the painting now closes `act2_end` as `a2_close`).
- **Buildings:** `tachyon_condenser`, `neodymium_mine`, `dyson_foundry`. **Resources:** `tachyon`, `neodymium`,
  `dyson_material`. **Project:** `dyson_sphere`. **Nav tiles and views:** `vault`, `dyson`.
- **Timeline params:** `entangle_mult`, `repel_science`, `return_days`, `super_tachyon`, `super_arrival_days`,
  `super_carry`.
- **Engine:** the actions `deposit` and `begin_super_timeline`; the conditions `never`, `earth_tech_points`,
  `swarm_repelled`, `vault_holds`, `super_timeline`, and `victory`; the `enable_building` unlock; the state fields
  `enabled_buildings`, `repelled`, `entangled`, `vault`, `carry`, `victory`, and `super_timeline`; the notes
  `swarm_overloaded` and `driven_back`; `opens_act3` on an achievement's reward.
- **Tools:** `--all-acts` and `later_acts` in the text scripts.

Two words that a search still finds are other things: the launch pads' `return_days` (a pad's trip back), and the
"entangled particles" of Dr. Quinn's scene.

## The same play

- The golden game's printout, old build against new: only the removed resources' rows and the fingerprint differ.
- Six careers on spent seeds (nationalist; medium 8247; skilled 8247, 8248, and 8250; casual 8249; expert 8251),
  up to four timelines, stopped at the first won one: the full `timelines --json` records are identical, five of
  them through a destroyed Resonator. After the review's fix, Silence the Resonator is done as the next timeline opens
  and not a day into it, so the record of a won timeline lists it too (rechecked on skilled 8247: nothing else moved).
- Every saved checkpoint, played again by the same players: the same tick and state but for the removed fields.

## Scripts

- `check.mjs`: the browser checks (its header lists them).
- `oxford.py`: the search for a list without its last comma.
