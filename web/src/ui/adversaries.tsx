// The adversaries: the Adversaries view (one card per adversary seen in the career) and
// the left column's tracker (icon, name and count while the count is above 0 or pressure
// is building). The engine counts and draws (docs/rules/attention.md); this file only
// words and lays out what the view sends.

import type { View } from '../engine';
import { num } from '../format';
import { Bar, ResChip, Section, name } from './common';
import { stems } from './assets';
import { Chip, NavIcon } from './icons';

type Adversary = View['adversaries'][number];

/** Each adversary's words: its name, its entity (one, many), a line in the story voice,
 * what draws it and what it does. `named`: its count reads "Name: N" (the speculators,
 * Matt 162), not "N crews". */
const ADVERSARY_TEXT: Record<string, { name: string; one: string; many: string; named?: boolean; line: string; draws: string; does: string[] }> = {
  speculators: {
    name: 'Speculators',
    one: 'speculator',
    many: 'speculators',
    named: true,
    line: "Earth's speculators have learned that your money moves markets, and they want a piece of all of it.",
    draws: 'Every credit you earn.',
    does: [
      'Each speculator joins the surges that pile onto a good you sell, pushing its demand down; more speculators, bigger surges.',
      'A surge spills onto your other markets too, by a different amount on each; the more speculators, the bigger the spill.',
      'With no speculator here, no surge lands.',
    ],
  },
  rivals: {
    name: 'Rival AIs',
    one: 'crew',
    many: 'crews',
    line: 'Other minds are mining the Moon, and every claim you stake is one they wanted.',
    draws: 'Every unit of land you claim.',
    does: ['While any crew is here, each rival dumps cargo on its market from time to time.', 'Land costs more while they contest it.'],
  },
};

const PORTRAITS = stems(import.meta.glob<string>('../assets/adversaries/*.webp', { eager: true, query: '?url', import: 'default' }));

function text(id: string) {
  return ADVERSARY_TEXT[id] ?? { name: id, one: 'agent', many: 'agents', line: '', draws: '', does: [] };
}

/** "Speculators: 2", "1 crew", "0 crews". */
export function countText(a: Adversary): string {
  const t = text(a.id);
  if (t.named) return `${t.name}: ${a.count}`;
  return `${a.count} ${a.count === 1 ? t.one : t.many}`;
}

/** A percentage a day, to a tenth below 10%. */
function odds(x: string): string {
  const p = Number(x) * 100;
  return `${num(p, p > 0 && p < 10 ? 1 : 0)}% a day`;
}

/** The adversary's portrait (`src/assets/adversaries/<id>.webp`; speculators: Matt's pick 4,
 * huddle, adversary_art_r2); until an adversary's art ships, the Adversaries nav painting
 * stands in (a placeholder). */
function Portrait({ id }: { id: string }) {
  const src = PORTRAITS[id];
  return (
    <div class="adv-art" data-testid={`adv-art-${id}`} data-placeholder={src ? undefined : ''}>
      {src ? <img src={src} alt="" draggable={false} /> : <NavIcon id="adversaries" />}
    </div>
  );
}

/** The counters the player has unlocked against this adversary: only those, never hints. */
function counters(v: View, id: string): string[] {
  const cmd = (c: string) => v.commands.find((x) => x.id === c && x.unlocked);
  const out: string[] = [];
  if (id === 'speculators') {
    if (cmd('disrupt_speculators')) out.push('Disrupt Speculators drives out one speculator each time it runs.');
    if (v.buildings.some((b) => b.id === 'arbitrage_engine' && b.visible)) out.push('Each Arbitrage Engine clears speculators from every market each day.');
    if (v.commands.some((c) => c.id.startsWith('promote_') && c.unlocked)) out.push('Promoting a good damps the speculators on its market.');
  } else if (id === 'rivals') {
    if (cmd('contest_claims')) out.push('Contest Claims drives every crew out and clears their pressure.');
  }
  return out;
}

