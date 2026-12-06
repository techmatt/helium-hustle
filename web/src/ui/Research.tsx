// The Research panel: its cards by category, each its own Research button. Shows what the
// view has.

import type { ResearchView, View } from '../engine';
import { held, num, perDay } from '../format';
import { act, seen, store, type Store } from '../store';
import { PanelLine, ResChip, Section, cardButton, freshClass, name, needsStorage, useHideCompleted, useHint } from './common';
import { KeptChip, ResearchChip } from './icons';

export function Research({ s }: { s: Store }) {
  const v = s.view;
  const hide = useHideCompleted('hh.hideCompleted.research', false);
  const shown = v.research.filter((r) => (r.visible || r.done) && hide.shows(r.id, r.done));
  const cats = [...new Set(v.research.map((r) => r.category))];
  const sci = v.resources.find((r) => r.id === 'science');
  return (
    <div class="panel" data-panel="research">
      <div class="panel-head">
        <h2>Research</h2>
        {hide.box}
      </div>
      <p class="muted">
        <ResChip v={v} id="science" /> {held(sci?.amount ?? '0')} Science ({perDay(sci?.per_day ?? '0')}).{' '}
        {/* From the reveal a timeline's end takes all research but the eternal kept items (219). */}
        <PanelLine id="research.intro" vars={{ kept: <KeptChip /> }} />
      </p>
      {shown.length === 0 && (
        <p class="muted">
          <PanelLine id="research.empty" />
        </p>
      )}
      {cats.map((cat) => {
        const items = shown.filter((r) => r.category === cat);
        if (items.length === 0) return null;
        return (
          <Section key={cat} title={cat} dark>
            <div class="cards">
              {items.map((r) => (
                <ResearchCard key={r.id} v={v} r={r} fresh={s.fresh} />
              ))}
            </div>
          </Section>
        );
      })}
    </div>
  );
}

/** The research `r` requires, while it is not done (else null). */
const unmetRequire = (v: View, r: ResearchView): string | null =>
  r.requires && !v.research.find((x) => x.id === r.requires)?.done ? r.requires : null;

/** A research card is its Research button, like a building card (`cardButton`). */
export function ResearchCard({ v, r, fresh }: { v: View; r: ResearchView; fresh: Set<string> }) {
  const key = `research:${r.id}`;
  const [hint, showHint] = useHint();
  const needs = unmetRequire(v, r);
  // Reads the engine's view now, not this render's: a double-click researches once.
  const research = () => {
    const now = store.view.research.find((x) => x.id === r.id);
    if (!now || now.done) return;
    if (!now.affordable) {
      const req = unmetRequire(store.view, now);
      // How much more, never "0 more" (199.96 held shows as 200 beside a 200 price).
      const sci = Number(store.view.resources.find((x) => x.id === 'science')?.amount ?? 0);
      const more = Number(now.cost) - sci;
      // Rounded up, so the gap never reads smaller than it is (whole from 100 up, as num shows).
      const up = more >= 100 ? Math.ceil(more) : Math.ceil(more * 10) / 10;
      const short = more > 0 ? ` (${more < 0.1 ? 'under 0.1' : num(up)} more)` : '';
      // Science covered: the short one is among its other costs (246).
      const amount = (id: string) => Number(store.view.resources.find((x) => x.id === id)?.amount ?? 0);
      const other = more > 0 ? undefined : Object.entries(now.also ?? {}).find(([id, c]) => amount(id) < Number(c));
      const otherName = other && (store.view.resources.find((x) => x.id === other[0])?.name ?? other[0]);
      const over = now.over_cap.length > 0 ? `${needsStorage(store.view, now.over_cap)}.` : null;
      showHint(req ? `Needs ${name(store.view, req)} first.` : over ? over : other ? `Short of ${otherName}.` : `Short of Science${short}.`);
      return;
    }
    act({ type: 'research', research: r.id });
  };
  return (
    <div
      class={`card research${r.keep ? ' kept' : ''} ${r.done ? 'done' : r.affordable ? 'can-buy' : 'cannot-buy'}${freshClass(fresh, key)}`}
      data-id={r.id}
      data-testid={`research-${r.id}`}
      aria-disabled={!r.affordable}
      title={r.affordable ? 'Click to research' : undefined}
      onMouseEnter={() => seen(key)}
      {...(r.done ? {} : cardButton(research))}
    >
      <div class="card-head">
        <ResearchChip id={r.id} category={r.category} title={r.category} />
        <h3>{r.name}</h3>
        {/* Kept research: the gold ∞ chip where ✓ Done sits, `✓ ∞ Kept` once bought (140). */}
        {r.keep ? <KeptChip done={r.done} /> : r.done && <span class="ok">✓ Done</span>}
      </div>
      <p class="desc">{r.description}</p>
      {needs && !r.done && <p class="muted small">Needs {name(v, needs)} first.</p>}
      {!r.done && (
        <div class="card-actions">
          <span>
            <ResChip v={v} id="science" /> {num(r.cost)} Science
            {Object.entries(r.also ?? {}).map(([id, c]) => (
              <span key={id}>
                {' + '}
                <ResChip v={v} id={id} /> {num(c)} {v.resources.find((x) => x.id === id)?.name ?? id}
              </span>
            ))}
          </span>
          <span class={hint ? 'buy-hint short' : 'buy-hint muted'}>
            {hint ?? (r.over_cap.length > 0 ? needsStorage(v, r.over_cap) : '')}
          </span>
        </div>
      )}
    </div>
  );
}
