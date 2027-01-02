// A finished ship's popup (667): a band of space with the ship leaving the Moon, its engines lit and
// Earth far off, then its line of story, which of its class it is, and Earth's fleet with it. The
// Space screen's own paintings, cut larger (`src/assets/space/large/`, by
// experiments/results/667_funding_limits_and_ship_popup/cut_large.py). `size` is the scene's and the
// popup's: `large` for a ship built once a timeline (AEGIS, the engine's `flagship`).
// Display only: every number is the engine's `ShipDoneView`. Spec: docs/ui/ship-popup.md.

import { useEffect, useRef } from 'preact/hooks';
import type { ShipDoneView } from '../engine';
import { num, numsApart } from '../format';
import { panelText } from '../panelText';
import { stems } from './assets';
import { drawBackdrop, fitCanvas } from './battleDraw';
import { PanelLine } from './common';
import { earthGlobe } from './earthGlobe';
import { image as smallImage } from './spaceDraw';

const LARGE: Record<string, string> = stems(
  import.meta.glob<string>('../assets/space/large/*.webp', { eager: true, query: '?url', import: 'default' }),
);

export type SceneSize = 'normal' | 'large';

/** Each ship's engines in its painting, as shares of its width and height: how far in the nozzles'
 * mouths are, each one's height, a mouth's half height, and the flame's color. */
interface Engines {
  x: number;
  ys: number[];
  r: number;
  hue: string;
}
const BLUE = '110, 190, 255';
const GOLD = '255, 190, 90';
const ENGINES: Record<string, Engines> = {
  tender: { x: 0.05, ys: [0.34, 0.68], r: 0.06, hue: BLUE },
  hornet: { x: 0.05, ys: [0.385, 0.627], r: 0.08, hue: BLUE },
  cutter: { x: 0.05, ys: [0.35, 0.65], r: 0.1, hue: GOLD },
  ranger: { x: 0.05, ys: [0.35, 0.655], r: 0.08, hue: BLUE },
  carrier: { x: 0.04, ys: [0.43, 0.6, 0.765], r: 0.065, hue: GOLD },
  dreadnought: { x: 0.04, ys: [0.27, 0.5, 0.735], r: 0.085, hue: BLUE },
  aegis: { x: 0.11, ys: [0.425, 0.497, 0.57], r: 0.024, hue: BLUE },
};

const TAU = Math.PI * 2;

/** The paintings a scene draws, loading from its mount. */
function load(id: string): HTMLImageElement | null {
  const url = LARGE[id];
  if (!url) return null;
  const im = new Image();
  im.src = url;
  return im;
}
const ready = (im: HTMLImageElement | null): im is HTMLImageElement => !!im && im.complete && im.naturalWidth > 0;