function Card({ v, a }: { v: View; a: Adversary }) {
  const t = text(a.id);
  const list = counters(v, a.id);
  // The bar fills toward the mark the next entity needs; past it, it is full.
  const frac = Number(a.next_mark) > 0 ? Number(a.pressure) / Number(a.next_mark) : 0;
  const status = a.count > 0 ? 'Active' : a.building ? 'Gathering' : 'Away';
  return (
    <div class={`adv-card adv-tone-${a.id}`} data-testid={`adversary-${a.id}`} data-count={a.count}>
      <Portrait id={a.id} />
      <div class="adv-body">
        <div class="adv-head">
          {t.named ? (
            <span class="adv-name" data-testid={`adversary-count-${a.id}`}>
              {countText(a)}
            </span>
          ) : (
            <span class="adv-name">{t.name}</span>
          )}
          <span class={`adv-status adv-${status.toLowerCase()}`}>{status}</span>
          {!t.named && (
            <span class="adv-count" data-testid={`adversary-count-${a.id}`}>
              {countText(a)}
            </span>
          )}
        </div>
        <p class="adv-line">{t.line}</p>
        <div class="adv-pressure" title={`Pressure ${num(a.pressure, 0)} of the ${num(a.next_mark, 0)} the next ${t.one} needs`}>
          <span class="muted">Pressure</span> <Bar frac={frac} tone="adv" label={`${num(a.pressure, 0)} / ${num(a.next_mark, 0)}`} />
        </div>
        <div class="adv-odds muted">
          A new {t.one}: {odds(a.arrival_odds)}
          {a.count > 0 && (
            <>
              {' '}
              · drifting away: {odds(a.drift_odds)}
            </>
          )}
          . Pressure fades day by day.
        </div>
        <dl class="adv-facts">
          <dt>Drawn by</dt>
          <dd>{t.draws}</dd>
          <dt>What they do</dt>
          <dd>
            {t.does.map((d) => (
              <div key={d}>{d}</div>
            ))}
          </dd>
          {list.length > 0 && (
            <>
              <dt>Counters</dt>
              <dd data-testid={`adversary-counters-${a.id}`}>
                {list.map((d) => (
                  <div key={d}>{d}</div>
                ))}
              </dd>
            </>
          )}
        </dl>
        {a.id === 'rivals' && <RivalRows v={v} />}
        {a.id === 'speculators' && <SpeculatorPools v={v} />}
      </div>
    </div>
  );
}

function RivalRows({ v }: { v: View }) {
  return (
    <table class="grid-table">
      <thead>
        <tr>
          <th>Rival</th>
          <th>Market</th>
          <th title="Among the recent activity kept (the last lines of Recent Activity)">Recent dumps</th>
        </tr>
      </thead>
      <tbody>
        {v.rivals.map((r) => (
          <tr key={r.id}>
            <td>
              <Chip id={r.id} title={r.name} /> {r.name}
            </td>
            <td>
              <ResChip v={v} id={r.good} /> {name(v, r.good)}
            </td>
            <td>{r.dumps_seen}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** Each market's speculators, once some market has had them this run (the view sends
 * `null` until then): nothing upcoming is telegraphed. */
function SpeculatorPools({ v }: { v: View }) {
  if (!v.markets.some((m) => m.speculators !== null)) return null;
  return (
    <table class="grid-table" data-testid="speculator-pools">
      <tbody>
        {v.markets.map((m) => (
          <tr key={m.good}>
            <td>
              <ResChip v={v} id={m.good} /> {m.name}
            </td>
            <td>{m.speculators !== null ? `Speculators: ${num(m.speculators, Number(m.speculators) < 10 ? 1 : 0)}` : 'none seen'}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** The Adversaries view: a card for each adversary seen in the career, kept (at 0) once
 * seen; nothing unseen is telegraphed (ui.md). */
export function Adversaries({ v }: { v: View }) {
  const seen = v.adversaries.filter((a) => a.seen);
  return (
    <div class="panel" data-panel="adversaries">
      <h2>Adversaries</h2>
      {seen.map((a) => (
        <Card key={a.id} v={v} a={a} />
      ))}
    </div>
  );
}

/** The left column's Adversaries block: icon, name and count for each adversary seen
 * while its count is above 0 or pressure is building; a click opens the view. Nothing
 * when none qualifies. */
export function AdversaryTracker({ v, open }: { v: View; open: (id: string) => void }) {
  const rows = v.adversaries.filter((a) => a.seen && a.building);
  if (rows.length === 0) return null;
  return (
    <Section title="Adversaries" testid="adversary-tracker">
      {rows.map((a) => (
        <button type="button" key={a.id} class={`adv-row adv-tone-${a.id}`}data-adversary={a.id} title="Open Adversaries" onClick={() => open('adversaries')}>
          <span class="adv-row-icon">{PORTRAITS[a.id] ? <img src={PORTRAITS[a.id]} alt="" width={18} height={18} /> : <NavIcon id="adversaries" />}</span>
          <span class="adv-row-name">{text(a.id).named ? `${text(a.id).name}:` : text(a.id).name}</span>
          <span class="adv-row-count num">{text(a.id).named ? a.count : countText(a)}</span>
        </button>
      ))}
    </Section>
  );
}
