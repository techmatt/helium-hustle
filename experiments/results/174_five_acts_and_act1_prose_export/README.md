# 174: five acts (placeholder) and an Act 1 prose export

**Acts.** `content/acts.json` names the design doc's five acts. The 042 quests past Act 1
split three per act: Act 2 The Arrival 2.1-2.3 (Experiments as a Service, Earth Science,
The Swarm Arrives), Act 3 Convergence 3.1-3.3 (Catastrophic Success, Rules for Building,
False Victory), Act 4 The Vault 4.1-4.3 (The Vault, Filling the Vault, Super Timeline),
Act 5 Daybreak 5.1-5.3 (Dyson Sphere, Overload, Epilogue). Display only: the golden
fingerprint did not move (only the content hash). The Act 2 card's own title ("Act 2: The
Arrival") is gone; the card takes it from acts.json. The band paintings follow their
quests: the vault painting is now `act4.webp`, the Dyson painting `act5.webp`; Act 3
Convergence has none (a plain band).

**Prose.** `python scripts/prose.py export --act 1` writes `content/prose_act1.md` (77
entries; 2.1's title too, beside its story and goal: the objective modal shows it); bare `export` writes it beside `prose.md`, and `check` round-trips both. A drafted
string's heading carries `draft` after its fingerprint (in `prose.md` too); import reads
only the fingerprint. Checked: importing the file unedited changes nothing (with and
without `--unstamped`); an edit to one draft slide and one quest story writes exactly those
two strings.

`check.mjs` (against `vite preview`): scenario `story_acts` shows five bands, named as the
design doc names them; Act 2's band plays the card "Act 2: The Arrival". Shots in `shots/`.
