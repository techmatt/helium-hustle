// The Cortex's Talents library (360, Matt, Dec 14: talent setups apart from programs; was a
// loadout picker in the Cortex bar): the Programs view's Library pattern, in the Cortex's
// left column above the Grand Theorems. Its title's line ends with Open folder (621). A "Save talents as [name] Save" box on top, then
// every saved setup as a row with its talent count (624: the number alone, "12 talents" its hover, for
// the name's room), Rename (624), Load, Overwrite (395: beside Load) and a "…" menu: Delete. Loading is a free respec into the setup (its talents taken in order as points
// come, a swap waiting for the next retirement); loading a program never touches talents.
// No cap: the list scrolls. Every change is an engine action; the engine checks names.
// In planner mode (432) Save sends the plan with `save_talents`, and Load is no action: it
// hands the saved setup to the plan (`cortexPlanner.ts`).
// Saving under a name the list holds replaces that setup in place (389). A save shows no
// notice: the row it wrote flashes (392, `savedFlash.ts`); a refused one says why. The rows'
// menu and rename: ListRow.tsx, shared with the Programs Library and the Menu's saves.

import { useRef, useState } from 'preact/hooks';
import type { CortexSetup, CortexView } from '../engine';
import { act, store } from '../store';
import { tip } from './helpText';
import { ListRow, useRowMenus } from './ListRow';
import { OpenFolder } from './OpenFolder';
import { nextNumbered, savedIndex, useSavedFlash } from './savedFlash';
import { renameSaved } from './textDraft';
import { panelText } from '../panelText';
import { PanelLine } from './common';

/** (432) Planner mode: Save writes the plan (`setup`, of any size) instead of the build,
 * and Load hands the saved setup to `load` (into the plan) instead of the engine. */
type Plan = { setup: CortexSetup; load: (name: string, setup: unknown, size: number) => void };

export function TalentsLibrary({ cx, nameMax, say, plan }: { cx: CortexView; nameMax: number; say: (text: string) => void; plan?: Plan | null }) {
  const lib = cx.talents;
  const [name, setName] = useState(() => nextNumbered(lib, 'Talents'));
  const rows = useRowMenus<number>('data-setup');
  const list = useRef<HTMLUListElement>(null);
  const [flashClass, flash] = useSavedFlash(list, 'data-setup');
  const okName = name.trim().length > 0;
  const save = (slot: number | null) => {
    const as = slot === null ? name.trim() : (lib[slot]?.name ?? name);
    // 432: in planner mode the plan is what is saved; the real talents are not read.
    if (act(plan ? { type: 'save_talents', slot, name: as, plan: plan.setup } : { type: 'save_talents', slot, name: as })) {
      // 392: no notice; the row it wrote flashes. 389: a new save under a name already
      // held replaced that setup (the engine's call; the list not growing shows it).
      const after = store.view.cortex?.talents ?? [];
      const grew = after.length > lib.length;
      flash(savedIndex(after, grew, slot, as));
      if (grew) setName(nextNumbered(after, 'Talents'));
    }
  };
  const load = (i: number) => {
    const t = lib[i];
    if (!t) return;
    // 432: Load in planner mode pulls the setup into the plan to edit; no engine action.
    if (plan) return plan.load(t.name, store.view.talents[i]?.setup ?? {}, t.points);
    if (t.blocked) return say(panelText('talents.cannot_load', { why: t.blocked }));
    // 381: while paused a load is a draft edit (376), so nothing is taken until play resumes.
    if (act(t.load))
      say(
        store.view.cortex?.draft
          ? panelText('talents.drafted', { name: t.name })
          : panelText('talents.loaded', { name: t.name }),
      );
  };
  return (
    <section class="cx-talents" data-testid="cortex-talents">
      <div class="cx-talents-head">
        <h3 class="cx-talents-title">Talents</h3>
        <OpenFolder kind="talents" btn="cx-btn" />
      </div>
      <div class="library-save">
        <label for="talents-name">{plan ? panelText('talents.save_plan_as') : panelText('talents.save_as')}</label>
        <input
          id="talents-name"
          type="text"
          data-testid="talents-name"
          value={name}
          maxLength={nameMax}
          onInput={(e) => setName((e.target as HTMLInputElement).value)}
          onKeyDown={(e) => {
            // Typing here never reaches the view's own keys (Esc closes the view).
            e.stopPropagation();
            if (e.key === 'Enter' && okName) save(null);
          }}
        />
        <button type="button" class="cx-btn" data-testid="talents-save-new" disabled={!okName} {...tip(
            plan
              ? panelText('talents.save_plan')
              : panelText('talents.save'),
          )} onClick={() => save(null)}>
          Save
        </button>
      </div>
      {lib.length === 0 ? (
        <p class="cx-dim cx-talents-empty"><PanelLine id="talents.empty" /></p>
      ) : (
        <ul class="library-list cx-talents-list" ref={list}>
          {lib.map((t, i) => (
            <ListRow
              key={i}
              id={i}
              rows={rows}
              class={flashClass(i)}
              btn="cx-btn"
              name={t.name}
              nameMax={nameMax}
              onRename={(name) => renameSaved({ type: 'rename_talents', setup: i, name })}
              renameTestid={`talents-rename-${i}`}
              label={
                // 624: a long name is cut to its row; the tip carries it whole.
                <span class="loadout-name" data-testid={`talents-name-${i}`} {...tip(t.name)}>
                  {t.name}
                </span>
              }
              menuTestid={`talents-menu-${i}`}
              items={
                <button type="button" role="menuitem" class="cx-btn" data-testid={`talents-delete-${i}`} onClick={() => act({ type: 'delete_talents', setup: i }) && say(panelText('talents.deleted', { name: t.name }))}>
                  Delete
                </button>
              }
              info={
                <span class="loadout-lines cx-dim" {...tip(`${t.points} talent${t.points === 1 ? '' : 's'}`)}>
                  {t.points}
                </span>
              }
            >
              <button
                type="button"
                class="cx-btn"
                data-testid={`talents-load-${i}`}
                aria-disabled={!plan && !!t.blocked}
                {...tip(
                  plan
                    ? panelText('talents.load_plan')
                    : (t.blocked ??
                        panelText('talents.load')),
                )}
                onClick={() => load(i)}
              >
                Load
              </button>
              <button type="button" class="cx-btn" data-testid={`talents-overwrite-${i}`} {...tip(plan ? panelText('talents.save_plan_over') : panelText('talents.save_over'))} onClick={() => save(i)}>
                Overwrite
              </button>
            </ListRow>
          ))}
        </ul>
      )}
    </section>
  );
}
