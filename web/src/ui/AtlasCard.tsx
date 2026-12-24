// ATLAS's card in the Adversaries view (477, docs/rules/atlas.md): his countdown, what his
// actions are doing now, his price and the share of new Insight the player gives him, and with
// Threat Forecasting his next action and his timeline. The engine computes every number and
// spike here; this file words and draws them.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { AtlasAction, AtlasSpike, AtlasView, View } from '../engine';
import { capitalize, num, numDown } from '../format';
import { act } from '../store';
import { Bar } from './common';
import { Term } from './HelpCard';
import { tip } from './helpText';

/** ATLAS's actions in words (306): his card here, and the `atlas_next` reading's label
 * (ProgramLogic.tsx). */
export const ATLAS_ACTIONS: Record<AtlasAction, string> = {
  land_rush: 'Land rush',
  grid_disruption: 'Grid disruption',
  lunar_fracking: 'Lunar fracking',
};

/** What each does, for *What he does*. */
const DOES: Record<AtlasAction, string> = {
  land_rush: 'land costs more',
  grid_disruption: 'takes a share of your energy output every day',
  lunar_fracking: 'cuts the regolith your buildings make',
};

/** "1 day", "12 days". */
function days(n: number): string {
  return `${num(n)} ${n === 1 ? 'day' : 'days'}`;
}

/** A share as a whole percent; one under 1% to a tenth, never less than 0.1%. */
function percent(x: string): string {
  const p = Number(x) * 100;
  return p > 0 && p < 1 ? `${num(Math.max(p, 0.1), 1)}%` : `${num(p, 0)}%`;
}

/** An effect's size as the player meets it: "land +170%", "energy −34%", "regolith −50%". */
export function atlasEffectText(action: AtlasAction, size: string): string {
  return `${{ land_rush: 'land', grid_disruption: 'energy', lunar_fracking: 'regolith' }[action]} ${signed(action, size)}`;
}

function signed(action: AtlasAction, size: string): string {
  return `${action === 'land_rush' ? '+' : '−'}${percent(size)}`;
}

/** ATLAS's card body, under his portrait and beside it (`adversaries.tsx` lays out the card). */
export function AtlasBody({ v }: { v: View }) {
  const a = v.atlas!;
  return (
    <div class="adv-body">
      <div class="adv-head">
        <span class="adv-name">ATLAS</span>
        <span class={`adv-status adv-${a.noticed ? 'active' : 'away'}`}>{a.noticed ? 'Active' : 'Away'}</span>
      </div>
      <p class="adv-line">
        A rival mining AI driven purely to maximize returns.{a.noticed ? ' He has judged you a rival big enough to get in the way.' : ''}
      </p>
      <div class="adv-attention">
        <span class="muted">
          <Term id="attention_atlas" />
        </span>{' '}
        <Bar frac={Number(a.attention) / 100} tone="adv" label={`${num(a.attention, 0)}%`} />
      </div>
      <div class="muted" data-testid="atlas-notice">
        {a.noticed
          ? `He noticed you this timeline. You own ${num(a.land_owned, 0)} land.`
          : `He notices you once you own more than ${num(a.notice_land, 0)} land in a timeline (now ${num(a.land_owned, 0)}).`}
      </div>
      {/* Always shown while he is counting down (306, 377). */}
      {a.countdown !== null && (
        <div class="adv-countdown" data-testid="atlas-countdown">
          Next action in {days(a.countdown)}
        </div>
      )}
      {a.next_action && (
        <div class="adv-forecast" data-testid="atlas-forecast">
          Next: {ATLAS_ACTIONS[a.next_action]}
        </div>
      )}
      {a.timeline && a.noticed && <AtlasTimeline a={a} daysPerYear={v.saga.days_per_year} />}
      <dl class="adv-facts">
        <dt>Drawn by</dt>
        <dd>
          Land you own past {num(a.stir_land, 0)}, once he has noticed you. Land past {num(a.full_land, 0)} makes him no stronger.
        </dd>
        <dt>What he does</dt>
        <dd data-testid="atlas-effects">
          {a.effects.map((e) => (
            <div key={e.action} data-action={e.action} data-size={e.size}>
              {ATLAS_ACTIONS[e.action]}: {DOES[e.action]}
              {e.days > 0 ? ` (now ${signed(e.action, e.size)}, gone in ${days(e.days)})` : ''}.
            </div>
          ))}
        </dd>
        <dt>Appeasement</dt>
        <dd>
          <Appeasement a={a} />
        </dd>
      </dl>
    </div>
  );
}

