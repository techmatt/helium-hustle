# 471: cleanup of the audit notes from 452 to 461

Code moved or shared, with play unchanged (rules revision and golden game unmoved), and one
visible change: a completed project's popup shows its card's own sentences.

- `crates/hh-core/src/modules/programs/blocks.rs`: the pointer's walks among a program's
  blocks, moved out of `interpreter.rs` whole.
- `web/src/ui/Cortex.tsx` split: `cortexTree.ts`, `cortexGlyphs.ts`, `CortexTip.tsx`,
  `CortexTheorems.tsx`.
- `web/src/ui/TextEditor.tsx`: one function says why the paused auto-apply holds a draft.
- `web/scripts/cdp.mjs`: the helpers each item's check script had been copying.
- The popup and the card both draw `ProjectView.effects`; the view's `reward_text` is gone.
  Stats' Project rewards keeps its own wording (`view::reward_text`).

`check.mjs` checks it in the page. Run Dec 23 at 1280 px: every step passed, and all seven
projects open on the Timeline 4 start were completed, each popup matching its card (a Ships
card shows its description, with no effect lines, so there the description is compared).
