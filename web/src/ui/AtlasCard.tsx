// ATLAS's card in the Adversaries view (477, docs/rules/atlas.md): his countdown, what his
// actions are doing now, his price and the share of new Insight the player gives him, and with
// Threat Forecasting his next action and his timeline. The engine computes every number and
// spike here; this file words and draws them.

import { useEffect, useRef, useState } from 'preact/hooks';
import type { AtlasAction, AtlasSpike, AtlasView, View } from '../engine';
import { capitalize, daysText as days, num, numDown } from '../format';
import { act } from '../store';
import { adversaryName } from './adversaryLook';
import { AdvStatus, Bar, PanelLine, name } from './common';
import { Term } from './HelpCard';
import { tip } from './helpText';
import { panelText } from '../panelText';

/** ATLAS's actions in words (306): his card here, and the `atlas_next` reading's label
 * (programWords.ts). */
export const ATLAS_ACTIONS: Record<AtlasAction, string> = {
  get land_tax() {
    return panelText('atlas.land_tax');
  },
  get grid_disruption() {
    return panelText('atlas.grid_disruption');
  },
  get lunar_fracking() {
    return panelText('atlas.lunar_fracking');
  },
};

/** What each does, for *What he does*. */
const DOES: Record<AtlasAction, string> = {
  get land_tax() {
    return panelText('atlas.does_land_tax');
  },
  get grid_disruption() {
    return panelText('atlas.does_grid');
  },
  get lunar_fracking() {
    return panelText('atlas.does_fracking');
  },
};

/** What each cuts, for *Happening now*: in words, and the resource its amount counts. */
const CUTS: Record<AtlasAction, { of: string; resource: string }> = {
  land_tax: { of: 'atlas.now_land_tax', resource: 'credits' },
  grid_disruption: { of: 'atlas.now_grid', resource: 'energy' },
  lunar_fracking: { of: 'atlas.now_fracking', resource: 'regolith' },
};

/** A share as a whole percent; one under 1% to a tenth, never less than 0.1%. */
export function atlasPercent(x: string): string {
  const p = Number(x) * 100;
  return p > 0 && p < 1 ? `${num(Math.max(p, 0.1), 1)}%` : `${num(p, 0)}%`;
}

/** An effect's size as the player meets it: "credits −60%", "energy −34%", "regolith −50%". */
function atlasEffectText(action: AtlasAction, size: string): string {
  return `${CUTS[action].resource} ${signed(size)}`;
}

/** What an effect takes, as a share off. */
function signed(size: string): string {
  return `−${atlasPercent(size)}`;
}

