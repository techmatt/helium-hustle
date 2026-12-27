// The space battle's canvas pieces (209): the starfield backdrop and each unit type's
// silhouette, for the arrival's picture (`flock/world.ts`), the Space screen (`spaceDraw.ts`)
// and the readouts' icons (BattleView.tsx). Display only: no rule lives here.
// Spec: docs/ui/battle-view.md.

import { DEFS, LOOK, type Def } from './battleData';

export type Pt = { x: number; y: number };

/** Sizes a canvas to its box at the screen's pixel ratio, so drawing is in CSS pixels;
 * returns the box's width and height. */
export function fitCanvas(c: HTMLCanvasElement, ctx: CanvasRenderingContext2D): [number, number] {
  const d = window.devicePixelRatio || 1;
  const w = c.clientWidth;
  const h = c.clientHeight;
  if (c.width !== Math.round(w * d) || c.height !== Math.round(h * d)) {
    c.width = Math.round(w * d);
    c.height = Math.round(h * d);
  }
  ctx.setTransform(d, 0, 0, d, 0, 0);
  return [w, h];
}

function hash(n: number): number {
  let t = (n * 0x9e3779b1) | 0;
  t = Math.imul(t ^ (t >>> 16), 0x85ebca6b);
  t = Math.imul(t ^ (t >>> 13), 0xc2b2ae35);
  return ((t ^ (t >>> 16)) >>> 0) / 4294967296;
}

const STARS = Array.from({ length: 220 }, (_, i) => ({ x: hash(i * 3 + 1), y: hash(i * 3 + 2), r: 0.4 + hash(i * 3 + 3) * 1.2, o: 0.2 + hash(i * 7 + 5) * 0.6 }));

export const lerp = (a: Pt, b: Pt, k: number): Pt => ({ x: a.x + (b.x - a.x) * k, y: a.y + (b.y - a.y) * k });

function poly(ctx: CanvasRenderingContext2D, pts: number[][]): void {
  ctx.beginPath();
  pts.forEach(([x, y], i) => (i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y)));
  ctx.closePath();
}

