// The Retirement panel (laid out in 514, Matt): the banner with the Retire button, this run's
// totals as tiles, when boredom retires it (643), the next base's three cards, then the rest as cards filling the row (535). Every
// figure sits beside its name, and what the next base starts with hovers to its own card. Shows
// what the view has.

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import type { Fx, StartRow, View } from '../engine';
import { andList, capitalize, held, num, numsApart, otherFactions, percentLess, resistanceText, runDateText, sharePercent, signed, times2, uptimeDays, uptimeText } from '../format';
import { runKey } from '../freshKeys';
import { act, nextStart, type Store } from '../store';
import { RETIRE_BANNER } from './art';
import { buildingArt, projectArt } from './cardArt';
import { LastCredits, PanelHeader, PanelLine, ResChip, Section, name, navShown } from './common';
import { trackNames } from './earthTechData';
import { Chip, NavIcon, ResearchChip } from './icons';
import { HackedMark } from './Processors';
import { inPanelOrder } from './resourceOrder';
import { loadoutHelp, thingHelp, tip } from './helpText';
import { RetireForecast } from './RetireForecast';
import { RunTiles } from './RunTiles';
import { retireHoverProps, setRetireHover, useRetireHoverCleared } from './retireHover';
import { panelText } from '../panelText';

/** A card's small faded picture, in its corner: decoration, art the game has. */
function Filler({ src }: { src: string | undefined }) {
  return src ? <img class="ret-filler" src={src} alt="" draggable={false} /> : null;
}

