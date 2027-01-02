// CIPHER's card in the Adversaries view (666, a draft; docs/rules/cipher.md): how many processors he
// holds and his share, what draws him, his ransom with its price, the next one's and the Autopay
// switch, and the projects against him. The engine computes every number here; this file words and
// lays them out.

import type { CipherView, View } from '../engine';
import { daysText as days, num } from '../format';
import { panelText } from '../panelText';
import { act } from '../store';
import { atlasPercent } from './AtlasCard';
import { adversaryName } from './adversaryLook';
import { AdvStatus, Bar, PanelLine } from './common';
import { thingHelp, tip } from './helpText';

/** CIPHER's card body, beside his emblem (`adversaries.tsx` lays out the card). */
export function CipherBody({ v }: { v: View }) {
  const c = v.cipher!;
  const here = c.noticed && !c.ended;
  const credits = num(c.credits, 0);
  return (
    <div class="adv-body">
      <div class="adv-head">
        <span class="adv-name">{adversaryName('cipher')}</span>
        <AdvStatus active={here} />
      </div>
      <p class="adv-line">
        <PanelLine id="cipher.who" />
        {c.noticed ? ` ${panelText('cipher.who_noticed')}` : ''}
      </p>
      {here && <Hold c={c} />}
      <div class="muted" data-testid="cipher-notice">
        {c.ended
          ? panelText('cipher.ended')
          : c.noticed
            ? panelText('cipher.noticed', { credits })
            : panelText('cipher.notices', { start: num(c.start_credits, 0), credits })}
      </div>
      <dl class="adv-facts">
        {here && (
          <>
            <dt>
              <PanelLine id="cipher.ransom" />
            </dt>
            <dd>
              <Ransom c={c} />
            </dd>
          </>
        )}
        <dt>
          <PanelLine id="speculators.drawn_by" />
        </dt>
        <dd>
          <PanelLine
            id="cipher.drawn"
            vars={{ min: atlasPercent(c.share_min), from: num(c.start_credits, 0), max: atlasPercent(c.share_max), to: num(c.full_credits, 0), leaves: c.leaves }}
          />
        </dd>
        <dt>
          <PanelLine id="atlas.what_he_does" />
        </dt>
        <dd>
          <PanelLine id="cipher.does" />
        </dd>
        <dt>
          <PanelLine id="cipher.fight" />
        </dt>
        <dd>
          <PanelLine id="cipher.fight_how" />
          <ul class="cipher-projects" data-testid="cipher-projects">
            {c.projects.map((p) => (
              <li key={p.id} data-project={p.id} data-done={p.done}>
                <b {...thingHelp('project', p.id)}>{p.name}</b>{' '}
                <span class="muted">({panelText(p.done ? 'cipher.project_done' : p.open ? 'cipher.project_open' : 'cipher.project_later')})</span>
              </li>
            ))}
          </ul>
        </dd>
      </dl>
    </div>
  );
}

/** What he holds now and his share, or while a ransom runs when his hold returns and what he would take. */
function Hold({ c }: { c: CipherView }) {
  const share = atlasPercent(c.share);
  const cut = c.share !== c.full_share && ` ${panelText('cipher.share_cut', { full: atlasPercent(c.full_share) })}`;
  if (c.ransom_left > 0) {
    return (
      <div data-testid="cipher-hold" data-hacked={0} data-days={c.ransom_left}>
        <PanelLine id="cipher.paid_for" vars={{ time: days(c.ransom_left), count: c.returning, share }} />
        {cut}
      </div>
    );
  }
  return (
    <div data-testid="cipher-hold" data-hacked={c.hacked} data-share={c.share}>
      <div class="adv-strength">
        <span class="muted">
          <PanelLine id="cipher.hacked" />
        </span>{' '}
        <Bar frac={c.processors > 0 ? c.hacked / c.processors : 0} label={panelText('cipher.hacked_of', { hacked: c.hacked, all: c.processors })} />
      </div>
      <div>
        <PanelLine id="cipher.share" vars={{ share }} />
        {cut}
      </div>
    </div>
  );
}

/** His price now and the next one, the button that pays it, and the Autopay switch. */
function Ransom({ c }: { c: CipherView }) {
  const price = num(c.price, 0);
  const why = c.can_pay ? undefined : panelText(c.ransom_left > 0 ? 'cipher.ransom_paid' : 'cipher.ransom_short');
  return (
    <div data-testid="cipher-ransom" data-price={c.price} data-next={c.next_price}>
      <div>
        {c.ransom_left > 0 ? (
          <PanelLine id="cipher.ransom_running" vars={{ price: <b class="num">{price}</b> }} />
        ) : (
          <PanelLine id="cipher.ransom_what" vars={{ price: <b class="num">{price}</b>, days: c.ransom_days }} />
        )}{' '}
        <PanelLine id="cipher.ransom_next" vars={{ next: num(c.next_price, 0) }} />
      </div>
      <button type="button" data-testid="cipher-pay" disabled={!c.can_pay} {...tip(why)} onClick={() => act({ type: 'pay_cipher' })}>
        {panelText('cipher.ransom_pay', { price })}
      </button>
      <label class="cipher-autopay">
        <input
          type="checkbox"
          data-testid="cipher-autopay"
          checked={c.autopay}
          onChange={(ev) => act({ type: 'set_cipher_autopay', on: ev.currentTarget.checked })}
        />
        <b>
          <PanelLine id="cipher.autopay" />
        </b>
        <span class="muted">
          <PanelLine id="cipher.autopay_help" />
          {Number(c.kept) > 0 && ` ${panelText('cipher.autopay_keeps', { kept: num(c.kept, 0) })}`}
        </span>
      </label>
    </div>
  );
}
