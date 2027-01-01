// The splash screen's background (632, 637; Matt): one still painting over the whole window, darkened
// where the text sits, with quiet motion in small pieces laid over it. What they are, where they sit
// and every number of the motion: splashScene.ts; where each is at a moment: splashMotion.ts. Here
// they are drawn, and one timer moves them by opacity and transform alone. It stops while the tab
// is hidden, under the system's reduced-motion setting, and with the splash. The stage keeps the
// painting's shape (style.css `.splash-stage` covers the window with it, anchored to its right).

import type { RefObject } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import { MOTION, SCENE } from './splashScene';
import { splashMotion, stillFrame, type SplashFrame } from './splashMotion';

/** A page held up (the engine loading) carries on where it was: no step is longer than this. */
const LONGEST_STEP_MS = 250;

/** `menu`: the title and the page over the painting, its children the boxes the excavator
 * keeps clear of. */
export function SplashBackground({ menu }: { menu: RefObject<HTMLElement | null> }) {
  const stage = useRef<HTMLDivElement>(null);
  const lights = useRef<(HTMLImageElement | null)[]>([]);
  const digger = useRef<HTMLDivElement>(null);
  const arm = useRef<HTMLImageElement>(null);
  const shuttle = useRef<HTMLDivElement>(null);
  const [painted, setPainted] = useState(false);
  const [covered, setCovered] = useState(false);
  const { excavator: x } = SCENE;

  // Layout effects: both are undone as the splash goes, before the page runs anything else.
  useLayoutEffect(() => {
    if (!painted) return;
    const draw = (f: SplashFrame) => {
      if (!stage.current) return;
      f.lights.forEach((v, i) => set(lights.current[i], 'opacity', v.toFixed(2)));
      // A percent of its own width, so it keeps its place as the window changes.
      set(digger.current, 'transform', `translateX(${(((f.excavator.x - x.from) / x.w) * 100).toFixed(2)}%)`);
      set(arm.current, 'transform', `rotate(${f.excavator.arm.toFixed(1)}deg)`);
      set(shuttle.current, 'opacity', f.shuttle ? f.shuttle.opacity.toFixed(2) : '0');
      if (f.shuttle) set(shuttle.current, 'transform', `translate(${f.shuttle.x.toFixed(3)}%, ${f.shuttle.y.toFixed(3)}%)`);
      stage.current.dataset.doing = f.doing;
    };
    const still = matchMedia('(prefers-reduced-motion: reduce)');
    let at = splashMotion(SCENE, MOTION);
    // A browser check can run its clock faster (`window.hhSplashSpeed`).
    const speed = (window as unknown as { hhSplashSpeed?: number }).hhSplashSpeed ?? 1;
    let clock = 0;
    let last = 0;
    let timer = 0;
    const step = () => {
      const now = performance.now();
      clock += (Math.min(now - last, LONGEST_STEP_MS) / 1000) * speed;
      last = now;
      draw(at(clock));
    };
    const run = () => {
      clearInterval(timer);
      timer = 0;
      if (still.matches) {
        draw(stillFrame(SCENE, MOTION));
        // Turned off again, it sets off from here.
        at = splashMotion(SCENE, MOTION);
        clock = 0;
      } else if (!document.hidden) {
        last = performance.now();
        step();
        timer = window.setInterval(step, MOTION.stepMs);
      }
    };
    run();
    still.addEventListener('change', run);
    document.addEventListener('visibilitychange', run);
    return () => {
      clearInterval(timer);
      still.removeEventListener('change', run);
      document.removeEventListener('visibilitychange', run);
    };
  }, [painted]);

  // Whenever the splash draws (another page opened in it), and as a box or the window changes size.
  useLayoutEffect(() => {
    const over = menu.current!;
    const measure = () => {
      if (!stage.current) return;
      const s = stage.current.getBoundingClientRect();
      const ground = {
        left: s.left + (s.width * (x.from - ROOM)) / 100,
        right: s.left + (s.width * x.to) / 100,
        top: s.top + (s.height * (x.y - ROOM)) / 100,
        bottom: s.top + (s.height * (x.y + x.h)) / 100,
      };
      setCovered(
        [...over.children].some((c) => {
          const r = c.getBoundingClientRect();
          return r.left < ground.right && r.right > ground.left && r.top < ground.bottom && r.bottom > ground.top;
        }),
      );
    };
    const sizes = new ResizeObserver(measure);
    sizes.observe(stage.current!);
    for (const c of over.children) sizes.observe(c);
    window.addEventListener('resize', measure);
    over.addEventListener('scroll', measure);
    measure();
    return () => {
      sizes.disconnect();
      window.removeEventListener('resize', measure);
      over.removeEventListener('scroll', measure);
    };
  });

  return (
    <div class="splash-bg" aria-hidden="true">
      <div class="splash-stage" ref={stage}>
        <img class="splash-painting" src={SCENE.painting} alt="" draggable={false} onLoad={() => setPainted(true)} />
        {painted && (
          <>
            <div class="splash-shuttle" ref={shuttle}>
              <i />
            </div>
            {SCENE.lights.map((l, i) => (
              <img
                key={l.id}
                ref={(e) => {
                  lights.current[i] = e;
                }}
                class="splash-light"
                data-light={l.id}
                src={l.image}
                alt=""
                draggable={false}
                style={{ left: `${l.x}%`, top: `${l.y}%`, width: `${l.w}%` }}
              />
            ))}
            <div class={`splash-excavator${covered ? ' is-covered' : ''}`} ref={digger} style={{ left: `${x.from}%`, top: `${x.y}%`, width: `${x.w}%`, height: `${x.h}%` }}>
              <img src={x.body.image} alt="" draggable={false} style={{ left: `${x.body.x}%`, top: `${x.body.y}%`, width: `${x.body.w}%` }} />
              <img
                ref={arm}
                src={x.arm.image}
                alt=""
                draggable={false}
                style={{ left: `${x.arm.x}%`, top: `${x.arm.y}%`, width: `${x.arm.w}%`, transformOrigin: `${x.arm.pivot[0]}% ${x.arm.pivot[1]}%` }}
              />
            </div>
          </>
        )}
      </div>
    </div>
  );
}

/** Clear space kept over the excavator and before it, for its raised arm, in percent of the painting. */
const ROOM = 1.5;

/** Writes a style only when it changed, so a step that moves nothing costs nothing. */
function set(e: HTMLElement | null, k: 'opacity' | 'transform', v: string): void {
  if (e && e.dataset[k] !== v) {
    e.dataset[k] = v;
    e.style[k] = v;
  }
}
