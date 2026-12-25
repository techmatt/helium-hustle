// The speculators' card body (483; docs/rules/speculators.md): the countdown, the next wave,
// each market's speculators, how they leave and the counters. The engine counts; the sentences
// are `speculatorText.ts`'s.

import type { View } from '../engine';
import { daysText as days, num, small } from '../format';
import { ResChip, name } from './common';
import { crowdText, leaveText, promoteText, speculatorsHere, waveText } from './speculatorText';

/** The counters the player has unlocked against the speculators: only those, never hints. */
function counters(v: View): string[] {
  const out: string[] = [];
  if (v.buildings.some((b) => b.id === 'arbitrage_engine' && b.visible)) out.push('Each working Arbitrage Engine removes speculators from every market each day.');
  // 485: a Promote answers the player's own launches; only the Rhetoric talent makes it a counter.
  if (Number(v.speculators!.promote_removed) > 0 && v.commands.some((c) => c.id.startsWith('promote_') && c.unlocked)) out.push(promoteText(v.speculators!));
  if (v.research.some((r) => r.id === 'speculator_analysis' && r.done)) out.push('Speculator Analysis makes each Arbitrage Engine remove more speculators.');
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
        <span class="adv-name">Speculators</span>
        <span class={`adv-status adv-${here ? 'active' : 'away'}`}>{here ? 'Active' : 'Away'}</span>
      </div>
      <p class="adv-line">Earth's speculators have learned that your money moves markets, and they want a piece of all of it.</p>
      <div class="adv-countdown" data-testid="speculators-countdown" data-days={s.countdown}>
        Next wave in <b>{days(s.countdown)}</b>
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
        <dt>Drawn by</dt>
        <dd>The credits you earn.{w ? ` One speculator comes for every ${num(w.per_speculator)} of them${Number(w.mult) < 1 ? ', before your talents make the wave smaller' : ''}.` : ' The more you earn, the bigger the next wave.'}</dd>
        <dt>What they do</dt>
        <dd>
          <div>A wave comes every {days(s.every)}. Some of it goes to every market, and more goes to the goods whose launches have paid you most since the last wave.</div>
          <div>The more speculators are on a market, the less its good pays.</div>
        </dd>
        {s.landed && (
          <>
            <dt>How they leave</dt>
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