/** ATLAS's card body, under his portrait and beside it (`adversaries.tsx` lays out the card). */
export function AtlasBody({ v }: { v: View }) {
  const a = v.atlas!;
  return (
    <div class="adv-body">
      <div class="adv-head">
        <span class="adv-name">{adversaryName('atlas')}</span>
        <AdvStatus active={a.noticed} />
      </div>
      <p class="adv-line"><PanelLine id="atlas.who" />{a.noticed ? ` ${panelText('atlas.who_noticed')}` : ''}
      </p>
      <div class="adv-strength">
        <span class="muted">
          <Term id="strength_atlas" />
        </span>{' '}
        <Bar frac={Number(a.strength) / 100} label={`${num(a.strength, 0)}%`} />
      </div>
      <div class="muted" data-testid="atlas-notice">
        {a.silenced
          ? panelText('atlas.silenced', { name: a.silenced })
          : a.noticed
          ? panelText('atlas.noticed', { land: num(a.land_owned, 0) })
          : panelText('atlas.notices', { notice: num(a.notice_land, 0), land: num(a.land_owned, 0) })}
      </div>
      <AtlasNow v={v} />
      {/* Always shown while he is counting down (306, 377). */}
      {a.countdown !== null && (
        <div class="adv-countdown" data-testid="atlas-countdown" data-days={a.countdown}><PanelLine id="atlas.next_action" vars={{ time: days(a.countdown) }} />
        </div>
      )}
      {a.next_action && (
        <div class="adv-forecast" data-testid="atlas-forecast">
          Next: {ATLAS_ACTIONS[a.next_action]}
        </div>
      )}
      {a.timeline && a.noticed && <AtlasTimeline a={a} daysPerYear={v.saga.days_per_year} />}
      <dl class="adv-facts">
        <dt><PanelLine id="speculators.drawn_by" /></dt>
        <dd><PanelLine id={a.noticed ? 'atlas.strength' : 'atlas.strength_unnoticed'} vars={{ from: num(a.stir_land, 0), to: num(a.full_land, 0) }} /></dd>
        <dt><PanelLine id="atlas.what_he_does" /></dt>
        <dd data-testid="atlas-effects">
          {a.effects.map((e) => (
            <div key={e.action} data-action={e.action}>
              {ATLAS_ACTIONS[e.action]}: {DOES[e.action]}.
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

/** *Happening now* (609, Matt): each effect under way, with or without Threat Forecasting: its size
 * today, what it took over the last full day (none played yet this run: left out) and when it ends. */
function AtlasNow({ v }: { v: View }) {
  const on = v.atlas!.effects.filter((e) => e.days > 0);
  return (
    <div class="adv-now" data-testid="atlas-now">
      <div class="muted"><PanelLine id="atlas.now_title" /></div>
      {on.length === 0 && <div><PanelLine id="atlas.now_none" /></div>}
      {on.map((e) => {
        const { of, resource } = CUTS[e.action];
        const amount = e.taken === null ? '' : ` ${panelText('atlas.now_amount', { amount: num(e.taken), resource: name(v, resource) })}`;
        return (
          <div key={e.action} data-action={e.action} data-size={e.size} data-taken={e.taken}>
            {panelText('atlas.now', { action: ATLAS_ACTIONS[e.action], size: signed(e.size), of: panelText(of), amount, time: days(e.days) })}
          </div>
        );
      })}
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
        <div data-testid="atlas-price"><PanelLine id={a.countdown === null ? 'atlas.asks_nothing' : 'atlas.asks_nothing_land'} /></div>
      ) : paidOff ? (
        <div data-testid="atlas-price"><PanelLine id="atlas.paid_off" vars={{ price: <b class="num">{price}</b>, cut: cut(a.full_cut) }} /></div>
      ) : (
        <>
          <div data-testid="atlas-price"><PanelLine id="atlas.wants" vars={{ price: <b class="num">{price}</b>, cut: cut(a.full_cut) }} /></div>
          {!a.share_blocked && (
            <div data-testid="atlas-paid"><PanelLine id="atlas.paid_so_far" vars={{ paid: <span class="num">{num(Math.floor(Number(a.paid)), 0)}</span>, price: <span class="num">{price}</span>, cut: cut(a.cut), pace: a.a_day === null ? panelText('atlas.pace_none') : panelText('atlas.pace', { per_day: Number(a.a_day) < 1 ? num(Math.ceil(Number(a.a_day) * 10 - 1e-6) / 10) : num(Math.ceil(Number(a.a_day)), 0) }) }} />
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
          <span><PanelLine id="atlas.share" vars={{ share: <b class="num">{share}%</b> }} />
          </span>
          <input
            type="range"
            aria-label={panelText('atlas.share_label')}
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
function labelSpots(tips: { x: number; y: number }[], width: number): { x: number; y: number }[] {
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
  const words = (s: AtlasSpike) => {
    const vars = { action: ATLAS_ACTIONS[s.action], size: atlasEffectText(s.action, s.size), full: s.size === s.full ? '' : ` ${panelText('atlas.nothing_paid', { full: atlasEffectText(s.action, s.full) })}`, time: days(s.to) };
    // Day 0 is an effect under way, which may have begun months ago (626).
    return s.from === 0 ? panelText('atlas.spike_now', vars) : panelText('atlas.spike', { ...vars, when: `in ${days(s.from)}` });
  };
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
          <PanelLine id="atlas.unpaid" vars={{ icon: <i /> }} /></span>
      </figcaption>
      <svg ref={svg} viewBox={`0 0 ${W} ${BASE + 18}`} height={BASE + 18} role="img" aria-label={capitalize(t.spikes.map(words).join('; ') || panelText('atlas.nothing_ahead'))}>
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
