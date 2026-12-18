# 398: paged fixes batch: browser checks

Two scripts, both run against `vite preview` (`HH_URL`) on the committed build. Their shots
and JSON go to `out/398_paged_fixes_batch/` and stay out of git.

## browser_check.mjs: 27 of 27 pass

| Section | Width | What it checks | Result |
|---|---|---|---|
| draft | 1280 | A looping `load "Other" into B` never replaces B while B holds a Text draft typed while running and not applied. A's light reads "Program B has unsaved edits". Once the draft is discarded, the flag clears and the load replaces B (part 4). | 7 of 7 |
| act1 | 1280, 1920 | Act 1's command rows in the right column keep their names whole: Idle, Sell Cloud Compute, Buy Regolith (8d). | pass |
| act2 | 1280, 1920 | At Act 2 Timeline 4: the boredom row is compact ("950 / 1K", the exact cap in `data-cap`; 8a); no resource name is cut; a nav name has a title only while cut (8b); Stats has "Career bests (Act 2 runs)" with unqualified labels (7); Earth Tech names are word spans (8c); a research card reads "Short of Science (200 more)" from the engine's `short` (16). | 6 of 6 each |
| telescope | 1280 | The Telescope's pages and Act 2's scene show the ended run's last day, "Year 5, day 46" (13). | pass |
| arrival | 1280 | The arrival's Continue is live while the wave plays (no ending shown yet, the canvas up), and an early Continue goes on (12). | 2 of 2 |
| atlas | 1280 | Once ATLAS has noticed the player (land bought past his mark) and Introspect makes Insight, the left column's Insight breakdown reads "Program A +1, Paid to ATLAS −1" (9). | pass |

Seen in the shots and not gated:
- At 1280, 17 Earth Tech names end in an ellipsis inside their word box ("Overclocking", "Dreadnought-class"). That is Matt's pick: break lines at spaces only. At 1920, none do.
- The chart still reads "Fleet strength" (part 10: not done, by Matt's default).
- With the left column scrolled long (Act 2 with many resources), its scrollbar costs width and "Circuit Boards" reads "Circuit Bo…" at 1280. A cut name is whole in its row's card (329). This predates 398.

## storage_check.mjs: 15 of 15 pass

- **A pre-398 save.** The whole list inline in `hh.save` loads with the same action count and fingerprint. Its next save moves the list to IndexedDB.
- **A large career.** It was built from Act 2 Timeline 4 (11,237 actions) to 56,180 actions, about 5× the strong sim player's Timeline 4 count, using cheap grant actions:
  - every action autosaved, with no "Autosave failed";
  - `hh.save` stayed under 0.5 M characters (395,037 at most, with a 2,443-action tail not yet stored);
  - the chunks in IndexedDB held every stored action;
  - after a reload, the count and fingerprint were the same, with no notice and nothing set aside.
- **A Menu save of that career.** It loads back with the same count and fingerprint, and the load writes the whole list to IndexedDB first (an empty tail).

## e2e, sections 1 and 6 only (Matt's default, no full qa)

Both sections are green. Section 1 took 67.5 s and section 6 took 18.1 s. The page logged no errors.