/** The scene at `t` seconds, on a field `w` by `h`. */
function draw(ctx: CanvasRenderingContext2D, w: number, h: number, t: number, id: string, art: { ship: HTMLImageElement | null; moon: HTMLImageElement | null }): void {
  drawBackdrop(ctx, w, h);
  // Earth in the distance, with its air.
  const er = h * 0.13;
  const ex = w * 0.86;
  const ey = h * 0.27;
  const air = ctx.createRadialGradient(ex, ey, er * 0.9, ex, ey, er * 1.5);
  air.addColorStop(0, 'rgba(90, 160, 255, 0.35)');
  air.addColorStop(1, 'rgba(90, 160, 255, 0)');
  ctx.fillStyle = air;
  ctx.fillRect(ex - er * 1.5, ey - er * 1.5, er * 3, er * 3);
  const earth = earthGlobe(ctx, er * 2, t * 1000) ?? smallImage('earth');
  if (earth) ctx.drawImage(earth, ex - er, ey - er, er * 2, er * 2);
  // The Moon below: the top of a disc wider than the band, sliding slowly back under the ship.
  const mr = w * 0.62;
  const moon = ready(art.moon) ? art.moon : smallImage('moon');
  if (moon) ctx.drawImage(moon, w * 0.4 - mr - w * 0.03 * Math.sin(t / 23), h * 0.72, mr * 2, mr * 2);
  // The ship, nose a little up, drifting.
  const ship = ready(art.ship) ? art.ship : smallImage(id);
  if (!ship) return;
  const k = Math.min((w * 0.62) / ship.naturalWidth, (h * 0.74) / ship.naturalHeight);
  const sw = ship.naturalWidth * k;
  const sh = ship.naturalHeight * k;
  ctx.save();
  ctx.translate(w * 0.47 + w * 0.018 * Math.sin(t / 5.3), h * 0.47 + h * 0.022 * Math.sin(t / 3.7));
  ctx.rotate(-0.1 + 0.012 * Math.sin(t / 4.9));
  ctx.drawImage(ship, -sw / 2, -sh / 2, sw, sh);
  const e = ENGINES[id];
  if (e) {
    ctx.globalCompositeOperation = 'lighter';
    e.ys.forEach((y, i) => {
      const r = e.r * sh;
      const long = sw * 0.24 * (1 + 0.07 * Math.sin(t * 9 + i * 2.1) + 0.05 * Math.sin(t * 23 + i));
      const x0 = -sw / 2 + e.x * sw;
      const y0 = -sh / 2 + y * sh;
      const flame = ctx.createLinearGradient(x0, 0, x0 - long, 0);
      flame.addColorStop(0, `rgba(${e.hue}, 0.85)`);
      flame.addColorStop(0.35, `rgba(${e.hue}, 0.35)`);
      flame.addColorStop(1, `rgba(${e.hue}, 0)`);
      ctx.fillStyle = flame;
      ctx.beginPath();
      ctx.moveTo(x0, y0 - r);
      ctx.quadraticCurveTo(x0 - long * 0.5, y0 - r * 0.7, x0 - long, y0);
      ctx.quadraticCurveTo(x0 - long * 0.5, y0 + r * 0.7, x0, y0 + r);
      ctx.fill();
      const glow = ctx.createRadialGradient(x0, y0, 0, x0, y0, r * 2.6);
      glow.addColorStop(0, `rgba(${e.hue}, 0.6)`);
      glow.addColorStop(1, `rgba(${e.hue}, 0)`);
      ctx.fillStyle = glow;
      ctx.beginPath();
      ctx.arc(x0, y0, r * 2.6, 0, TAU);
      ctx.fill();
    });
  }
  ctx.restore();
}

/** The scene, moving slowly; one still picture under the system's reduced-motion setting. A hidden
 * page gets no frames. */
export function ShipScene({ id, size }: { id: string; size: SceneSize }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const still = matchMedia('(prefers-reduced-motion: reduce)');
    const art = { ship: load(id), moon: load('moon') };
    const from = performance.now();
    let raf = 0;
    // The still picture is drawn again only when its size changes, or while its paintings (the
    // turning Earth's map too, 2 s at most) may still be coming.
    let drawn = '';
    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      const c = canvas.current;
      const ctx = c?.getContext('2d');
      if (!c || !ctx) return;
      const settled = ready(art.ship) && ready(art.moon) && now - from > 2000;
      const key = `${c.clientWidth}x${c.clientHeight}@${window.devicePixelRatio}`;
      if (still.matches && settled && drawn === key) return;
      const [w, h] = fitCanvas(c, ctx);
      if (w > 1 && h > 1) draw(ctx, w, h, still.matches ? 0 : (now - from) / 1000, id, art);
      drawn = still.matches && settled ? key : '';
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, [id]);
  return <canvas ref={canvas} class={`ship-scene ship-scene-${size}`} data-testid="ship-scene" data-ship={id} aria-hidden="true" />;
}

/** Under the scene and the ship's name: its story, which of its class it is this timeline, and
 * Earth's fleet as it joined (the strength as the Space screen counts it). */
export function ShipDone({ name, count, ship }: { name: string; count: number; ship: ShipDoneView }) {
  const whole: [string, string] = [num(ship.before, 0), num(ship.after, 0)];
  const [before, after] = whole[0] === whole[1] ? numsApart(ship.before, ship.after) : whole;
  return (
    <div class="ship-done" data-testid="ship-done">
      <p class="story-text" data-testid="ship-done-story">
        {ship.story}
      </p>
      <p class="ship-done-count" data-testid="ship-done-count">
        {ship.flagship ? <PanelLine id="ship_done.only" vars={{ ship: name }} /> : <PanelLine id="ship_done.count" vars={{ ship: name, count: String(count) }} />}
      </p>
      <dl class="ship-done-figures">
        <div>
          <dt>
            <PanelLine id="ship_done.fleet" />
          </dt>
          <dd data-testid="ship-done-fleet">{num(ship.ships)}</dd>
        </div>
        <div>
          <dt>
            <PanelLine id="ship_done.strength" />
          </dt>
          <dd data-testid="ship-done-strength">
            <span role="img" aria-label={panelText('ship_done.change', { before, after })}>
              <span class="ship-done-before">{before}</span> → {after}
            </span>
          </dd>
        </div>
      </dl>
    </div>
  );
}
