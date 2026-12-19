# 402: Library Save, the tab's source and Ctrl+S

Matt's rulings, Dec 18: each Programs tab remembers its source Library program; the tab
reads "Program B (BasicStart)" / "(BasicStart*)"; Ctrl+S saves over the source; a Library
row's Overwrite became Save, asking "Overwrite?" off the source row; the source row is
tinted. Amendment 15372: Blocks' Build, Research and Fund dropdowns under their panels'
section headings.

- **Engine:** `Program.source` (saved state, `Option<u32>`), set by `load_loadout` (manual,
  startup, a `load` line), `save_loadout` (new or over a slot) and a `load` line done because
  the tab already holds the program; `delete_loadout` clears or shifts it; `import_library`
  keeps it by name. The view adds `source` and `unsaved` (`Program::unsaved`) per tab.
  Nothing in play reads it: the golden fingerprint did not move; the sim pins that load
  loadouts (greedy, hands-off) moved with the state's shape. Revision 153 → 154.
- **Web:** `ProgramTabs.tsx` (the label), `Library.tsx` (Save / "Overwrite?", the tints,
  Ctrl+S), `pickerGroups.ts` (the panels' section orders, shared with Buildings, Research
  and Projects) and `ProgramLogic.tsx` (`<optgroup>`s).
- **Check:** `browser_check.mjs` against `vite preview`, 26 of 26: the done-when path
  (Load BasicStart into B, green; an edit, "*" and yellow; Ctrl+S clean again with the
  key event's default prevented; another row's "Overwrite?" first, disarmed after ~3 s or a
  press elsewhere, a second press saves and moves the source), a running Text draft applied
  by Ctrl+S, Ctrl+S with no source focusing the name, a long name cut, and Build's headings
  Core, Capacity, Extraction, Processing, Trade, Science; Research's by category.