/** A type's silhouette, facing +x, `s` its size. */
function drawShape(ctx: CanvasRenderingContext2D, def: Def, s: number, px: number, now: number, id: number): void {
  const look = LOOK[def.id];
  ctx.fillStyle = look.color;
  ctx.strokeStyle = look.trim;
  ctx.lineWidth = Math.min(1.2 * px, s * 0.12);
  ctx.lineJoin = 'round';
  switch (def.id) {
    case 'picket': // a swept chevron: fast flak
      poly(ctx, [[s, 0], [-0.8 * s, 0.75 * s], [-0.35 * s, 0], [-0.8 * s, -0.75 * s]]);
      ctx.fill();
      ctx.stroke();
      break;
    case 'cutter': // a long dart with a lens at the nose: the laser
      poly(ctx, [[1.3 * s, 0], [-0.8 * s, 0.45 * s], [-0.55 * s, 0], [-0.8 * s, -0.45 * s]]);
      ctx.fill();
      ctx.stroke();
      ctx.fillStyle = '#ffffff';
      ctx.beginPath();
      ctx.arc(0.7 * s, 0, 0.16 * s, 0, Math.PI * 2);
      ctx.fill();
      break;
    case 'hornet': // a box with fins and two pods: missiles
      ctx.fillRect(-0.7 * s, -0.42 * s, 1.4 * s, 0.84 * s);
      ctx.strokeRect(-0.7 * s, -0.42 * s, 1.4 * s, 0.84 * s);
      poly(ctx, [[-0.7 * s, -0.42 * s], [-1.05 * s, -0.8 * s], [-0.35 * s, -0.42 * s]]);
      ctx.fill();
      poly(ctx, [[-0.7 * s, 0.42 * s], [-1.05 * s, 0.8 * s], [-0.35 * s, 0.42 * s]]);
      ctx.fill();
      ctx.fillStyle = '#ff9a3d';
      ctx.fillRect(-0.2 * s, -0.7 * s, 0.7 * s, 0.24 * s);
      ctx.fillRect(-0.2 * s, 0.46 * s, 0.7 * s, 0.24 * s);
      break;
    case 'tender': // a round hull with a cross: repair
      ctx.beginPath();
      ctx.arc(0, 0, 0.72 * s, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
      ctx.strokeStyle = '#0b3d1a';
      ctx.lineWidth = 0.22 * s;
      ctx.beginPath();
      ctx.moveTo(-0.4 * s, 0);
      ctx.lineTo(0.4 * s, 0);
      ctx.moveTo(0, -0.4 * s);
      ctx.lineTo(0, 0.4 * s);
      ctx.stroke();
      break;
    case 'ranger': // a needle: the railgun's long barrel
      ctx.strokeStyle = look.trim;
      ctx.lineWidth = 0.16 * s;
      ctx.beginPath();
      ctx.moveTo(-0.6 * s, 0);
      ctx.lineTo(1.6 * s, 0);
      ctx.stroke();
      poly(ctx, [[0.3 * s, 0], [-0.3 * s, 0.42 * s], [-0.9 * s, 0], [-0.3 * s, -0.42 * s]]);
      ctx.fill();
      break;
    case 'carrier': // a long deck with bays: missiles and flak
      roundRect(ctx, -1.1 * s, -0.5 * s, 2.2 * s, 1 * s, 0.25 * s);
      ctx.fill();
      ctx.stroke();
      ctx.fillStyle = '#0d1f3d';
      ctx.fillRect(-0.85 * s, -0.12 * s, 1.6 * s, 0.24 * s);
      ctx.fillStyle = '#ffd35f';
      for (const x of [-0.6, -0.1, 0.4]) {
        ctx.fillRect(x * s, -0.42 * s, 0.22 * s, 0.14 * s);
        ctx.fillRect(x * s, 0.28 * s, 0.22 * s, 0.14 * s);
      }
      break;
    case 'aegis': // 248: the supership, drawn here as a Dreadnought twice its size (LOOK; 261: its phoenix sprite is the Space screen's)
    case 'dreadnought': // a long hexagonal hull, a spine and a forward turret: laser, rail, flak
      poly(ctx, [[1.3 * s, 0], [0.8 * s, 0.42 * s], [-1 * s, 0.42 * s], [-1.2 * s, 0], [-1 * s, -0.42 * s], [0.8 * s, -0.42 * s]]);
      ctx.fill();
      ctx.stroke();
      ctx.strokeStyle = '#5b6b84';
      ctx.lineWidth = 0.1 * s;
      ctx.beginPath();
      ctx.moveTo(-0.9 * s, 0);
      ctx.lineTo(1.6 * s, 0);
      ctx.stroke();
      ctx.fillStyle = '#e8f6ff';
      ctx.beginPath();
      ctx.arc(0.55 * s, 0, 0.18 * s, 0, Math.PI * 2);
      ctx.arc(-0.35 * s, 0, 0.14 * s, 0, Math.PI * 2);
      ctx.fill();
      break;
    case 'ark': // a ring with a cross at its hub: the fleet's repair yard
      ctx.lineWidth = 0.3 * s;
      ctx.strokeStyle = look.color;
      ctx.beginPath();
      ctx.arc(0, 0, 0.8 * s, 0, Math.PI * 2);
      ctx.stroke();
      ctx.lineWidth = 0.06 * s;
      ctx.strokeStyle = look.trim;
      ctx.stroke();
      ctx.fillStyle = look.trim;
      ctx.fillRect(-0.4 * s, -0.12 * s, 0.8 * s, 0.24 * s);
      ctx.fillRect(-0.12 * s, -0.4 * s, 0.24 * s, 0.8 * s);
      for (let k = 0; k < 4; k++) {
        const a = (k / 4) * Math.PI * 2 + now / 2400;
        ctx.beginPath();
        ctx.arc(Math.cos(a) * 0.8 * s, Math.sin(a) * 0.8 * s, 0.14 * s, 0, Math.PI * 2);
        ctx.fill();
      }
      break;
    case 'drone':
      poly(ctx, [[s, 0], [-0.7 * s, 0.65 * s], [-0.7 * s, -0.65 * s]]);
      ctx.fill();
      break;
    case 'lancer':
      poly(ctx, [[1.2 * s, 0], [0, 0.55 * s], [-0.9 * s, 0], [0, -0.55 * s]]);
      ctx.fill();
      ctx.stroke();
      break;
    case 'scout': // a thin open ring round an eye: it watches, it has no weapons
    case 'surveyor': {
      ctx.lineWidth = Math.max(1.2 * px, s * 0.16);
      ctx.beginPath();
      ctx.arc(0, 0, s, 0.35, Math.PI * 2 - 0.35);
      ctx.stroke();
      if (def.id === 'surveyor') {
        ctx.beginPath();
        ctx.arc(0, 0, 0.7 * s, 0, Math.PI * 2);
        ctx.stroke();
      }
      ctx.beginPath();
      ctx.arc(0.15 * s, 0, 0.38 * s, 0, Math.PI * 2);
      ctx.fill();
      break;
    }
    case 'mothership': {
      ctx.globalAlpha = 0.14;
      ctx.fillStyle = '#ff4d3d';
      ctx.beginPath();
      ctx.arc(0, 0, 1.5 * s, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 1;
      ctx.fillStyle = look.color;
      ctx.lineWidth = 2.5 * px;
      poly(ctx, Array.from({ length: 6 }, (_, i) => [Math.cos((i / 6) * Math.PI * 2) * s, Math.sin((i / 6) * Math.PI * 2) * s]));
      ctx.fill();
      ctx.stroke();
      ctx.strokeStyle = '#ff8a3d';
      ctx.lineWidth = 1.5 * px;
      ctx.setLineDash([6 * px, 6 * px]);
      ctx.lineDashOffset = now / 40;
      ctx.beginPath();
      ctx.arc(0, 0, 0.62 * s, 0, Math.PI * 2);
      ctx.stroke();
      ctx.setLineDash([]);
      ctx.fillStyle = '#ffb347';
      ctx.globalAlpha = 0.6 + 0.4 * Math.sin(now / 200 + id);
      ctx.beginPath();
      ctx.arc(0, 0, 0.22 * s, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 1;
      break;
    }
  }
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number): void {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
}

/** 319: the backdrop's faint nebulae, fixed on the canvas (scenery, not the field). */
const NEBULAE = [
  { x: 0.18, y: 0.22, r: 0.55, c: '60,40,120' },
  { x: 0.85, y: 0.78, r: 0.6, c: '20,70,110' },
  { x: 0.7, y: 0.12, r: 0.35, c: '110,30,60' },
];

/** The field's backdrop, for the Space screen (`spaceDraw.ts`) and the arrival's picture (`flock/world.ts`). */
export function drawBackdrop(ctx: CanvasRenderingContext2D, w: number, h: number): void {
  ctx.fillStyle = '#04060c';
  ctx.fillRect(0, 0, w, h);
  const m = Math.max(w, h);
  for (const n of NEBULAE) {
    const g = ctx.createRadialGradient(n.x * w, n.y * h, 0, n.x * w, n.y * h, n.r * m);
    g.addColorStop(0, `rgba(${n.c},0.16)`);
    g.addColorStop(1, `rgba(${n.c},0)`);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, w, h);
  }
  for (const s of STARS) {
    ctx.globalAlpha = s.o;
    ctx.fillStyle = '#cfd8ff';
    ctx.beginPath();
    ctx.arc(s.x * w, s.y * h, s.r, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}

/** A unit type's silhouette, a sprite's stand-in until its art loads (`spaceDraw.ts`). */
export function drawUnit(ctx: CanvasRenderingContext2D, defIdx: number, s: number, px: number, now: number, id: number): void {
  drawShape(ctx, DEFS[defIdx], s, px, now, id);
}

/** A type's silhouette for the legend (a small canvas, facing +x). */
export function drawIcon(canvas: HTMLCanvasElement, defIdx: number): void {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const def = DEFS[defIdx];
  const d = window.devicePixelRatio || 1;
  canvas.width = canvas.clientWidth * d;
  canvas.height = canvas.clientHeight * d;
  ctx.setTransform(d, 0, 0, d, 0, 0);
  ctx.clearRect(0, 0, canvas.clientWidth, canvas.clientHeight);
  ctx.translate(canvas.clientWidth / 2, canvas.clientHeight / 2);
  const s = def.boss ? 7.5 : def.big ? 7 : def.id === 'drone' ? 4.5 : 6.5;
  drawShape(ctx, def, s, 0.6, 0, 1);
}
