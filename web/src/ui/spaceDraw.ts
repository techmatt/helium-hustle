// The Space screen's field (241): one fixed, close framing of Earth, the Moon off to one
// side, the swarm's scouts and Earth's warships, drawn with Matt's picked art
// (`src/assets/space/<id>.webp`: `space_art` for Earth, the Moon and Earth's ships, cut by
// experiments/results/241_space_view_rework/cut_sprites.py with `swarm_art`'s Resonator;
// the crystal Scout, Surveyor, Shard and Lancer and AEGIS from `first_contact_art_r1`/`_r2`,
// cut by experiments/results/261_wire_first_contact_art/cut.py).
// Display only: where each unit is drawn is spacePlace.ts's (the framing, sizes, trips,
// drift and parking orbit). Earth's warships, and a scout while they fight it, are drawn
// as flocks over this (338, `flock/space.ts`); a scout with no ship on it scans Earth (596).
// Rules: docs/rules/scouts.md; spec: docs/ui/space.md.

import type { ScoutView, SwarmView } from '../engine';
import { stems } from './assets';
import { DEFS, defIndex } from './battleData';
import { drawBackdrop, drawUnit, type Pt } from './battleDraw';
import { earthGlobe } from './earthGlobe';
import { frameOf, sizeOf, type Cam, type Frame } from './spacePlace';

export const SPACE_ART: Record<string, string> = stems(
  import.meta.glob<string>('../assets/space/*.webp', { eager: true, query: '?url', import: 'default' }),
);

const IMAGES: Record<string, HTMLImageElement> = {};
/** The painting of `id` (`SPACE_ART`), once it has loaded; the first call starts it loading. */
export function image(id: string): HTMLImageElement | null {
  const url = SPACE_ART[id];
  if (!url || typeof Image === 'undefined') return null;
  let im = IMAGES[id];
  if (!im) {
    im = new Image();
    im.src = url;
    IMAGES[id] = im;
  }
  return im.complete && im.naturalWidth > 0 ? im : null;
}

function sprite(ctx: CanvasRenderingContext2D, id: string, size: number, px: number, now: number, seed: number): void {
  const im = image(id);
  if (!im) {
    drawUnit(ctx, defIndex(id), size * 0.4, px, now, seed);
    return;
  }
  const k = size / Math.max(im.naturalWidth, im.naturalHeight);
  const w = im.naturalWidth * k;
  const h = im.naturalHeight * k;
  ctx.drawImage(im, -w / 2, -h / 2, w, h);
}

function hullBar(ctx: CanvasRenderingContext2D, p: Pt, width: number, top: number, share: number, px: number, hues: [string, string, string]): void {
  ctx.fillStyle = hues[0];
  ctx.fillRect(p.x - width / 2, top, width, 4 * px);
  ctx.fillStyle = share > 0.5 ? hues[1] : hues[2];
  ctx.fillRect(p.x - width / 2, top, width * Math.max(0, share), 4 * px);
}

/** The swarm's glow per scout type (its art's: Scout violet-magenta, Surveyor cyan). */
const GLOW: Record<string, string> = { scout: '#d65cff', surveyor: '#4fe3ff' };

/** A scout's scan of Earth (596, Matt: a reason to sit there, never an attack): a wide faint beam
 * from its crystals sweeps once across Earth's face, then rests. Seconds a sweep and a rest,
 * the beam's half-angle, and its strength at the scout and on Earth. */
const SCAN_S = 4.5;
const SCAN_REST_S = 2.5;
const SCAN_HALF = 0.055;
const SCAN_ALPHA = { scout: 0.34, earth: 0.12, patch: 0.3 };
function drawScan(ctx: CanvasRenderingContext2D, f: Frame, s: ScoutView, p: Pt, now: number): void {
  const t = (now / 1000 + s.number * 2.3) % (SCAN_S + SCAN_REST_S);
  const d = Math.hypot(p.x, p.y);
  if (t >= SCAN_S || d <= f.earth * 1.05) return;
  const k = t / SCAN_S;
  const fade = Math.sin(Math.PI * k) ** 0.7;
  const glow = GLOW[s.kind] ?? '#4fe3ff';
  // Side to side over most of the disc as the scout sees it, one way and then the other.
  const way = Math.floor((now / 1000 + s.number * 2.3) / (SCAN_S + SCAN_REST_S)) % 2 ? -1 : 1;
  const off = Math.asin(f.earth / d) * 0.72 * -Math.cos(Math.PI * k) * way;
  const a = Math.atan2(-p.y, -p.x) + off;
  // Where the beam's middle meets the disc's edge, and a little way over its face.
  const enter = d * Math.cos(off) - Math.sqrt(Math.max(0, f.earth ** 2 - (d * Math.sin(off)) ** 2));
  const end = enter + f.earth * 0.42;
  ctx.save();
  ctx.globalCompositeOperation = 'lighter';
  const beam = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, end);
  const at = (share: number, alpha: number) => beam.addColorStop(share, `${glow}${Math.round(255 * alpha * fade).toString(16).padStart(2, '0')}`);
  at(0, SCAN_ALPHA.scout);
  at(enter / end, SCAN_ALPHA.earth);
  at(1, 0);
  ctx.fillStyle = beam;
  ctx.beginPath();
  ctx.moveTo(p.x, p.y);
  ctx.arc(p.x, p.y, end, a - SCAN_HALF, a + SCAN_HALF);
  ctx.closePath();
  ctx.fill();
  // The ground it reads: a soft patch on Earth's face, never past its edge.
  const c = { x: p.x + Math.cos(a) * (enter + f.earth * 0.2), y: p.y + Math.sin(a) * (enter + f.earth * 0.2) };
  const r = f.earth * 0.24;
  const patch = ctx.createRadialGradient(c.x, c.y, 0, c.x, c.y, r);
  patch.addColorStop(0, glow);
  patch.addColorStop(1, `${glow}00`);
  ctx.beginPath();
  ctx.arc(0, 0, f.earth * 0.985, 0, Math.PI * 2);
  ctx.clip();
  ctx.globalAlpha = SCAN_ALPHA.patch * fade;
  ctx.fillStyle = patch;
  ctx.fillRect(c.x - r, c.y - r, 2 * r, 2 * r);
  ctx.restore();
}

