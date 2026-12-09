// The adversaries: the Adversaries view (one card per adversary seen in the career) and
// the left column's tracker (icon, name and count while the count is above 0 or Attention
// is building). The engine counts and draws (docs/rules/attention.md); this file only
// words and lays out what the view sends.

import type { View } from '../engine';
import { mult, num, small } from '../format';
import { Bar, PanelLine, ResChip, Section, name } from './common';
import { stems } from './assets';
import { Chip, NavIcon } from './icons';
import { Term } from './HelpCard';
import { tip } from './helpText';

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
  return `${small(Number(x) * 100)}% a day`;
}

/** The adversary's portrait (`src/assets/adversaries/<id>.webp`; speculators: Matt's pick 4,
 * huddle, adversary_art_r2; rivals: pick 2, the claim-stake drone, new_buildings_art_r1, wired by
 * experiments/results/275_wire_new_buildings_art/wire.py); until an adversary's art ships, the Adversaries nav painting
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
    if (v.buildings.some((b) => b.id === 'arbitrage_engine' && b.visible)) out.push('Each Arbitrage Engine drains speculators from every market each day.');
    if (v.commands.some((c) => c.id.startsWith('promote_') && c.unlocked)) out.push('Promoting a good damps the speculators on its market.');
  }
  return out;
}

function Card({ v, a }: { v: View; a: Adversary }) {
  const t = text(a.id);
  const list = counters(v, a.id);
  // The bar fills toward the mark the next entity needs; past it, it is full.
  const frac = Number(a.next_mark) > 0 ? Number(a.attention) / Number(a.next_mark) : 0;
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
        <div class="adv-attention" {...tip(`Attention ${num(a.attention, 0)} of the ${num(a.next_mark, 0)} the next ${t.one} needs`)}>
          <span class="muted">
            <Term id="attention" />
          </span>{' '}
          <Bar frac={frac} tone="adv" label={`${num(a.attention, 0)} / ${num(a.next_mark, 0)}`} />
        </div>
        <div class="adv-odds muted">
          A new {t.one}: {odds(a.arrival_odds)}
          {a.count > 0 && (
            <>
              {' '}
              · drifting away: {odds(a.drift_odds)}
            </>
          )}
          . Attention fades day by day.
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
          <th {...tip('Among the recent activity kept (the last lines of Recent Activity)')}>Recent dumps</th>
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
            <td>{m.speculators !== null ? `Speculators: ${small(m.speculators)}` : 'none seen'}</td>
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
      {v.swarm && <SwarmCard v={v} />}
      {seen.map((a) => (
        <Card key={a.id} v={v} a={a} />
      ))}
    </div>
  );
}

/** The swarm's card (225), from the career's first scout: its scouts here, its intel rank
 * and what that does. The swarm has no Attention: its scouts come on
 * the calendar (docs/rules/scouts.md). */
function SwarmCard({ v }: { v: View }) {
  const sw = v.swarm!;
  const here = sw.scouts.length;
  return (
    <div class="adv-card adv-tone-swarm" data-testid="adversary-swarm" data-count={here}>
      <Portrait id="swarm" />
      <div class="adv-body">
        <div class="adv-head">
          <span class="adv-name">The swarm's scouts</span>
          <span class={`adv-status adv-${here > 0 ? 'active' : 'away'}`}>{here > 0 ? 'Active' : 'Away'}</span>
          <span class="draft-tag">PLACEHOLDER</span>
          <span class="adv-count">
            {here} {here === 1 ? 'scout' : 'scouts'}
          </span>
        </div>
        <p class="adv-line">
          <PanelLine id="adversaries.swarm" />
        </p>
        <div class="adv-intel" data-testid="adversary-swarm-intel">
          <span class="muted">
            <Term id="intel" />
          </span>{' '}
          rank <b>{sw.rank}</b>: swarm ships {mult(sw.strength)} against human ships
        </div>
        <dl class="adv-facts">
          <dt>Comes</dt>
          <dd>In waves on the calendar, from the first scout until the arrival.</dd>
          <dt>What they do</dt>
          <dd>
            <div>Each scout here raises the swarm's intel every day; each intel rank makes swarm ships stronger against human ships, the arrival's included.</div>
            <div>A scout Earth's warships don't destroy within {sw.escape_years} years teleports away.</div>
            <div>A fall resets the intel.</div>
          </dd>
          <dt>Counters</dt>
          <dd>Earth's warships hunt them on their own (the Space view).</dd>
        </dl>
      </div>
    </div>
  );
}

/** The left column's Adversaries block: icon, name and count for each adversary seen
 * while its count is above 0 or Attention is building; a click opens the view. Nothing
 * when none qualifies. */
export function AdversaryTracker({ v, open }: { v: View; open: (id: string) => void }) {
  const rows = v.adversaries.filter((a) => a.seen && a.building);
  const scouts = v.swarm?.scouts.length ?? 0;
  if (rows.length === 0 && scouts === 0) return null;
  return (
    <Section title="Adversaries" testid="adversary-tracker">
      {scouts > 0 && (
        <button type="button" class="adv-row adv-tone-swarm" data-adversary="swarm" {...tip('Open Space')} onClick={() => open('space')}>
          <span class="adv-row-icon">
            <NavIcon id="space" />
          </span>
          <span class="adv-row-name">Scouts</span>
          <span class="adv-row-count num">{scouts}</span>
        </button>
      )}
      {rows.map((a) => (
        <button type="button" key={a.id} class={`adv-row adv-tone-${a.id}`}data-adversary={a.id} {...tip('Open Adversaries')} onClick={() => open('adversaries')}>
          <span class="adv-row-icon">{PORTRAITS[a.id] ? <img src={PORTRAITS[a.id]} alt="" width={18} height={18} /> : <NavIcon id="adversaries" />}</span>
          <span class="adv-row-name">{text(a.id).named ? `${text(a.id).name}:` : text(a.id).name}</span>
          <span class="adv-row-count num">{text(a.id).named ? a.count : countText(a)}</span>
        </button>
      ))}
    </Section>
  );
}
