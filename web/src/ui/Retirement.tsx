// The Retirement panel (laid out in 514, Matt): the banner with the Retire button, this run's
// totals as tiles, the next base's three cards, then the rest as cards in two columns. Every
// figure sits beside its name. Shows what the view has.

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import type { Fx, StartRow, View } from '../engine';
import { andList, capitalize, held, num, otherFactions, perDay, percentLess, resistanceText, runDateText, sharePercent, signed, uptimeDays, uptimeText } from '../format';
import { runKey } from '../freshKeys';
import { act, nextStart, type Store } from '../store';
import { RETIRE_BANNER } from './art';
import { buildingArt, projectArt } from './cardArt';
import { LastCredits, PanelHeader, PanelLine, ResChip, Section, modText, navShown } from './common';
import { trackNames } from './earthTechData';
import { Chip, NavIcon, ResearchChip } from './icons';
import { inPanelOrder } from './resourceOrder';
import { tip } from './helpText';
import { retireHoverProps, setRetireHover, useRetireHoverCleared } from './retireHover';
import { panelText } from '../panelText';

/** A card's small faded picture, in its corner: decoration, art the game has. */
function Filler({ src }: { src: string | undefined }) {
  return src ? <img class="ret-filler" src={src} alt="" draggable={false} /> : null;
}

/** One of This run's tiles: an icon and a big number, its label under them. */
function Tile({ icon, value, label }: { icon: ComponentChildren; value: ComponentChildren; label: string }) {
  return (
    <div class="card ret-tile">
      <div class="ret-tile-top">
        {icon}
        <strong>{value}</strong>
      </div>
      <span class="muted small">{label}</span>
    </div>
  );
}

function ThisRun({ v }: { v: View }) {
  const x = v.run_stats;
  return (
    <div class="ret-tiles">
      <Tile icon={<ResChip v={v} id="credits" size={22} />} value={num(x.credits_earned)} label={panelText('stats.credits_earned')} />
      <Tile icon={<NavIcon id="launch_pads" />} value={x.shipments} label={panelText('stats.shipments_completed')} />
      <Tile icon={<NavIcon id="buildings" />} value={x.buildings_built} label={panelText('stats.buildings_built')} />
      <Tile icon={<ResChip v={v} id="energy" size={22} />} value={perDay(x.peak_energy)} label={panelText('retirement.peak_energy')} />
      <Tile icon={<NavIcon id="research" />} value={x.research_completed} label={panelText('stats.research_completed')} />
      {/* 445: the bottom bar's number, a program's `run day` (the days finished: the day being
          run is not in it). */}
      <Tile icon={<NavIcon id="timeline" />} value={<span {...tip(uptimeDays(v.day))}>{uptimeText(v.day, v.days_per_year)}</span>} label="Uptime" />
    </div>
  );
}

