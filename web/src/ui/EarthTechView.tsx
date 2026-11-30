// The Earth Tech view (179; spec: docs/ui/earth-tech.md): Earth's research points by
// category, each category's unlocks as nodes on its points bar. UI only, on placeholder
// data behind cheats: it reads an `EarthTechSource` (earthTechData.ts), so wiring in the
// real system swaps the source.

import { useEffect, useState } from 'preact/hooks';
import { num } from '../format';
import {
  activeShare,
  categoryRate,
  etaDays,
  etaText,
  nextNode,
  nodeLabel,
  nodeToFire,
  totals,
  type EarthTechData,
  type EarthTechSource,
  type TechCategory,
  type TechNode,
} from './earthTechData';
import { KIND_NAMES, KindIcon } from './kindIcons';
import { MockBar, useMock } from './MockBar';
import { Hidden } from './TimelineView';
import { mockChanged, viewsMock } from './viewsMock';

/** A day rate, one decimal. */
const rate = (r: number) => `${r.toFixed(1)}/day`;

type Popup = { key: number; kind: string; name: string; unlocks: string; category: string };

/** How long an unlock's popup stays, in ms. */
const POPUP_MS = 6000;

export function EarthTechView({ source, daysPerYear, openPanel }: { source: EarthTechSource; daysPerYear: number; openPanel: (id: string) => void }) {
  useMock();
  const d = source.read();
  const [popup, setPopup] = useState<Popup | null>(null);
  useEffect(() => {
    if (!popup) return;
    const id = window.setTimeout(() => setPopup(null), POPUP_MS);
    return () => window.clearTimeout(id);
  }, [popup]);
  if (!d) return <Hidden view="Earth Tech" />;
  const t = totals(d);
  const none = d.categories.every((c) => !c.checked);
  const fire = () => {
    const f = nodeToFire(d);
    if (!f) return;
    viewsMock.fired.add(f.n.id);
    mockChanged();
    // A blueprint or project pops up; every unlock gets a feed line.
    if (f.n.kind === 'blueprint' || f.n.kind === 'project')
      setPopup({ key: Date.now(), kind: KIND_NAMES[f.n.kind], name: f.n.name, unlocks: f.n.unlocks, category: f.c.name });
  };
  return (
    <div class="xv et-view" data-view="earth-tech">
      <MockBar>
        <button type="button" class="tiny" data-testid="mock-fire" disabled={!nodeToFire(d)} onClick={fire}>
          Fire an unlock
        </button>
      </MockBar>
      <div class="card xv-head et-head" data-testid="et-head">
        <div class="et-stat et-total">
          <span class="xv-kicker">Earth Tech · timeline {d.timeline}</span>
          <span class="et-big">{num(t.points)}</span>
          <span class="muted small">points</span>
        </div>
        <div class="et-stat">
          <span class="xv-kicker">Passive</span>
          <span class="et-mid">{rate(t.passive)}</span>
          <span class="muted small">to every category, always</span>
        </div>
        <div class="et-stat">
          <span class="xv-kicker">Active</span>
          <span class="et-mid" data-testid="et-active">
            {rate(d.active)}{' '}
            {d.rationalist !== 1 && (
              <span class="et-mult" title={`Rationalist multiplier: ${rate(d.active * d.rationalist)} in all`}>
                ×{d.rationalist.toFixed(1)} Rationalist
              </span>
            )}
          </span>
          <span class="muted small">{none ? 'spread across all categories' : 'split evenly over the checked categories'}</span>
        </div>
      </div>
      {none && (
        <p class="et-hint" data-testid="et-hint">
          Nothing checked: active output spreads evenly across all {d.categories.length} categories ({rate(activeShare(d, d.categories[0]))} each). Check
          a category to focus it.
        </p>
      )}
      <div class="et-rows">
        {d.categories.map((c) => (
          <CategoryRow key={c.id} d={d} c={c} daysPerYear={daysPerYear} openPanel={openPanel} />
        ))}
      </div>
      <div class="card et-feed" data-testid="et-feed">
        <h3>Unlocks</h3>
        {d.feed.length === 0 ? (
          <p class="muted small">Nothing unlocked yet in this timeline.</p>
        ) : (
          <ul>
            {d.feed.map((f) => (
              <li key={f.id}>
                <span class="et-feed-year">{f.year}</span> {f.text}
              </li>
            ))}
          </ul>
        )}
      </div>
      {popup && (
        <div class="et-popup card" role="status" data-testid="et-popup" key={popup.key}>
          <div class="et-popup-head">
            <span class="xv-kicker">
              {popup.kind} unlocked · {popup.category}
            </span>
            <button type="button" class="tiny" onClick={() => setPopup(null)} aria-label="Close">
              ×
            </button>
          </div>
          <h3>{popup.name}</h3>
          <p class="muted small">{popup.unlocks}</p>
        </div>
      )}
    </div>
  );
}

