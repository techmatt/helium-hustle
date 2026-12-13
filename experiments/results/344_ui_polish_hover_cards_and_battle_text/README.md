# 344: UI polish: hover cards, battle text, the program library

A UI and text item: no rule or balance change (`RULES_REVISION` 129 unmoved; the golden
fingerprint unmoved, the content hash moved by the text edits).

## Browser check

`check.mjs` (from `web/`, against a `vite preview`: `HH_URL=http://localhost:<port>/ node
../experiments/results/344_ui_polish_hover_cards_and_battle_text/check.mjs`, `HH_ONLY` of
`HLTB`, ~3 min) checks each change:

- **H:** a command row's hover in the right column, its name, a Blocks row, the Text mode's
  note column and the Commands panel's Add button are the command's card (title "Sell Cloud
  Compute ×3", the status, "Each run" then "3 runs", every flow with its icon, red or green).
- **L:** the right column keeps −/+, Reset and an Editor link (no Save or Load); the link
  opens the view on the column's tab; Save, the list, the preview card on the name only,
  titled "Program A, run 1" with its lines, none on Load; Load into another tab; the library
  survives a new game (save cleared, page reloaded).
- **T:** Broadcast Tower's card ("Every market's demand rises 0.2 points a day, up to
  Promote's limit."), Act 2's objective ("turns your spare energy into progress").
- **B:** timeline 1's strip reads "728 vs 325", the summary's own numbers; after timeline 2's
  wave 1 is won, Space's matchup reads "Our fleet 2,126 · Wave 2 ≈ 365" (60 ships, 3 hurt).

All passed (1280 wide, light theme). e2e sections 1, 6 and 7 (the flows that used the old
right-column Save and Load) were rerun on the new Library.