/** Draws the field under the flocks: `now` is the page's clock in ms, `paths` each scout's drawn
 * place and the way it just came, oldest first. Scouts numbered in `flocked` (fought now)
 * are the flocks' to draw. `cam` is the camera (339: it follows a scout fight): the field
 * point at the canvas's center and a zoom on the fixed framing. Returns the frame with its
 * `scale` the zoomed one, left transformed to it (Earth at the origin, field units): the
 * caller draws the flocks, then restores. */
export function drawSpace(ctx: CanvasRenderingContext2D, w: number, h: number, sw: SwarmView, now: number, flocked: Set<number>, paths: Map<number, Pt[]>, cam: Cam): Frame {
  drawBackdrop(ctx, w, h);
  const f0 = frameOf(sw, w, h);
  const f = { ...f0, scale: f0.scale * cam.z };
  ctx.save();
  ctx.translate(w / 2, h / 2);
  ctx.scale(f.scale, f.scale);
  ctx.translate(-cam.x, -cam.y);
  const px = 1 / f.scale;
  // Earth, and the Moon off to its upper right.
  const air = ctx.createRadialGradient(0, 0, f.earth * 0.95, 0, 0, f.earth * 1.18);
  air.addColorStop(0, 'rgba(90, 160, 255, 0.22)');
  air.addColorStop(1, 'rgba(90, 160, 255, 0)');
  ctx.fillStyle = air;
  ctx.beginPath();
  ctx.arc(0, 0, f.earth * 1.18, 0, Math.PI * 2);
  ctx.fill();
  for (const [id, at] of [['earth', { x: 0, y: 0 }], ['moon', f.moon]] as const) {
    const im = image(id);
    const size = sizeOf(f, id);
    // The turning Earth (596), else its still painting.
    const globe = id === 'earth' ? earthGlobe(ctx, size, now) : null;
    if (globe) ctx.drawImage(globe, at.x - size / 2, at.y - size / 2, size, size);
    else if (im) {
      const k = size / Math.max(im.naturalWidth, im.naturalHeight);
      ctx.drawImage(im, at.x - (im.naturalWidth * k) / 2, at.y - (im.naturalHeight * k) / 2, im.naturalWidth * k, im.naturalHeight * k);
    } else {
      ctx.fillStyle = id === 'earth' ? '#2a6fb8' : '#8d9097';
      ctx.beginPath();
      ctx.arc(at.x, at.y, size / 2, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  // Scouts: their scans of Earth, then each with a trail while it darts, its sprite and hull bar.
  for (const s of sw.scouts) {
    const p = paths.get(s.number)?.at(-1);
    if (p && !flocked.has(s.number)) drawScan(ctx, f, s, p, now);
  }
  for (const s of sw.scouts) {
    const path = paths.get(s.number);
    const p = path?.at(-1);
    if (!path || !p || flocked.has(s.number)) continue;
    const size = sizeOf(f, s.kind);
    const glow = GLOW[s.kind] ?? '#4fe3ff';
    if (Math.hypot(p.x - path[0].x, p.y - path[0].y) > size) {
      ctx.strokeStyle = glow;
      ctx.lineWidth = size * 0.25;
      ctx.lineCap = 'round';
      for (let k = 1; k < path.length; k++) {
        ctx.globalAlpha = (0.6 * k) / path.length;
        ctx.beginPath();
        ctx.moveTo(path[k - 1].x, path[k - 1].y);
        ctx.lineTo(path[k].x, path[k].y);
        ctx.stroke();
      }
      ctx.globalAlpha = 1;
    }
    const halo = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, size * 1.1);
    halo.addColorStop(0, glow);
    halo.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.globalAlpha = 0.22;
    ctx.fillStyle = halo;
    ctx.beginPath();
    ctx.arc(p.x, p.y, size * 1.1, 0, Math.PI * 2);
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.save();
    ctx.translate(p.x, p.y);
    ctx.rotate(Math.sin(now / 2600 + s.number) * 0.25);
    sprite(ctx, s.kind, size, px, now, s.number);
    ctx.restore();
    hullBar(ctx, p, size * 1.3, p.y - size * 0.75 - 6 * px, Number(s.hull) / Number(s.max_hull), px, ['#2a1a14', '#ffb03d', '#ff4d3d']);
  }
  return f;
}

/** A type's sprite as a small picture for the side panel (its name and what it does on
 * hover), or nothing when the type has no art. */
export function artUrl(id: string): string | undefined {
  return SPACE_ART[id];
}

export const typeName = (id: string): string => DEFS[defIndex(id)]?.name ?? id;
export const typeDoes = (id: string): string => DEFS[defIndex(id)]?.does ?? '';