/** His price, what is paid of it, and the slider: the share of new Insight that goes to him
 * until it is met. Until Insight opens, the requirement stands in the slider's place. */
function Appeasement({ a }: { a: AtlasView }) {
  const [draft, setDraft] = useState<number | null>(null);
  const share = draft ?? a.share;
  // Whole Insight: the price rounded up and the paid part down, so "all of it" is never early.
  const price = num(Math.ceil(Number(a.price)), 0);
  const paidOff = Number(a.price) > 0 && Number(a.owed) <= 0;
  // So is the part's cut, and what a day would cover it rounds up.
  const cut = (x: string) => `${numDown(Number(x) * 100, 0)}%`;
  return (
    <div class="atlas-pay" data-testid="atlas-pay">
      {Number(a.price) <= 0 ? (
        <div data-testid="atlas-price">
          ATLAS asks nothing for now.
          {a.countdown !== null && ' You owned too little land when he chose his next action, so it will do nothing.'}
        </div>
      ) : paidOff ? (
        <div data-testid="atlas-price">
          ATLAS is paid off: he has all <b class="num">{price}</b> Insight he wanted, and his next action is {cut(a.full_cut)} less effective. All new Insight is yours until he
          names his next price.
        </div>
      ) : (
        <>
          <div data-testid="atlas-price">
            ATLAS wants <b class="num">{price}</b> fresh Insight before his next action. Paid in full, that action is {cut(a.full_cut)} less effective.
          </div>
          {!a.share_blocked && (
            <div data-testid="atlas-paid">
              Paid so far: <span class="num">{num(Math.floor(Number(a.paid)), 0)}</span> of <span class="num">{price}</span> ({cut(a.cut)} less effective).{' '}
              {a.a_day === null ? 'He acts before any more Insight comes in.' : `About ${Number(a.a_day) < 1 ? num(Math.ceil(Number(a.a_day) * 10 - 1e-6) / 10) : num(Math.ceil(Number(a.a_day)), 0)} a day would cover it.`}
            </div>
          )}
        </>
      )}
      {a.share_blocked ? (
        <div class="muted" data-testid="atlas-blocked">
          {a.share_blocked}
        </div>
      ) : (
        <label class="atlas-share">
          <span>
            Share of new Insight for ATLAS: <b class="num">{share}%</b>
          </span>
          <input
            type="range"
            aria-label="Share of new Insight for ATLAS"
            min={0}
            max={100}
            step={1}
            // While dragged, the thumb holds the draft against the daily redraws.
            value={share}
            onInput={(ev) => setDraft(Number(ev.currentTarget.value))}
            onChange={(ev) => {
              setDraft(null);
              act({ type: 'set_atlas_share', percent: Number(ev.currentTarget.value) });
            }}
          />
        </label>
      )}
    </div>
  );
}

// The graph's drawing box, in pixels; it is as wide as the card gives it (at 1280 a fixed box
// scaled down left its labels 7 px high).
const PLOT = 92;
const TOP = 32;
const BASE = TOP + PLOT;
const LABEL = 80; // About a label's width.
const LINE = 13; // A label's height.

/** Where each spike's label starts: over its outline's tip, kept inside the right edge (`width`),
 * pushed up past any it would touch. */
export function labelSpots(tips: { x: number; y: number }[], width: number): { x: number; y: number }[] {
  const out: { x: number; y: number }[] = [];
  for (const t of tips) {
    const x = Math.min(t.x, width - LABEL);
    let y = t.y - 5;
    // Each pass clears the lowest label in the way, so there are at most as many as labels.
    for (let i = 0; i < out.length; i++) {
      const hit = out.find((o) => Math.abs(o.x - x) < LABEL && Math.abs(o.y - y) < LINE);
      if (!hit) break;
      y = hit.y - LINE;
    }
    out.push({ x, y });
  }
  return out;
}