function NextRunRows({ v }: { v: View }) {
  const c = v.career;
  const n = v.next_run;
  const longest = (x: { best_run_days: number; boredom_resistance: Fx }) => (
    <span {...tip(`${uptimeDays(x.best_run_days)}\n${n.resistance_hint}`)}>{resistanceText(x.best_run_days, x.boredom_resistance, v.saga.days_per_year)}</span>
  );
  const rows: [ComponentChildren, ComponentChildren][] = [
    // 371: boredom resistance, from the career's longest run (kept through falls).
    [
      panelText('stats.longest_run'),
      c.best_run_days === n.best_run_days ? (
        longest(n)
      ) : (
        // Two lines: both on one ran past the panel at 1280 (445).
        <>
          {longest(c)}
          <br />→ {longest(n)}
        </>
      ),
    ],
  ];
  // 489: the timeline records at work, each with how its bonus levels off on hover.
  const rec = v.saga.records;
  const hints = v.saga.record_hints;
  if (v.saga.ended > 0) {
    if (rec.credits.timeline > 0) rows.push([panelText('retirement.credits_record'), <span {...tip(hints.credits)}><PanelLine id="retirement.credit_mult" vars={{ mult: modText(rec.credit_mult) }} /></span>]);
    for (const a of rec.axes)
      if (a.rank > 0) rows.push([panelText('retirement.axis_record', { axis: capitalize(a.axis) }), <span {...tip(hints.axis)}><PanelLine id="retirement.cross_factor" vars={{ others: otherFactions(rec.axes, a.axis), cut: percentLess(a.cross_factor) }} /></span>]);
    if (rec.earth_tech.timeline > 0)
      rows.push([panelText('retirement.earth_tech_record'), <span {...tip(hints.earth_tech)}><PanelLine id="retirement.focus_starts" vars={{ share: sharePercent(rec.focus_base) }} /></span>]);
  }
  return (
    <dl class="ret-rows">
      {rows.map(([label, value], i) => (
        <div key={i}>
          <dt class="muted">{label}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}

/** A start row's amount: a resource's (493: floored, as Resources shows a stock), a building's copies, a score with its rank. */
function startAmount(v: View, x: StartRow): string {
  if (x.kind === 'ideology') {
    const rank = v.next_run.ideology.find((a) => a.axis === x.id)?.rank;
    return `score ${signed(x.amount)}${rank === undefined ? '' : ` (rank ${signed(rank)})`}`;
  }
  if (x.kind === 'resource') return held(x.amount);
  return x.kind === 'research' || x.kind === 'program' ? '' : num(x.amount);
}

/** "Your next base will start with…" (489, Matt; three cards since 514): everything the next run
 * starts with if this one retired now, each part by where it comes from (the engine's
 * `next_start`, which plays the retirement on a copy: asked only while this section is open).
 * Research from one source is one row. A card with nothing to list isn't drawn. */
function NextStart({ v }: { v: View }) {
  const rows = nextStart(v).filter((x) => {
    // A carried score either way once Ideologies is open: a negative one costs (134).
    if (x.kind === 'ideology') return navShown(v, 'ideologies') && signed(x.amount) !== '0';
    return x.kind === 'research' || x.kind === 'program' || startAmount(v, x) !== '0';
  });
  const of = (kind: StartRow['kind']) => rows.filter((x) => x.kind === kind);
  const from = (x: StartRow) => x.parts.map((p) => p.label).join('; ');
  const research = new Map<string, StartRow[]>();
  for (const x of of('research')) research.set(from(x), [...(research.get(from(x)) ?? []), x]);
  // Several sources share a line, each with its amount.
  const sources = (x: StartRow) =>
    x.parts
      .map((p) => (x.parts.length > 1 ? `${x.kind === 'ideology' ? signed(p.amount) : x.kind === 'resource' ? held(p.amount) : num(p.amount)}: ${p.label}` : p.label))
      .join(' · ');
  const line = (key: string, icon: ComponentChildren, name: ComponentChildren, amount: string, source: string) => (
    <div class="ret-start" key={key} data-start={key} data-amount={amount}>
      {icon}
      <div>
        <span class="ret-start-name">{name}</span> <strong>{amount}</strong>
        <div class="ret-source small">{source}</div>
      </div>
    </div>
  );
  const resources = inPanelOrder(v.resources, of('resource'), (x) => x.id);
  const buildings = of('building');
  const mind = [...of('ideology'), ...of('program')];
  return (
    <div class="ret-cards" data-testid="next-start">
      {resources.length > 0 && (
        <div class="card ret-card" data-card="stockpile">
          <Filler src={buildingArt('storage_depot')} />
          <h3>{panelText('retirement.stockpile')}</h3>
          <div class="ret-stock">{resources.map((x) => line(`resource:${x.id}`, <ResChip v={v} id={x.id} size={18} />, x.name, startAmount(v, x), sources(x)))}</div>
        </div>
      )}
      {buildings.length > 0 && (
        <div class="card ret-card" data-card="buildings">
          <Filler src={projectArt('foundation_grant')} />
          <h3>{panelText('retirement.buildings')}</h3>
          <div class="ret-buildings">
            {buildings.map((x) => line(`building:${x.id}`, <img class="ret-building" src={buildingArt(x.id)} alt="" draggable={false} />, x.name, `×${startAmount(v, x)}`, sources(x)))}
          </div>
        </div>
      )}
      {mind.length + research.size > 0 && (
        <div class="card ret-card" data-card="mind">
          <Filler src={buildingArt('data_center')} />
          <h3>{panelText('retirement.mind')}</h3>
          {mind.map((x) =>
            x.kind === 'ideology'
              ? line(`ideology:${x.id}`, <Chip id={x.id} title={x.name} size={18} />, x.name, startAmount(v, x), sources(x))
              : line(`program:${x.id}`, <NavIcon id="programs" size={18} />, panelText('retirement.startup_program', { name: x.name }), '', sources(x)),
          )}
          {[...research].map(([label, items]) =>
            line(
              `research:${label}`,
              <NavIcon id="research" size={18} />,
              items.flatMap((x, i) => [
                i > 0 ? ' ' : '',
                <span class="ret-research" key={x.id}>
                  <ResearchChip id={x.id} category={x.category ?? ''} title={x.name} size={14} /> {x.name}
                  {i < items.length - 1 ? ',' : ''}
                </span>,
              ]),
              'researched',
              label,
            ),
          )}
        </div>
      )}
    </div>
  );
}

/** What a retirement keeps (357, Matt): `retirement.carries_over`'s items, one bullet each
 * (split at "; "); 458 (Matt): the research bought for good is one, once any is owned; 429 (Matt): the Cortex's and Earth
 * Tech's bullets, each once its view is open; 493: ATLAS's and the swarm's each once met;
 * 527: the variables that outlast a run, once variables are open. */
function CarriesOver({ v }: { v: View }) {
  const items = panelText('retirement.carries_over', {
    research: v.kept_research ? panelText('retirement.carries_research') : '',
    cortex: navShown(v, 'cortex') ? panelText('retirement.carries_cortex') : '',
    earth_tech: navShown(v, 'earth_lab') ? panelText('retirement.carries_earth_tech') : '',
    ideology: panelText(v.next_run.ideology_fades ? 'retirement.carries_ideology' : 'retirement.carries_ideology_whole'),
    atlas: v.atlas ? panelText('retirement.carries_atlas') : '',
    swarm: v.swarm ? panelText('retirement.carries_swarm') : '',
    variables: v.meta_open ? panelText('retirement.carries_variables') : '',
  })
    .split('; ')
    .map((x) => x.trim())
    .filter((x) => x.length > 0);
  return (
    <ul class="carries-over" data-testid="carries-over">
      {items.map((x) => (
        <li key={x}>{x}</li>
      ))}
    </ul>
  );
}

/** What Earth's scientists do through the gap (444, Matt): the ticked tracks with some Focus
 * held, else an even split; the engine says which. No card when a retirement costs no days. */
function GapResearch({ v }: { v: View }) {
  const et = v.earth_tech;
  if (!et?.gap || et.gap.tracks.length === 0) return null;
  const tracks = andList(trackNames(et, et.gap.tracks));
  return (
    <Section title={panelText('retirement.between_runs')} cls="card ret-card">
      <Filler src={projectArt('science_institute_grant')} />
      <p data-testid="gap-research">
        <PanelLine id={et.gap.focused ? 'retirement.gap_focused' : 'retirement.gap_even'} vars={{ tracks }} />
      </p>
    </Section>
  );
}

export function Retirement({ s }: { s: Store }) {
  const v = s.view;
  // The run the confirm was opened in: a run that ended meanwhile (boredom) drops it, so
  // a stale "Yes, retire" can't end the next run on its first day.
  const [confirmRun, setConfirmRun] = useState<string | null>(null);
  const confirming = confirmRun === runKey(v);
  useRetireHoverCleared();
  // The button under the pointer is replaced, and no mouseleave fires: clear the preview.
  const setConfirming = (on: boolean) => {
    setConfirmRun(on ? runKey(v) : null);
    setRetireHover(false);
  };
  return (
    <div class="panel" data-panel="retirement">
      <div class="ret-banner" style={{ '--ret-picture': `url(${RETIRE_BANNER})` }}>
        <PanelHeader title="Retirement" help="retirement.intro" />
        {!v.can_retire && v.swarm?.battle.begun && <div class="muted" data-testid="no-retirement"><PanelLine id="retirement.no_retirement" /></div>}
        <LastCredits sent={v.next_run.sent} testid="last-credits" />
        {!confirming ? (
          <button type="button" class="big" data-testid="retire" disabled={!v.can_retire} onClick={() => setConfirming(true)} {...retireHoverProps}><PanelLine id="retirement.retire_now" /></button>
        ) : (
          <div class="confirm">
            <span><PanelLine id="retirement.confirm" vars={{ run: v.run + 1 }} /></span>
            <button
              type="button"
              class="big danger"
              data-testid="retire-confirm"
              disabled={!v.can_retire}
              {...retireHoverProps}
              onClick={() => {
                setConfirming(false);
                act({ type: 'retire' });
              }}
            ><PanelLine id="retirement.yes" /></button>
            <button type="button" onClick={() => setConfirming(false)}>
              Cancel
            </button>
          </div>
        )}
      </div>
      <Section title={panelText('retirement.this_run', { time: runDateText(v, v.day) })}>
        <ThisRun v={v} />
      </Section>
      <Section title={panelText('retirement.next_base')} testid="next-start-section">
        <NextStart v={v} />
      </Section>
      <div class="ret-cards">
        <div class="ret-column">
          <Section title={panelText('retirement.next_bonuses')} cls="card ret-card">
            <Filler src={projectArt('starting_science')} />
            <NextRunRows v={v} />
          </Section>
          <GapResearch v={v} />
        </div>
        <Section title={panelText('retirement.what_carries')} cls="card ret-card">
          <Filler src={projectArt('blueprint_archive')} />
          <CarriesOver v={v} />
          {navShown(v, 'ideologies') && v.ideology.some((a) => Number(a.score) < 0) && (
            <p class="muted" data-testid="ideology-below-zero"><PanelLine id="ideologies.below_zero" /></p>
          )}
        </Section>
      </div>
      {s.cheatsEnabled && <TestModes v={v} />}
    </div>
  );
}

/** Cheats only (256): Sandbox, the base's economy on its own, off the clock. */
function TestModes({ v }: { v: View }) {
  return (
    <div class="test-modes" data-testid="test-modes">
      <h3><PanelLine id="retirement.test_modes" /></h3>
      <label>
        <input
          type="checkbox"
          id="sandbox-toggle"
          checked={v.sandbox}
          onChange={(e) => act({ type: 'cheat', cheat: { kind: 'sandbox', on: (e.target as HTMLInputElement).checked } })}
        />{' '}
        <PanelLine id="retirement.sandbox_run" />
      </label>
      <p class="muted">
        <PanelLine id="retirement.sandbox" />
      </p>
    </div>
  );
}
