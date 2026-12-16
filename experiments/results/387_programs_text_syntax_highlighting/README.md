# 387: Programs Text mode syntax colors

Matt (Dec 16): color the Text mode's tokens by kind as you type, from the palette, readable in
both themes; an unreadable line stays plain; the All instructions list in the same colors.

- **Where the cut is made**: hh-core `program_highlight::tokens` (wasm `program_tokens`), by
  look: the parser's verb list, the command and group names, and the content names. It is
  display only. Nothing reads or runs a line through it, so play is unchanged (no
  `RULES_REVISION` bump, fingerprint unmoved).
- **Kinds and colors** (light / dark, existing palette hexes): control `#8f5600` / `#f7b955`
  (accent text), verb `#1f5fa8` / `#8ab4f8` (info), named thing `#00727a` / `#4fd6dc` (swarm
  teal), number `#7b2d9e` / `#d29bf0` (atlas violet), variable `#b4352c` / `#f28b82`
  (nationalist red), comment muted italic. A resource takes its chip hue as `--res-<id>`,
  darkened in light and lightened in dark until it reads 4.6:1 on card, panel and the list's
  hover (`out/.../colors.py` computed them; `contrast.mjs` now checks all of them).
- **Editor**: the textarea's text is transparent over a `<pre>` copy (same font, padding and
  line height, scrolled with it), so the caret, selection, undo and Tab keep the native
  textarea. The cut runs on every keystroke. A line's red status comes from the debounced
  parse (80 ms), so a line that just went red may stay colored until that parse lands.
- **Legend**: All instructions draws each entry through the same cut: a shape's `<slot>` as a
  thing, `N` as a number, `<comparison>` plain. The list has no variable shape, so the
  Variables panel's names take the variable color.

Shots (the `everything` scenario, one program with every kind and three red lines):
[light.png](light.png), [dark.png](dark.png).
