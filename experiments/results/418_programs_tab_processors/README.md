# 418: processors on the Programs view's tab row, Active adversaries first

The Programs view's tabs end with the right column's ⚙N badge, and the open tab's "N
assigned (M free) − +" control sits beside Restart; both are the right column's own
components (`web/src/ui/Processors.tsx`). The Adversaries view lists its Active cards first
(amendment #15822). Rulings: [programs-panels.md](../../../docs/rulings/programs-panels.md),
*Processors on the Programs view's tab row*; [ui-adversaries.md](../../../docs/rulings/ui-adversaries.md),
*Active adversaries first*.

## Browser check (2026-12-20)

[check.mjs](check.mjs), against a `vite preview` of this commit: 77 checks, all passing, no
page error.

**Processors** (the 1.5 checkpoint: one processor, on Program A; run in Blocks and in Text):

| Step | Programs tab A | Right column tab A | Both controls |
|---|---|---|---|
| As loaded | "● Program A ⚙1" | "A ⚙1" | "⚙ 1 assigned (0 free)" |
| − on the Programs row | "Program A", no badge | "A", no badge | "⚙ 0 assigned (1 free)", − disabled |
| + on the Programs row | ⚙1 | ⚙1 | "⚙ 1 assigned (0 free)" |
| − in the right column | no badge | no badge | 0 assigned |
| On tab B, + on the Programs row | B ⚙1, A unchanged | the same | B's count |

The badge is 13px Rajdhani in both places. The Programs view covers the right column while
it is open, so "both places" was read from the page (the column stays rendered under the
view) and shows on closing it.

**No reflow:** the three program rows' boxes and the tab row's (27px tall; Restart 68×26,
the control 182×19 on its line, right of Restart) measured the same before and after every
count change. The page has a least width, so the tab row never drops under 889px and five
plain tabs always fit; with tab A saved as "LongSourceNameA" at that width the tabs wrap to
two lines (57px) while Restart and the control keep one
([long-names.png](long-names.png)).

**Adversaries** (the `act2_timeline4` checkpoint): as loaded the cards read swarm Away,
ATLAS Away, speculators Away, in the standing order. After buying land until ATLAS noticed:
ATLAS Active, swarm Away, speculators Away ([adversaries-reordered.png](adversaries-reordered.png));
the old fixed order kept the swarm first. Not seen in the run: two Active cards at once, or
an Active speculators card (the code sorts them the same way; only the ATLAS case was
driven).

Shots: [blocks-start.png](blocks-start.png) (the tab row as loaded).
