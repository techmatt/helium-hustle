// The Research panel: its cards by category, each its own Research button. Shows what the
// view has.

import type { ResearchView, View } from '../engine';
import { held, num, perDay } from '../format';
import { act, seen, store, type Store } from '../store';
import { HIDE_COMPLETED_RESEARCH_KEY } from '../storageKeys';
import { PanelHeader, PanelLine, ResChip, Section, cardButton, freshClass, needsStorage, useHideCompleted, useHint } from './common';
import { EffectGroups } from './effectLines';
import { KeptChip, ResearchChip } from './icons';
import { tip } from './helpText';
import { researchSections } from './pickerGroups';

export function Research({ s }: { s: Store }) {
  const v = s.view;
  const hide = useHideCompleted(HIDE_COMPLETED_RESEARCH_KEY, false);
  const shown = v.research.filter((r) => (r.visible || r.done) && hide.shows(r.id, r.done));
  const cats = researchSections(v);
  const sci = v.resources.find((r) => r.id === 'science');
  return (
    <div class="panel" data-panel="research">
      {/* The help line keeps "research resets each run": from the reveal a timeline's end
          takes all research but the eternal kept items (219); a kept item's ∞ chip explains
          itself on hover (Matt, 336's parked edit). 429 (Matt): once a completed project
          keeps research across runs the line names it instead (the engine's
          `research_kept_by`). The chip: Science held and its rate. */}
      <PanelHeader
        title="Research"
        help={v.research_kept_by ? 'research.intro_kept' : 'research.intro'}
        vars={v.research_kept_by ? { projects: v.research_kept_by } : undefined}
        chip={
          <span data-testid="research-science">
            <ResChip v={v} id="science" /> {held(sci?.amount ?? '0')} <span class="muted">{perDay(sci?.per_day ?? '0')}</span>
          </span>
        }
      >
        {hide.box}
      </PanelHeader>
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

/** A discounted price's full price struck through, with each project's cut on hover (386: the
 * Universal Research Archive's cut on research bought earlier this timeline). Nothing when the
 * price has no discount. */
function DiscountedFrom({ r }: { r: ResearchView }) {
  if (r.discounts.length === 0) return null;
  const cuts = r.discounts.map((d) => `${d.project}: −${Math.round((1 - Number(d.mult)) * 100)}%`);
  return (
    <>
      <s class="muted" data-testid={`full-cost-${r.id}`} {...tip(cuts.join('. '))}>
        {num(r.full_cost)}
      </s>{' '}
    </>
  );
}

/** A research card is its Research button, like a building card (`cardButton`). The view
 * shows a row only once its `requires` is bought this run (281), so a card never waits on one. */
export function ResearchCard({ v, r, fresh, readOnly = false }: { v: View; r: ResearchView; fresh: Set<string>; readOnly?: boolean }) {
  const key = `research:${r.id}`;
  const [hint, showHint] = useHint();
  // Reads the engine's view now, not this render's: a double-click researches once.
  const research = () => {
    const now = store.view.research.find((x) => x.id === r.id);
    if (!now || now.done) return;
    if (!now.affordable) {
      // How much more (the engine's `short`, 398), never "0 more" (199.96 held shows as 200
      // beside a 200 price).
      const more = Number(now.short ?? 0);
      // Rounded up, so the gap never reads smaller than it is (whole from 100 up, as num shows).
      const up = more >= 100 ? Math.ceil(more) : Math.ceil(more * 10) / 10;
      const short = more > 0 ? ` (${more < 0.1 ? 'under 0.1' : num(up)} more)` : '';
      const over = now.over_cap.length > 0 ? `${needsStorage(store.view, now.over_cap)}.` : null;
      showHint(over ? over : `Short of Science${short}.`);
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
      {...(readOnly
        ? {}
        : { ...tip(r.affordable ? 'Click to research' : undefined), onMouseEnter: () => seen(key), ...(r.done ? {} : cardButton(research)) })}
    >
      <div class="card-head">
        <ResearchChip id={r.id} category={r.category} title={r.category} />
        <h3>{r.name}</h3>
        {/* Kept research: the gold ∞ chip where ✓ Done sits, `✓ ∞ Kept` once bought (140). */}
        {r.keep ? <KeptChip done={r.done} /> : r.done && <span class="ok">✓ Done</span>}
      </div>
      {r.description && <p class="desc">{r.description}</p>}
      <EffectGroups v={v} groups={r.effects} />
      {/* 431: Cheats' "All speeds" shows the 50x and 200x buttons with this still unbought. */}
      {r.opens_fast_speeds && !r.done && store.cheatsEnabled && store.fastCheat && (
        <p class="muted" data-testid="fast-cheat-note">
          <PanelLine id="research.fast_cheat" />
        </p>
      )}
      {!r.done && (
        <div class="card-actions">
          <span>
            <ResChip v={v} id="science" /> <DiscountedFrom r={r} />
            {num(r.cost)} Science
            {r.discounts.length > 0 && (
              <span class="muted" data-testid={`discount-${r.id}`}>
                {' '}
                (−{Math.round((1 - Number(r.cost) / Number(r.full_cost)) * 100)}%)
              </span>
            )}
          </span>
          {!readOnly && (
            <span class={hint ? 'buy-hint short' : 'buy-hint muted'}>
              {hint ?? (r.over_cap.length > 0 ? needsStorage(v, r.over_cap) : '')}
            </span>
          )}
        </div>
      )}
      {/* Auto-research (282, the achievements grid's row 3): bought on its own once affordable. */}
      {v.achievements.auto_research && (r.auto || !r.done) && !readOnly && (
        <label
          class="auto-flag"
          data-testid={`auto-${r.id}`}
          {...tip('Completes on its own, every run, once science permits')}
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