function CategoryRow({ d, c, daysPerYear, openPanel }: { d: EarthTechData; c: TechCategory; daysPerYear: number; openPanel: (id: string) => void }) {
  const r = categoryRate(d, c);
  const max = c.nodes[c.nodes.length - 1].threshold * 1.06;
  const pct = (v: number) => `${Math.min(100, (v / max) * 100)}%`;
  const next = nextNode(c);
  const none = d.categories.every((x) => !x.checked);
  return (
    <div class={`card et-row${c.checked ? ' checked' : ''}`} data-category={c.id} style={{ '--cat': `var(--et-${c.id})` }}>
      <div class="et-label">
        <label class="et-name">
          <input
            type="checkbox"
            checked={c.checked}
            onChange={(e) => {
              if ((e.target as HTMLInputElement).checked) viewsMock.checked.add(c.id);
              else viewsMock.checked.delete(c.id);
              mockChanged();
            }}
          />
          <span class="xv-swatch" />
          {c.name}
        </label>
        <span class="et-rate" title={`${rate(c.passive)} passive + ${rate(activeShare(d, c))} active`}>
          {rate(r)}
          {(c.checked || none) && <span class="et-active-dot" title="Gets active output" />}
        </span>
        <span class="muted small">{num(c.points)} pts</span>
      </div>
      <div class="et-track-wrap">
        <div class="et-track">
          <div class="et-fill" style={{ width: pct(c.points) }} />
        </div>
        {c.nodes.map((n, i) => (
          <Node key={n.id} c={c} n={n} i={i} isNext={n === next} left={pct(n.threshold)} far={n.threshold / max > 0.7} near={n.threshold / max < 0.18} r={r} daysPerYear={daysPerYear} openPanel={openPanel} />
        ))}
      </div>
    </div>
  );
}

function Node({
  c,
  n,
  i,
  isNext,
  left,
  far,
  near,
  r,
  daysPerYear,
  openPanel,
}: {
  c: TechCategory;
  n: TechNode;
  i: number;
  isNext: boolean;
  left: string;
  far: boolean;
  near: boolean;
  r: number;
  daysPerYear: number;
  openPanel: (id: string) => void;
}) {
  const lab = nodeLabel(n);
  const eta = etaText(etaDays(c, n, r), daysPerYear);
  const toGo = Math.max(0, n.threshold - c.points);
  const state = n.reached ? 'reached' : isNext ? 'next' : lab.unknown ? 'unknown' : lab.seen ? 'seen' : 'ahead';
  const tip = (
    <span class={`et-tip${far ? ' far' : ''}${near ? ' near' : ''}`} role="tooltip">
      <span class="xv-kicker">
        {KIND_NAMES[n.kind]} · {num(n.threshold)} pts
      </span>
      <strong>{lab.unknown ? `?? (a ${KIND_NAMES[n.kind].toLowerCase()})` : n.name}</strong>
      {!lab.unknown && <span>{n.unlocks}</span>}
      <span class="muted">{n.reached ? (n.link ? `Reached: opens ${n.link.label}` : 'Reached: always on') : `${num(toGo)} to go · ${eta}`}</span>
      {lab.seen && <span class="muted">Seen in timeline {n.seenIn}</span>}
    </span>
  );
  const inner = (
    <>
      <span class="et-dot">
        <KindIcon kind={n.kind} size={isNext ? 16 : 13} />
      </span>
      {isNext ? (
        <span class={`et-next${far ? ' far' : ''}${near ? ' near' : ''}`} data-testid="et-next">
          <span class="et-next-kicker">Next · {KIND_NAMES[n.kind]}</span>
          <span class="et-next-name">{lab.text}</span>
          <span class="et-next-line">
            {num(n.threshold)} · {num(toGo)} to go · {eta}
          </span>
        </span>
      ) : (
        <span class={`et-nlabel${i % 2 ? ' low' : ''}`}>
          {lab.text}
          {lab.seen && <span class="et-seen">seen in timeline {n.seenIn}</span>}
          {lab.unknown && <span class="et-seen">{num(n.threshold)}</span>}
        </span>
      )}
      {tip}
    </>
  );
  const cls = `et-node ${state} kind-${n.kind}`;
  if (n.reached && n.link) {
    const link = n.link;
    return (
      <button type="button" class={cls} style={{ left }} data-node={n.id} onClick={() => openPanel(link.panel)} aria-label={`${n.name}: open ${link.label}`}>
        {inner}
      </button>
    );
  }
  return (
    <span class={cls} style={{ left }} data-node={n.id} tabIndex={0}>
      {inner}
    </span>
  );
}
