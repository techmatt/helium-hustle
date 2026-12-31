# 603: system cards show where the page is

Each card that introduces a page opens with a picture of the game itself: the page's nav button and
the one thing to look at there sharp, everything around them blurred. The ruling:
[docs/rulings/story-ui.md](../../../docs/rulings/story-ui.md), *A system card's picture*; how a card
names its picture: [docs/rules/events-display.md](../../../docs/rules/events-display.md), *Cards*.

- `check.mjs`: the browser check. Every card opened from Events, light and dark, at 1600, 1280, 570,
  535 and 420 px wide (the narrow layout starts between 570 and 535), then Speculators and Political Currents as they fire in Act 1. When the other five
  fire: 594's `check.mjs cards`.
- To adjust the look: `web/src/style.css`, `.cardpic`: `--cardpic-blur` (2.5px), `--cardpic-fade` (the
  opacity left, 0.62), the frame's `height` and the nav's `--tile` and `--sliver`.
