// The speculators' card body (483; docs/rules/speculators.md): the countdown, the next wave,
// each market's speculators, how they leave and the counters. The engine counts; the sentences
// are `speculatorText.ts`'s.

import type { View } from '../engine';
import { daysText as days, num, small } from '../format';
import { adversaryName } from './adversaryLook';
import { AdvStatus, ResChip, name, PanelLine } from './common';
import { crowdText, leaveText, promoteText, speculatorsHere, waveText } from './speculatorText';
import { panelText } from '../panelText';

/** The counters the player has unlocked against the speculators: only those, never hints. */
function counters(v: View): string[] {
  const out: string[] = [];
  if (v.buildings.some((b) => b.id === 'arbitrage_engine' && b.visible)) out.push(panelText('speculators.engines'));
  // 485: a Promote answers the player's own launches; only the Rhetoric talent makes it a counter.
  if (Number(v.speculators!.promote_removed) > 0 && v.commands.some((c) => c.id.startsWith('promote_') && c.unlocked)) out.push(promoteText(v.speculators!));
  if (v.research.some((r) => r.id === 'speculator_analysis' && r.done)) out.push(panelText('speculators.analysis'));
  return out;
}

/** The speculators' card body, under their portrait and beside it (`adversaries.tsx` lays out
 * the card), once a wave has landed in the career: the countdown, with Threat Forecasting the
 * next wave as it stands today, and once a wave has landed this run each market's speculators
 * and how they leave. */
export function SpeculatorsBody({ v }: { v: View }) {
  const s = v.speculators!;
  const here = speculatorsHere(s);
  const list = counters(v);
  const w = s.forecast;
  return (
    <div class="adv-body">
      <div class="adv-head">
        <span class="adv-name">{adversaryName('speculators')}</span>
        <AdvStatus active={here} />
      </div>
      <p class="adv-line"><PanelLine id="speculators.who" /></p>
      <div class="adv-countdown" data-testid="speculators-countdown" data-days={s.countdown}><PanelLine id="speculators.next_wave" vars={{ time: <b>{days(s.countdown)}</b> }} />
      </div>
      {w && (
        <div class="adv-forecast" data-testid="speculators-forecast" data-lands={w.lands}>
          {waveText(w, v.saga.days_per_year, v.day)}
          {w.lands && (
            <div class="adv-split" data-testid="speculators-split">
              {w.split.map((x) => (
                <span key={x.good}>
                  {small(x.speculators)} to <ResChip v={v} id={x.good} /> {name(v, x.good)}
                </span>
              ))}
            </div>
          )}
        </div>
      )}
      {s.landed && (
        <div class="adv-markets" data-testid="speculators-markets">
          {s.markets.map((m) => (
            <div key={m.good} data-good={m.good} data-speculators={small(m.speculators)}>
              <ResChip v={v} id={m.good} /> {crowdText(name(v, m.good), m)}
            </div>
          ))}
        </div>
      )}
      <dl class="adv-facts">
        <dt><PanelLine id="speculators.drawn_by" /></dt>
        <dd><PanelLine id="speculators.from_credits" />{w ? ` ${panelText('speculators.per_credits', { credits: num(w.per_speculator), talents: Number(w.mult) < 1 ? panelText('speculators.before_talents') : '' })}` : ` ${panelText('speculators.more_you_earn')}`}</dd>
        <dt><PanelLine id="speculators.what_they_do" /></dt>
        <dd>
          <div><PanelLine id="speculators.wave_every" vars={{ time: days(s.every) }} /></div>
          <div><PanelLine id="speculators.crowd_effect" /></div>
        </dd>
        {s.landed && (
          <>
            <dt><PanelLine id="speculators.how_they_leave" /></dt>
            <dd data-testid="speculators-leave">{leaveText(s)}</dd>
          </>
        )}
        {list.length > 0 && (
          <>
            <dt>Counters</dt>
            <dd data-testid="speculators-counters">
              {list.map((d) => (
                <div key={d}>{d}</div>
              ))}
            </dd>
          </>
        )}
      </dl>
    </div>
  );
}
