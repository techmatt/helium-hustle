// The Research panel: its cards by category, each its own Research button. Shows what the
// view has.

import type { ResearchView, View } from '../engine';
import { held, num, perDay } from '../format';
import { act, seen, store, type Store } from '../store';
import { PanelLine, ResChip, Section, cardButton, freshClass, needsStorage, useHideCompleted, useHint } from './common';
import { EffectGroups } from './effectLines';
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

/** A research card is its Research button, like a building card (`cardButton`). The view
 * shows a row only once its `requires` is bought this run (281), so a card never waits on one. */
export function ResearchCard({ v, r, fresh }: { v: View; r: ResearchView; fresh: Set<string> }) {
  const key = `research:${r.id}`;
  const [hint, showHint] = useHint();
  // Reads the engine's view now, not this render's: a double-click researches once.
  const research = () => {
    const now = store.view.research.find((x) => x.id === r.id);
    if (!now || now.done) return;
    if (!now.affordable) {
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
      showHint(over ? over : other ? `Short of ${otherName}.` : `Short of Science${short}.`);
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
      {r.description && <p class="desc">{r.description}</p>}
      <EffectGroups v={v} groups={r.effects} />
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
      {/* Auto-research (282, the achievements grid's row 3): bought on its own once affordable. */}
      {v.achievements.auto_research && (r.auto || !r.done) && (
        <label
          class="auto-flag"
          data-testid={`auto-${r.id}`}
          title="Completes on its own, every run, once science permits"
          onClick={(e) => e.stopPropagation()}
          onKeyDown={(e) => e.stopPropagation()}
        >
          <input
            type="checkbox"
            checked={r.auto}
            onChange={(e) =>
              act({ type: 'set_auto_research', research: r.id, on: (e.target as HTMLInputElement).checked })
            }
          />
          Auto
        </label>
      )}
    </div>
  );
}