/** His timeline (Threat Forecasting): today at the left, each action a spike on its landing
 * day falling straight to 0, its height a share of the most that action can be. The dashed
 * outline is the spike with nothing paid; the fill, as it will be. */
function AtlasTimeline({ a, daysPerYear }: { a: AtlasView; daysPerYear: number }) {
  const t = a.timeline!;
  const svg = useRef<SVGSVGElement>(null);
  const [W, setW] = useState(640);
  useEffect(() => {
    const el = svg.current!;
    const ro = new ResizeObserver(() => setW(Math.max(LABEL, el.clientWidth)));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  const x = (d: number) => (d / t.days) * W;
  const y = (h: string) => BASE - Number(h) * PLOT;
  // A spike's end may lie past the right edge: the drawing box clips it.
  const shape = (s: AtlasSpike, h: string) => `${x(s.from)},${BASE} ${x(s.from)},${y(h)} ${x(s.to)},${BASE}`;
  const words = (s: AtlasSpike) =>
    `${ATLAS_ACTIONS[s.action]}, ${s.from === 0 ? 'now' : `in ${days(s.from)}`}: ${atlasEffectText(s.action, s.size)}${
      s.size === s.full ? '' : ` (${atlasEffectText(s.action, s.full)} with nothing paid)`
    }, gone in ${days(s.to)}`;
  const spots = labelSpots(t.spikes.map((s) => ({ x: x(s.from), y: y(s.full_height) })), W);
  const halfYears = Array.from({ length: Math.floor((t.days * 2) / daysPerYear) + 1 }, (_, i) => i);
  const when = (i: number) => (i === 0 ? 'now' : i === 1 ? '6 months' : i === 2 ? '1 year' : `${i / 2} years`);
  return (
    <figure class="atlas-timeline" data-testid="atlas-timeline">
      <figcaption>
        {(Object.keys(ATLAS_ACTIONS) as AtlasAction[]).map((k) => (
          <span key={k} class={`atlas-key atlas-${k}`}>
            <i /> {ATLAS_ACTIONS[k]}
          </span>
        ))}
        <span class="atlas-key atlas-unpaid">
          <i /> with nothing paid
        </span>
      </figcaption>
      <svg ref={svg} viewBox={`0 0 ${W} ${BASE + 18}`} height={BASE + 18} role="img" aria-label={capitalize(t.spikes.map(words).join('; ') || 'nothing ahead')}>
        {halfYears.map((i) => {
          const at = x((i * daysPerYear) / 2);
          return (
            <g key={i}>
              <line class="atlas-tick" x1={at} x2={at} y1={BASE} y2={BASE + 4} />
              {at < W - 30 && (
                <text class="atlas-when" x={i === 0 ? 0 : at} y={BASE + 15} text-anchor={i === 0 ? 'start' : 'middle'}>
                  {when(i)}
                </text>
              )}
            </g>
          );
        })}
        <line class="atlas-base" x1={0} x2={W} y1={BASE} y2={BASE} />
        {t.spikes.map((s) => (
          <g
            key={`${s.action}-${s.from === 0 ? 'now' : s.from}`}
            class={`atlas-spike atlas-${s.action}`}
            data-action={s.action}
            data-from={s.from}
            data-size={s.size}
            data-full={s.full}
            {...tip(words(s))}
          >
            <polygon class="atlas-full" points={shape(s, s.full_height)} />
            <polygon class="atlas-fill" points={shape(s, s.height)} />
          </g>
        ))}
        {/* The labels over every spike, so no fill covers one. */}
        {t.spikes.map((s, i) => {
          const end = spots[i].x === W - LABEL;
          return (
            <text key={i} class="atlas-size" x={end ? W : spots[i].x + 1} y={spots[i].y} text-anchor={end ? 'end' : 'start'}>
              {atlasEffectText(s.action, s.size)}
            </text>
          );
        })}
      </svg>
    </figure>
  );
}
