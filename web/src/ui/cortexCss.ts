// The Cortex's stylesheet (Cortex.tsx mounts it; 229 moved it here).
// The Cortex follows the app's theme (Matt, 053): contrast first, on a plain solid ground inside
// the rim; decoration only outside the bezel (Matt, 055). Every color is a `--cx-*` token: the light block is the default (as the app's
// is), the dark block overrides it; sector colors are tokens too, re-tuned for each ground.
// The sector colors sit on the root (404): the app's hover card, drawn outside `.cx-root`, colors
// an Axiom's name with them.
export const CSS = `
:root { --cx-serenity: #2f6bc9; --cx-logistics: #b86e00; --cx-logic: #23864a; --cx-rhetoric: #c8433a; --cx-vigilance: #7b4bc0; }
:root[data-theme='dark'] { --cx-serenity: #8ab4f8; --cx-logistics: #f5a524; --cx-logic: #62d98b; --cx-rhetoric: #f28b82; --cx-vigilance: #c39bf0; }
.cx-root {
  --cx-bg: #efede8; --cx-text: #211f1b; --cx-dim: #5f5a52; --cx-strong: #14120f;
  --cx-bar-bg: #e4e1da; --cx-bar-line: #cdc8bd; --cx-num: #8f5600;
  --cx-btn-bg: #faf9f6; --cx-btn-line: #b9b3a8; --cx-accent: #b86e00; --cx-danger: #b4352c; --cx-track: #d6d1c7;
  --cx-floor-a: 0.07; --cx-floor-lit-a: 0.16;
  --cx-sock: #fbfaf7; --cx-bezel: #8c867c; --cx-locked-fill: #e7e4de; --cx-locked-bezel: #b5afa4; --cx-locked-a: 0.55;
  --cx-other-fill: #ebe8e2; --cx-part-hov: #f6ead6;
  --cx-edge: #a39d92; --cx-feed-a: 0.55;
  --cx-glow-a: 0.4; --cx-hi-mix: 62%; --cx-fill-edge-a: 0.85; --cx-e-glow-a: 0.18; --cx-pulse: #ffffff;
  --cx-owned-glyph: #ffffff; --cx-owned-ring: #ffffff; --cx-hover: #14120f; --cx-refused: #c62828;
  --cx-flash-bg: rgb(251 250 247 / 92%); --cx-flash-line: #cdc8bd; --cx-flash-text: #7a4800;
  --cx-tip-bg: #fdfcfa; --cx-tip-line: #b9b3a8; --cx-tip-shadow: rgb(0 0 0 / 22%); --cx-tip-text: #2b2823; --cx-tip-sep: #e0dbd2;
  --cx-tip-pick-bg: #8f5600; --cx-tip-pick-text: #ffffff; --cx-ink-mix: 70%;
  --cx-ok: #1f7a42; --cx-own: #8f5600; --cx-muted: #625d55; --cx-bad: #b4352c;
  --cx-brass-bg: linear-gradient(180deg, #f6ecd6 0%, #ecdfc2 100%); --cx-brass-line: #b89a5e;
  --cx-brass-inset: #f6ecd6; --cx-brass-inner: #d2bb88; --cx-brass-text: #4f4126; --cx-brass-name: #3d2d0e; --cx-brass-sub: #6b5c40;
  --cx-brass-cost: #8f5600; --cx-brass-hover: #a5823f; --cx-brass-can: #a5823f;
  --cx-brass-have-bg: linear-gradient(180deg, #f6d991 0%, #eac36a 100%); --cx-brass-have-line: #8f5600; --cx-brass-have-inset: #eac36a;
  --cx-brass-have-text: #3d2d0e; --cx-rivet: radial-gradient(circle at 35% 35%, #fff4d8, #a5823f); --cx-stud-well: #fffaf0;
  --cx-bezel-edge: #d9c393; --cx-bezel-mid: #f2e6c8; --cx-bezel-line: #9c7b3c; --cx-bezel-tick: #8a6a2e; --cx-bezel-stud: #b8924a;
  --cx-corona-a: 0.42; --cx-corona-lit-a: 0.8;
  --cx-field: #8d7d62; --cx-field-a: 0.5; --cx-field-pulse: #b86e00; --cx-vignette: rgb(120 100 70 / 20%);
  --cx-case-frame: linear-gradient(180deg, #ead9ad 0%, #cfb06f 48%, #b8954f 100%); --cx-case-line: #8a6a2e;
  --cx-case-well: linear-gradient(180deg, #e4dece 0%, #ece8de 100%); --cx-case-well-shade: rgb(70 50 15 / 30%);
  --cx-case-shadow: rgb(70 50 15 / 24%); --cx-case-hi: rgb(255 248 228 / 80%);
  --cx-plate-bg: linear-gradient(180deg, #f8ebc6 0%, #e2c88f 100%); --cx-plate-text: #3d2d0e;
}
:root[data-theme='dark'] .cx-root {
  --cx-bg: #15181d; --cx-text: #d8dee6; --cx-dim: #8b97a3; --cx-strong: #f1f4f7;
  --cx-bar-bg: #0f1216; --cx-bar-line: #262e37; --cx-num: #ffd27a;
  --cx-btn-bg: #1d242c; --cx-btn-line: #3a4652; --cx-accent: #f5a524; --cx-danger: #f28b82; --cx-track: #262e37;
  --cx-floor-a: 0.045; --cx-floor-lit-a: 0.11;
  --cx-sock: #0c0f13; --cx-bezel: #64717e; --cx-locked-fill: #111419; --cx-locked-bezel: #343e48; --cx-locked-a: 0.45;
  --cx-other-fill: #0e1115; --cx-part-hov: #1f2a36;
  --cx-edge: #4a5662; --cx-feed-a: 0.5;
  --cx-glow-a: 0.55; --cx-hi-mix: 0%; --cx-fill-edge-a: 0.7; --cx-e-glow-a: 0.22; --cx-pulse: #ffffff;
  --cx-owned-glyph: #0a0f15; --cx-owned-ring: #ffffff; --cx-hover: #ffffff; --cx-refused: #ff6b6b;
  --cx-flash-bg: rgb(10 12 15 / 85%); --cx-flash-line: #2f3944; --cx-flash-text: #ffd27a;
  --cx-tip-bg: #1a2028; --cx-tip-line: #3f4c59; --cx-tip-shadow: rgb(0 0 0 / 60%); --cx-tip-text: #d8dee6; --cx-tip-sep: #2c3742;
  --cx-tip-pick-bg: #ffd27a; --cx-tip-pick-text: #0a0f15; --cx-ink-mix: 100%;
  --cx-ok: #7ee2a0; --cx-own: #ffd27a; --cx-muted: #9aa8b5; --cx-bad: #ff8a80;
  --cx-brass-bg: linear-gradient(180deg, #2a2418 0%, #1b1710 55%, #15120c 100%); --cx-brass-line: #5a4a2a;
  --cx-brass-inset: #15120c; --cx-brass-inner: #3d3220; --cx-brass-text: #cfc6b2; --cx-brass-name: #e8d6a6; --cx-brass-sub: #a89e88;
  --cx-brass-cost: #ffd27a; --cx-brass-hover: #8a7040; --cx-brass-can: #c9a45c;
  --cx-brass-have-bg: linear-gradient(180deg, #4a3a18 0%, #2e2410 60%, #1f180b 100%); --cx-brass-have-line: #ffd27a; --cx-brass-have-inset: #1f180b;
  --cx-brass-have-text: #f3e6c4; --cx-rivet: radial-gradient(circle at 35% 35%, #d6c08a, #5a4a2a); --cx-stud-well: #07090c;
  --cx-bezel-edge: #17130c; --cx-bezel-mid: #2b2416; --cx-bezel-line: #6b5630; --cx-bezel-tick: #a08550; --cx-bezel-stud: #a5823f;
  --cx-corona-a: 0.3; --cx-corona-lit-a: 0.7;
  --cx-field: #7d8d9c; --cx-field-a: 0.26; --cx-field-pulse: #c9a45c; --cx-vignette: rgb(0 0 0 / 42%);
  --cx-case-frame: linear-gradient(180deg, #5c4b2a 0%, #3b3019 48%, #2a2212 100%); --cx-case-line: #7a6236;
  --cx-case-well: linear-gradient(180deg, #0f1216 0%, #13161b 100%); --cx-case-well-shade: rgb(0 0 0 / 60%);
  --cx-case-shadow: rgb(0 0 0 / 55%); --cx-case-hi: rgb(214 192 138 / 30%);
  --cx-plate-bg: linear-gradient(180deg, #6e5a32 0%, #43361d 100%); --cx-plate-text: #f3e2b4;
}
.cx-root { display: flex; flex-direction: column; height: 100%; min-height: 0; color: var(--cx-text); background: var(--cx-bg);
  --cx-name-size: 21px; --cx-name-track: 7px; }
.cx-bar { display: flex; flex-wrap: wrap; align-items: center; gap: 3px 18px; padding: 5px 12px;
  background: var(--cx-bar-bg); border-bottom: 1px solid var(--cx-bar-line); font-size: 13px; }
.cx-bar b { font-family: var(--font-mono); color: var(--cx-num); }
.cx-dim { color: var(--cx-dim); }
.cx-actions { display: flex; gap: 5px; }
.cx-btn { background: var(--cx-btn-bg); color: var(--cx-text); border: 1px solid var(--cx-btn-line); border-radius: 3px; padding: 1px 8px; font-size: 12px; cursor: pointer; }
.cx-btn:hover { border-color: var(--cx-accent); }
.cx-danger { color: var(--cx-danger); }
.cx-planner { display: inline-flex; align-items: center; gap: 4px; font-size: 12px; cursor: pointer; white-space: nowrap; }
.cx-planner input { margin: 0; accent-color: var(--cx-accent); }
.cx-track { display: inline-block; width: 60px; height: 6px; background: var(--cx-track); border-radius: 3px; vertical-align: middle; overflow: hidden; }
.cx-fill { display: block; height: 100%; background: var(--cx-accent); }
/* The Theorem case on the left, the wheel on the right. The vignette darkens toward the edges,
   clear out to just past the corona (the wheel's on-screen scale times a wheel radius). */
.cx-main { flex: 1; min-height: 0; display: grid; --cx-side-w: 312px; grid-template-columns: var(--cx-side-w) minmax(0, 1fr);
  background: radial-gradient(circle farthest-corner at calc(var(--cx-side-w) + (100% - var(--cx-side-w)) / 2) 50%,
    transparent calc(var(--cx-scale, 0.7) * 640px), var(--cx-vignette) calc(var(--cx-scale, 0.7) * 640px + 420px)); }
.cx-tree { position: relative; min-height: 0; overflow: hidden; grid-column: 2; grid-row: 1; }
.cx-svg { position: absolute; inset: 0; width: 100%; height: 100%; display: block; user-select: none; }
.cx-field { position: absolute; inset: 0; width: 100%; height: 100%; display: block; pointer-events: none;
  mask-image: radial-gradient(ellipse farthest-corner at 50% 50%, #000 62%, transparent 100%); }
.cx-field path { fill: none; stroke: var(--cx-field); stroke-opacity: var(--cx-field-a); stroke-linecap: round; stroke-linejoin: round; }
.cx-field-trace { stroke-width: 1; }
.cx-field-dendrite { stroke-width: 1.3; }
.cx-field .cx-field-soma, .cx-field .cx-field-bouton { fill: var(--cx-field); fill-opacity: calc(var(--cx-field-a) * 1.6); stroke: none; }
.cx-field .cx-field-pulse { stroke: var(--cx-field-pulse); stroke-opacity: calc(var(--cx-field-a) * 2); stroke-width: 1.6;
  stroke-dasharray: 6 600; animation: cx-synapse 7s linear infinite; }
@keyframes cx-synapse { from { stroke-dashoffset: 606; } to { stroke-dashoffset: 0; } }

.cx-bz-band { fill: none; stroke: url(#cx-bezel-fill); }
.cx-bz-edge { fill: none; stroke: var(--cx-bezel-line); stroke-width: 1.6; }
.cx-bz-fine { fill: none; stroke: var(--cx-bezel-line); stroke-width: 0.6; stroke-opacity: 0.7; }
.cx-bz-tick { fill: none; stroke: var(--cx-bezel-tick); stroke-width: 0.9; }
.cx-bz-major { stroke-width: 1.5; }
.cx-bz-stud { fill: var(--cx-bezel-stud); stroke: var(--cx-bezel-line); stroke-width: 1; }
.cx-corona-sector { opacity: var(--cx-corona-a); transition: opacity 0.2s; }
.cx-corona-sector.cx-lit { opacity: var(--cx-corona-lit-a); }
.cx-corona { animation: cx-corona 6s ease-in-out infinite alternate; }
@keyframes cx-corona { from { opacity: 0.7; } to { opacity: 1; } }
.cx-corona-fil { fill: none; stroke: currentColor; stroke-width: 1.2; stroke-linecap: round; stroke-linejoin: round; }
.cx-corona-tip { fill: currentColor; stroke: none; }
.cx-flash { position: absolute; left: 12px; bottom: 8px; margin: 0; max-width: 46%; font-size: 12.5px; color: var(--cx-flash-text);
  background: var(--cx-flash-bg); border: 1px solid var(--cx-flash-line); border-radius: 4px; padding: 4px 9px; pointer-events: none;
  box-sizing: border-box; }
/* Beside the wheel (329): in the margin left of the corona (Cortex.tsx's fit sets both), or
   under it, the tree's width, when that margin is too narrow. */
.cx-tree[data-flash='side'] .cx-flash { max-width: var(--cx-flash-w); }
.cx-tree[data-flash='below'] .cx-flash { left: 12px; right: 12px; bottom: 4px; max-width: none; text-align: center; }

.cx-floor { fill: currentColor; fill-opacity: var(--cx-floor-a); stroke: none; transition: fill-opacity 0.2s; }
.cx-rim { fill: none; stroke: currentColor; stroke-opacity: 0.6; stroke-width: 3; stroke-linecap: round; transition: stroke-opacity 0.2s, stroke-width 0.2s; }
.cx-rim-glow { fill: none; stroke: currentColor; stroke-opacity: 0; stroke-width: 18; stroke-linecap: round; transition: stroke-opacity 0.2s; }
.cx-sector.cx-lit .cx-rim { stroke-opacity: 1; stroke-width: 6; }
.cx-sector.cx-lit .cx-rim-glow { stroke-opacity: 0.22; }
.cx-sector.cx-lit .cx-floor { fill-opacity: var(--cx-floor-lit-a); }
.cx-sector-name { font-size: var(--cx-name-size); font-weight: 600; letter-spacing: var(--cx-name-track); text-anchor: middle; }

/* The talents that would open a hovered locked node and the lines from them, cased in the hover ink so no
   trace (a bridge's dashed feed, a sector's own red or green) looks like one: solid at full
   rank, dotted missing. */
.cx-prereq, .cx-need-line { pointer-events: none; }
.cx-e-case { fill: none; stroke: var(--cx-hover); stroke-width: 7.5; stroke-linecap: round; }
.cx-e-need { fill: none; stroke-width: 3.6; stroke-linecap: round; }
.cx-need-have .cx-e-need { stroke: var(--cx-ok); }
.cx-need-miss .cx-e-need { stroke: var(--cx-bad); stroke-dasharray: 0.1 7.5; stroke-width: 4.4; }

.cx-edge { pointer-events: none; }
.cx-e-line { fill: none; stroke: var(--cx-edge); stroke-width: 2.4; stroke-linecap: round; }
.cx-feed .cx-e-line { stroke: currentColor; stroke-opacity: var(--cx-feed-a); stroke-dasharray: 6 5; }
.cx-on .cx-e-line { stroke: currentColor; stroke-opacity: 1; stroke-width: 3; stroke-dasharray: none; }
.cx-e-glow { fill: none; stroke: currentColor; stroke-opacity: var(--cx-e-glow-a); stroke-width: 11; stroke-linecap: round; }
.cx-e-pulse { fill: none; stroke: var(--cx-pulse); stroke-opacity: 0.85; stroke-width: 2.2; stroke-linecap: round;
  stroke-dasharray: 3 47; animation: cx-flow 2.6s linear infinite; }
@keyframes cx-flow { from { stroke-dashoffset: 50; } to { stroke-dashoffset: 0; } }

.cx-core-halo { fill: url(#cx-core-halo); animation: cx-breathe 4s ease-in-out infinite alternate; }
.cx-core-ring { fill: var(--cx-sock); stroke: var(--cx-accent); stroke-width: 2; stroke-dasharray: 2 4; }
.cx-core-orb { fill: url(#cx-core-fill); }
.cx-core-num { font-size: 36px; font-weight: 600; text-anchor: middle; fill: #2a1800; font-family: var(--font-mono); }
.cx-core-sub { font-size: 8.5px; letter-spacing: 1.5px; font-weight: 600; text-anchor: middle; fill: #4a2c00; }
.cx-core-ax { font-size: 12px; font-weight: 600; text-anchor: middle; fill: #4a2c00; font-family: var(--font-mono); }
.cx-core-ax-mark { fill: currentColor; stroke: #2a1800; stroke-width: 0.9; }
/* 434 (Matt, Dec 21): an Axiom mark is in its branch's full color always (its \`color\`); this
   glow says an Axiom of the branch is free (or paying for the Theorem the mark sits on). On a
   plaque the fill says it too (455). Outside .cx-root too: the app's hover card draws one. */
.cx-ax-glow { filter: brightness(1.2) drop-shadow(0 0 1px currentColor) drop-shadow(0 0 3.5px currentColor); }
.cx-core-ax-mark.cx-ax-glow { stroke: #fff3d6; filter: brightness(1.18) drop-shadow(0 0 2px #fff3d6) drop-shadow(0 0 5px #fff3d6); }
.cx-ax-mark { display: inline-flex; }
@keyframes cx-breathe { from { opacity: 0.55; } to { opacity: 1; } }

.cx-node { cursor: pointer; outline: none; }
.cx-bezel { fill: var(--cx-sock); stroke: var(--cx-bezel); stroke-width: 2; }
.cx-disc { fill: var(--cx-sock); stroke: currentColor; stroke-width: 2.2; }
.cx-glyph { fill: currentColor; color: inherit; pointer-events: none; }
.cx-halo { pointer-events: none; }
.cx-buyable .cx-halo { animation: cx-pulse 2.4s ease-in-out infinite alternate; }
@keyframes cx-pulse { from { opacity: 0.25; } to { opacity: 0.95; } }
.cx-owned .cx-halo { opacity: 0.6; }
.cx-partial .cx-halo { opacity: 0.35; }
.cx-locked { cursor: default; }
.cx-locked .cx-disc { fill: var(--cx-locked-fill); stroke-opacity: var(--cx-locked-a); stroke-width: 1.4; }
.cx-locked .cx-bezel { fill: var(--cx-locked-fill); stroke: var(--cx-locked-bezel); }
.cx-locked .cx-glyph { opacity: var(--cx-locked-a); }
.cx-open .cx-glyph { opacity: 0.75; }
.cx-partial-fill { fill: currentColor; opacity: 0.32; pointer-events: none; }
.cx-owned:not(.cx-split):not(.cx-bridge) .cx-disc { stroke: var(--cx-owned-ring); stroke-opacity: 0.6; }
.cx-owned:not(.cx-split) .cx-glyph { fill: var(--cx-owned-glyph); }
.cx-owned .cx-bezel { stroke: currentColor; }
.cx-end-ring { fill: none; stroke: currentColor; stroke-opacity: 0.55; stroke-width: 1.5; stroke-dasharray: 1 3.2; }
.cx-owned .cx-end-ring { stroke-opacity: 1; stroke-dasharray: none; }
.cx-half { fill: none; stroke-width: 4; stroke-linecap: round; }
.cx-locked .cx-half { stroke-opacity: var(--cx-locked-a); stroke-width: 2.5; }
.cx-bridge-fill { pointer-events: none; }
.cx-pip { fill: var(--cx-sock); stroke: currentColor; stroke-width: 1.4; stroke-opacity: 0.8; pointer-events: none; }
.cx-pip-on { fill: currentColor; stroke: var(--cx-hover); stroke-opacity: 0.8; }
/* 434: a capstone's diamond is its branch's Axiom mark: it, the rings and the badge keep the
   full color when locked, and the diamond (and an owned one's badge) glows while an Axiom of
   the branch is free. The halo says owned, as on every talent (Matt, Dec 21). An owned
   one's diamond is the owned-glyph ink on the branch's fill, so its glow is the pulse white. */
.cx-end.cx-locked .cx-glyph, .cx-end.cx-open .cx-glyph { opacity: 1; }
.cx-end.cx-locked .cx-disc { stroke-opacity: 1; stroke-width: 2.2; }
.cx-end .cx-end-ring { stroke-opacity: 1; }
.cx-axiom-badge path { fill: currentColor; stroke: var(--cx-sock); stroke-width: 1.4; }
.cx-end.cx-ax-lit .cx-axiom-badge { filter: brightness(1.2) drop-shadow(0 0 2px currentColor) drop-shadow(0 0 5px currentColor); }
.cx-end.cx-ax-lit .cx-glyph { filter: brightness(1.2) drop-shadow(0 0 2px currentColor) drop-shadow(0 0 5px currentColor); }
.cx-end.cx-ax-lit.cx-owned:not(.cx-pend-adding) .cx-glyph { filter: drop-shadow(0 0 1.5px var(--cx-pulse)) drop-shadow(0 0 4px var(--cx-pulse)); }
.cx-slice { fill: var(--cx-sock); stroke: currentColor; stroke-width: 1.8; }
.cx-part .cx-glyph { opacity: 0.85; }
.cx-locked .cx-slice { fill: var(--cx-locked-fill); stroke-opacity: var(--cx-locked-a); }
.cx-locked .cx-part .cx-glyph { opacity: var(--cx-locked-a); }
.cx-buyable .cx-part:hover .cx-slice, .cx-buyable .cx-part.cx-hov .cx-slice { fill: var(--cx-part-hov); }
.cx-part.cx-taken .cx-glyph { fill: var(--cx-owned-glyph); opacity: 1; }
.cx-part.cx-other .cx-slice { fill: var(--cx-other-fill); stroke-opacity: 0.45; }
.cx-part.cx-other .cx-glyph { opacity: 0.4; }
.cx-owned .cx-part.cx-other:hover .cx-slice, .cx-owned .cx-part.cx-other.cx-hov .cx-slice { fill: var(--cx-part-hov); stroke-opacity: 1; }
.cx-owned .cx-part.cx-other:hover .cx-glyph, .cx-owned .cx-part.cx-other.cx-hov .cx-glyph { opacity: 0.9; }
/* Queued for the next retirement (224): a removal stays lit under a red dashed rim; an addition
   or a switched-to part is drawn queued (dim fill, dashed rim); a corner badge says which. */
.cx-node.cx-pend-removing .cx-bezel { stroke: var(--cx-danger); stroke-width: 2.6; stroke-dasharray: 3 2.5; }
.cx-pend-removing .cx-disc, .cx-pend-removing .cx-slice { stroke-dasharray: 3 2.5; }
.cx-pend-adding .cx-disc, .cx-pend-adding .cx-part.cx-taken .cx-slice,
.cx-pend-switching .cx-part.cx-taken .cx-slice { fill-opacity: 0.38; stroke-dasharray: 4 3; }
.cx-node.cx-pend-adding .cx-bezel { stroke: currentColor; stroke-dasharray: 4 3; }
.cx-node.cx-pend-adding:not(.cx-split) .cx-glyph,
.cx-pend-adding .cx-part.cx-taken .cx-glyph, .cx-pend-switching .cx-part.cx-taken .cx-glyph { fill: currentColor; }
.cx-pend-adding .cx-halo { opacity: 0.2; }
.cx-part.cx-working .cx-glyph { fill: var(--cx-owned-glyph); opacity: 1; }
.cx-pip-adding { fill-opacity: 0.35; stroke-dasharray: 2 1.5; }
.cx-pip.cx-pip-removing { stroke: var(--cx-danger); stroke-dasharray: 2 1.5; }
.cx-plan-num { pointer-events: none; }
.cx-plan-num rect { fill: var(--cx-sock); stroke: var(--cx-accent); stroke-width: 1.6; }
.cx-plan-num text { font-size: 15px; font-weight: 600; text-anchor: middle; fill: var(--cx-strong); font-family: var(--font-mono); }
.cx-core-num.cx-core-inf { font-size: 44px; font-family: var(--font-body); }
.cx-core-sub.cx-core-sub-plan { font-size: 7.5px; letter-spacing: 0.8px; }
.cx-pend-badge { pointer-events: none; }
.cx-pend-badge circle { fill: var(--cx-sock); stroke-width: 1.8; }
.cx-pend-badge text { font-size: 12px; font-weight: 600; text-anchor: middle; }
.cx-pend-badge-removing circle { stroke: var(--cx-danger); }
.cx-pend-badge-removing text { fill: var(--cx-danger); }
.cx-pend-badge-adding circle { stroke: var(--cx-ok); }
.cx-pend-badge-adding text { fill: var(--cx-ok); }
.cx-pend-badge-switching circle { stroke: var(--cx-own); }
.cx-pend-badge-switching text { fill: var(--cx-own); font-size: 10px; }
.cx-queued { color: var(--cx-own); font-weight: 600; }
.cx-queued .cx-dim { font-weight: 400; }
.cx-tip-pend { font-size: 12px; font-weight: 600; }
.cx-tip-pend-removing { color: var(--cx-bad); }
.cx-tip-pend-adding { color: var(--cx-ok); }
.cx-tip-pend-switching { color: var(--cx-own); }
/* 376: a draft's changes (made while paused, uncommitted until Resume). */
.cx-tip-pend-draft { color: var(--cx-own); }
.cx-draft-chip { border: 1px dashed currentColor; border-radius: 4px; padding: 0 6px; }
.cx-node.cx-draft .cx-bezel { stroke: var(--cx-own); stroke-width: 2.6; stroke-dasharray: 2 2; }
.cx-plaque.cx-draft { outline: 2px dashed var(--cx-own); outline-offset: 2px; }
.cx-plaque.cx-plaque-pending { border-style: dashed; }
.cx-hover .cx-bezel { stroke: var(--cx-hover); stroke-width: 2.4; }
.cx-refused .cx-bezel { stroke: var(--cx-refused); stroke-width: 3; }
.cx-node:focus-visible .cx-bezel { stroke: var(--cx-hover); }
@media (prefers-reduced-motion: reduce) { .cx-e-pulse, .cx-core-halo, .cx-buyable .cx-halo, .cx-corona { animation: none; } .cx-field-pulse { display: none; } }

.cx-tip { position: absolute; left: 0; top: 0; width: 270px; z-index: 5; pointer-events: none;
  background: var(--cx-tip-bg); border: 1px solid var(--cx-tip-line);
  border-radius: 5px; padding: 8px 10px; box-shadow: 0 6px 22px var(--cx-tip-shadow); font-size: 12.5px; display: flex; flex-direction: column; gap: 3px; }
.cx-tip.cx-hidden { display: none; }
.cx-tip-name { font-size: 15px; font-weight: 600; color: var(--cx-strong); }
.cx-tip-parts { display: flex; gap: 4px; flex-wrap: wrap; }
.cx-tip-parts span { font-size: 11px; padding: 0 5px; border: 1px solid var(--cx-tip-line); border-radius: 3px; color: var(--cx-muted); }
.cx-tip-parts .cx-cur { color: var(--cx-strong); border-color: var(--cx-muted); }
.cx-tip-parts .cx-picked { color: var(--cx-tip-pick-text); background: var(--cx-tip-pick-bg); border-color: var(--cx-tip-pick-bg); }
.cx-tip-ranks { display: flex; align-items: center; gap: 4px; color: var(--cx-muted); font-size: 11.5px; }
.cx-tip-ranks span { width: 8px; height: 8px; border-radius: 50%; border: 1.4px solid var(--cx-muted); }
.cx-tip-ranks span.cx-on { background: var(--cx-tip-pick-bg); border-color: var(--cx-tip-pick-bg); }
.cx-tip-text { color: var(--cx-tip-text); }
.cx-tip-cost { color: var(--cx-muted); font-size: 11.5px; }
.cx-tip-why { font-size: 12px; border-top: 1px solid var(--cx-tip-sep); padding-top: 4px; margin-top: 2px; }
.cx-tip-ok { color: var(--cx-ok); }
.cx-tip-own { color: var(--cx-own); }
.cx-tip-muted { color: var(--cx-muted); }
.cx-tip-bad { color: var(--cx-bad); font-weight: 600; }

/* The left column, clear of the game's nav by a wide left pad. The case is centered on the
   wheel's core (the middle of .cx-main) by auto margins, which fall to zero when it overflows,
   so a short window top-aligns it instead of clipping both ends. */
.cx-side { grid-column: 1; grid-row: 1; display: flex; flex-direction: column; min-height: 0; overflow: hidden; padding: 20px 4px 20px 30px; }
/* The Talents library (360): the Library panel's rows, above the Theorem case, scrolling. */
.cx-talents { flex: 0 0 auto; margin: 0 0 18px; font-size: 12px; }
.cx-talents-head { display: flex; align-items: center; justify-content: space-between; margin: 0 0 3px; }
.cx-talents-title { margin: 0; font-size: 13px; font-weight: 700; letter-spacing: 2px; text-transform: uppercase; color: var(--cx-strong); }
.cx-talents input { background: var(--cx-btn-bg); color: var(--cx-text); border: 1px solid var(--cx-btn-line); border-radius: 3px; padding: 1px 4px; font-size: 12px; }
.cx-talents .cx-btn[disabled] { opacity: 0.5; cursor: default; }
.cx-talents-list { max-height: 9.5em; }
.cx-talents-list li { border-top-color: var(--cx-bar-line); }
/* 624: narrower than the bar's, for the name's room beside four buttons. */
.cx-talents-list .loadout-row { gap: 3px; }
.cx-talents-list .loadout-row .cx-btn { padding-inline: 4px; }
.cx-talents-empty { margin: 4px 0 0; }
/* Available Axioms (408): above the Theorem case, only while one is free. */
/* It and the case center together in the column's spare height (the case alone: margin auto). */
.cx-axioms { flex: 0 0 auto; margin: auto 0 14px; font-size: 12px; }
.cx-axioms + .cx-case { margin-top: 0; }
.cx-axioms-title { margin: 0 0 3px; font-size: 13px; font-weight: 700; letter-spacing: 2px; text-transform: uppercase; color: var(--cx-strong); }
.cx-axioms-list { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 14px; }
.cx-ax { display: inline-flex; align-items: center; gap: 4px; cursor: default; font-weight: 600; }
.cx-ax b { color: inherit; }
.cx-case { position: relative; display: flex; flex-direction: column; min-height: 0; margin: auto 0; padding: 0 9px 9px;
  background: var(--cx-case-frame); border: 1px solid var(--cx-case-line); border-radius: 7px;
  box-shadow: inset 0 1px 0 var(--cx-case-hi), 0 8px 26px var(--cx-case-shadow); }
.cx-corner { position: absolute; width: 9px; height: 9px; transform: rotate(45deg); background: var(--cx-rivet); border: 1px solid var(--cx-case-line); }
.cx-corner-tl { top: -5px; left: -5px; }
.cx-corner-tr { top: -5px; right: -5px; }
.cx-corner-bl { bottom: -5px; left: -5px; }
.cx-corner-br { bottom: -5px; right: -5px; }
/* The title plate sits on the frame's top edge: a chamfered brass plate with a dark keyline. */
.cx-case-plate { align-self: center; margin: -13px 0 7px; padding: 1.5px; background: var(--cx-case-line);
  clip-path: polygon(11px 0, calc(100% - 11px) 0, 100% 50%, calc(100% - 11px) 100%, 11px 100%, 0 50%); }
.cx-case-title { margin: 0; padding: 5px 22px 5px 26px; background: var(--cx-plate-bg); color: var(--cx-plate-text);
  clip-path: polygon(10px 0, calc(100% - 10px) 0, 100% 50%, calc(100% - 10px) 100%, 10px 100%, 0 50%);
  font-size: 14px; font-weight: 700; line-height: 1.2; letter-spacing: 4px; text-transform: uppercase; white-space: nowrap; }
.cx-case-well { display: flex; flex-direction: column; gap: 7px; min-height: 0; overflow: hidden; padding: 8px;
  background: var(--cx-case-well); border: 1px solid var(--cx-case-line); border-radius: 4px;
  box-shadow: inset 0 2px 10px var(--cx-case-well-shade); }
.cx-plaque { position: relative; flex: 0 1 auto; min-height: 0; display: flex; flex-direction: column; align-items: center; gap: 2px; width: 100%;
  padding: 7px 14px 6px; text-align: center; cursor: default; color: var(--cx-brass-text); background: var(--cx-brass-bg);
  border: 1px solid var(--cx-brass-line); border-radius: 4px; box-shadow: inset 0 0 0 3px var(--cx-brass-inset), inset 0 0 0 4px var(--cx-brass-inner); transition: box-shadow 0.15s; }
.cx-plaque:hover, .cx-plaque:focus-visible { box-shadow: inset 0 0 0 3px var(--cx-brass-inset), inset 0 0 0 4px var(--cx-brass-hover), 0 0 12px rgba(245, 165, 36, 0.25); outline: none; }
.cx-plaque.cx-can { cursor: pointer; border-color: var(--cx-brass-can); }
.cx-plaque.cx-have { border-color: var(--cx-brass-have-line); background: var(--cx-brass-have-bg);
  box-shadow: inset 0 0 0 3px var(--cx-brass-have-inset), inset 0 0 0 4px var(--cx-brass-can), 0 0 14px rgba(255, 210, 122, 0.3); color: var(--cx-brass-have-text); }
.cx-plaque.cx-unified { padding: 9px 14px 8px; border-width: 2px; }
.cx-rivet { position: absolute; top: 6px; width: 5px; height: 5px; border-radius: 50%; background: var(--cx-rivet); }
.cx-rivet-l { left: 6px; }
.cx-rivet-r { right: 6px; }
/* 455 (Matt, Dec 22): a diamond a branch: hollow while that Axiom isn't free, filled and
   glowing (.cx-ax-glow) while it is free or paying for this Theorem. */
.cx-plaque-studs { display: flex; gap: 5px; }
.cx-stud { display: flex; }
.cx-stud svg { display: block; width: 19px; height: 19px; overflow: visible; }
.cx-stud path { fill: var(--cx-stud-well); stroke: currentColor; stroke-width: 2.2; stroke-linejoin: round; }
.cx-stud-full path { fill: currentColor; }
.cx-plaque-name { font-size: 12.5px; font-weight: 600; letter-spacing: 1.2px; text-transform: uppercase; color: var(--cx-brass-name); }
.cx-plaque-text { font-size: 11px; line-height: 1.3; color: var(--cx-brass-sub); }
.cx-plaque.cx-have .cx-plaque-text { color: inherit; }
.cx-plaque-state { font-size: 11px; color: var(--cx-brass-cost); letter-spacing: 1px; }
@media (max-height: 860px) {
  .cx-side { padding-top: 16px; padding-bottom: 16px; }
  .cx-case-well { gap: 5px; padding: 6px; }
  .cx-plaque, .cx-plaque.cx-unified { padding: 4px 12px 3px; gap: 1px; }
  .cx-plaque-name { font-size: 11.5px; }
  .cx-plaque-text { font-size: 10px; line-height: 1.2; }
  .cx-plaque-state { font-size: 10px; }
  .cx-stud svg { width: 17px; height: 17px; }
}
`;
