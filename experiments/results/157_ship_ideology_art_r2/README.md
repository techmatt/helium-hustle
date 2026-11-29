# 157: ship the round-2 ideology art

Matt's picks from `ideology_art_r2` (156): Nationalist `interceptors`, Rationalist kept at
current, Humanist not in the round. Only `web/src/assets/ideology/nationalist.webp` changed.

- `emblems.py`: `art/ideology_art_r2/raw/nat-interceptors.png` (1254x1254) center-cropped to
  4:5, resized to 320x400, WebP quality 88 (119's recipe). 32 KB.
- `check.mjs` (against `vite preview`, `HH_URL`): all three emblems load at 320x400 and the
  Nationalist one is the new picture (dark sky at the top, red plume in the middle); shots of
  the cards in both themes: [light](157_ideologies_light.png), [dark](157_ideologies_dark.png).

## The darker panel against the card

The name, rank and bar sit in the card's body on the card color, never over the picture, so
the darker art doesn't touch their contrast. The 2 px rule between the slot and the body (and
the card's border) is the tone mixed 55% with the line color: a muted rose in both themes,
clearly visible against the near-black left edge and sky of the new picture and against the
white or charcoal body. No styling change.

The emblem appears only in the Ideologies view (`emblemArt`, `web/src/ui/cardArt.ts`, used by
`panels.tsx`).