function NextRunRows({ v }: { v: View }) {
  const c = v.career;
  const n = v.next_run;
  const longest = (x: { best_run_days: number; boredom_resistance: Fx }) => (
    <span {...tip(`${uptimeDays(x.best_run_days)}\n${n.resistance_hint}`)}>{resistanceText(x.best_run_days, x.boredom_resistance, v.saga.days_per_year)}</span>
  );
  const stipend = (credits: string, rule: string) => (
    <span {...tip(rule)}>
      <ResChip v={v} id="credits" /> {credits} {name(v, 'credits')}
    </span>
  );
  const raises = Number(n.starting_credits) > Number(c.starting_credits);
  const [paysNow, paysNext] = raises ? numsApart(c.starting_credits, n.starting_credits) : [num(c.starting_credits), ''];
  const [earned, needed] = n.credits_to_raise === null ? ['', null] : numsApart(n.credits_toward, n.credits_to_raise);
  /** A bonus from the best run (650): as it is and, once this run is past what raises it, as it becomes; else under it
   * what this run has of what would raise it (`need`: null when nothing would). */
  const bonus = (now: ComponentChildren, next: ComponentChildren, raises: boolean, run: string, need: string | null) => (
    // Two lines: both on one ran past the panel at 1280 (445).
    <>
      {now}
      {raises ? (
        <>
          <br />→ {next}
        </>
      ) : (
        need !== null && (
          <div class="muted small" data-run-so-far>
            <PanelLine id="retirement.run_so_far" vars={{ run, need }} />
          </div>
        )
      )}
    </>
  );
  const rows: [string, ComponentChildren][] = [
    [
      panelText('retirement.stipend'),
      bonus(
        stipend(paysNow, c.starting_credits_rule),
        stipend(paysNext, n.starting_credits_rule),
        raises,
        earned,
        needed,
      ),
    ],
    // 371: boredom resistance, from the career's longest run (kept through falls).
    [
      panelText('stats.longest_run'),
      bonus(
        longest(c),
        longest(n),
        Number(n.boredom_resistance) < Number(c.boredom_resistance),
        uptimeText(v.day, v.saga.days_per_year),
        n.days_to_raise === null ? null : uptimeText(n.days_to_raise, v.saga.days_per_year),
      ),
    ],
  ];
  // 489: the timeline records at work, each with how its bonus grows or levels off on hover.
  const rec = v.saga.records;
  const hints = v.saga.record_hints;
  if (v.saga.ended > 0) {
    if (rec.credits.timeline > 0) rows.push([panelText('retirement.credits_record'), <span {...tip(hints.credits)}><PanelLine id="retirement.credit_mult" vars={{ mult: times2(rec.credit_mult) }} /></span>]);
    for (const a of rec.axes)
      if (a.rank > 0) rows.push([panelText('retirement.axis_record', { axis: capitalize(a.axis) }), <span {...tip(hints.axis)}><PanelLine id="retirement.cross_factor" vars={{ others: otherFactions(rec.axes, a.axis), cut: percentLess(a.cross_factor) }} /></span>]);
    if (rec.earth_tech.timeline > 0)
      rows.push([panelText('retirement.earth_tech_record'), <span {...tip(hints.earth_tech)}><PanelLine id="retirement.focus_starts" vars={{ share: sharePercent(rec.focus_base) }} /></span>]);
  }
  return (
    <dl class="ret-rows">
      {rows.map(([label, value], i) => (
        <div key={i} data-row={label}>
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
  const next = nextStart(v);
  const rows = next.rows.filter((x) => {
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
  const line = (key: string, icon: ComponentChildren, name: ComponentChildren, amount: string, source: string, mark: ComponentChildren = null) => (
    <div class="ret-start" key={key} data-start={key} data-amount={amount}>
      {icon}
      <div>
        <span class="ret-start-name">{name}</span> <strong>{amount}</strong>{mark}
        <div class="ret-source small">{source}</div>
      </div>
    </div>
  );
  /** A name that hovers to `help`'s card. */
  const hovers = (help: object, name: ComponentChildren) => (
    <span class="help-term" tabIndex={0} {...help}>
      {name}
    </span>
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
          <div class="ret-stock">{resources.map((x) => line(`resource:${x.id}`, <ResChip v={v} id={x.id} size={18} />, x.name, startAmount(v, x), sources(x), x.id === 'processors' && next.hacked > 0 && <> <HackedMark v={v} n={next.hacked} help={panelText('retirement.hacked', { count: next.hacked })} testid="next-hacked" /></>))}</div>
        </div>
      )}
      {buildings.length > 0 && (
        <div class="card ret-card" data-card="buildings">
          <Filler src={projectArt('foundation_grant')} />
          <h3>{panelText('retirement.buildings')}</h3>
          <div class="ret-buildings">
            {buildings.map((x) => line(`building:${x.id}`, <img class="ret-building" src={buildingArt(x.id)} alt="" draggable={false} {...thingHelp('building', x.id)} />, hovers(thingHelp('building', x.id), x.name), `×${startAmount(v, x)}`, sources(x)))}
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
              : line(`program:${x.id}`, <NavIcon id="programs" size={18} />, <PanelLine id="retirement.startup_program" vars={{ name: v.startup === null ? x.name : hovers(loadoutHelp(v.startup), x.name) }} />, '', sources(x)),
          )}
          {[...research].map(([label, items]) =>
            line(
              `research:${label}`,
              <NavIcon id="research" size={18} />,
              items.flatMap((x, i) => [
                i > 0 ? ' ' : '',
                <span class="ret-research" key={x.id}>
                  <ResearchChip id={x.id} category={x.category ?? ''} title="" size={14} /> {hovers(thingHelp('research', x.id), x.name)}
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

/** What a retirement keeps (357; cut to these by Matt, 650): `retirement.carries_over`'s items, one bullet each
 * (split at "; "); 458 (Matt): the research bought for good is one, once any is owned; 429 (Matt): Earth
 * Tech's, once its view is open; 664: Chorus Tech's likewise; 493: ATLAS's (but while he is silenced, 664) and the swarm's each once met; 666: CIPHER's from his notice until he is gone. */
function CarriesOver({ v }: { v: View }) {
  const items = panelText('retirement.carries_over', {
    research: v.kept_research.length > 0 ? panelText('retirement.carries_research') : '',
    earth_tech: navShown(v, 'earth_lab') ? panelText('retirement.carries_earth_tech') : '',
    chorus: v.chorus ? panelText('retirement.carries_chorus') : '',
    ideology: panelText(v.next_run.ideology_fades ? 'retirement.carries_ideology' : 'retirement.carries_ideology_whole', { min: num(v.next_run.ideology_min) }),
    atlas: v.atlas && !v.atlas.silenced ? panelText('retirement.carries_atlas') : '',
    cipher: v.cipher && v.cipher.noticed && !v.cipher.ended ? panelText('retirement.carries_cipher') : '',
    swarm: v.swarm ? panelText('retirement.carries_swarm') : '',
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

/** The years between the runs (650, Matt): when the next one starts, what Earth's scientists do meanwhile
 * (444, Matt: the ticked tracks with some Focus held, else an even split), and what each track gains
 * by then, with the upgrades it reaches: the engine's own retirement on a copy (`nextStart`). */
function BetweenRuns({ v }: { v: View }) {
  const away = nextStart(v).away;
  if (!away) return null;
  if (away.days === 0)
    return (
      <p data-testid="away">
        <PanelLine id="retirement.away_none" />
      </p>
    );
  const et = v.earth_tech;
  return (
    <>
      <p data-testid="away">
        <PanelLine id="retirement.away" vars={{ year: away.year, time: uptimeText(away.days, v.saga.days_per_year) }} />
      </p>
      {et?.gap && et.gap.tracks.length > 0 && (
        <p data-testid="gap-research">
          <PanelLine id={et.gap.focused ? 'retirement.gap_focused' : 'retirement.gap_even'} vars={{ tracks: andList(trackNames(et, et.gap.tracks)) }} />
        </p>
      )}
      <dl class="ret-rows" data-testid="track-gains">
        {away.tracks.map((t) => (
          <div key={t.id} data-track={t.id} data-gain={t.gain}>
            <dt class="muted">{t.name}</dt>
            <dd>
              +{num(t.gain)}
              {t.reached.length > 0 && (
                <>
                  , <PanelLine id="retirement.track_reaches" vars={{ upgrades: andList(t.reached) }} />
                </>
              )}
            </dd>
          </div>
        ))}
      </dl>
    </>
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
              <PanelLine id="splash.cancel" />
            </button>
          </div>
        )}
      </div>
      <Section title={panelText('retirement.this_run', { time: runDateText(v, v.day) })}>
        <RunTiles v={v} />
      </Section>
      <RetireForecast v={v} />
      <Section title={panelText('retirement.next_base')} testid="next-start-section">
        <NextStart v={v} />
      </Section>
      <div class="ret-cards">
        <Section title={panelText('retirement.next_bonuses')} cls="card ret-card">
          <Filler src={projectArt('starting_science')} />
          <NextRunRows v={v} />
        </Section>
        {v.saga.timeline && (
          <Section title={panelText('retirement.between_runs')} cls="card ret-card ret-between">
            <Filler src={projectArt('science_institute_grant')} />
            <BetweenRuns v={v} />
          </Section>
        )}
        <Section title={panelText('retirement.what_carries')} cls="card ret-card ret-carries">
          <Filler src={projectArt('blueprint_archive')} />
          <CarriesOver v={v} />
          {navShown(v, 'ideologies') && v.ideology.some((a) => Number(a.score) < 0) && (
            <p class="muted" data-testid="ideology-below-zero"><PanelLine id="ideologies.below_zero" /></p>
          )}
        </Section>
      </div>
    </div>
  );
}
