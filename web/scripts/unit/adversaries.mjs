// The Adversaries panel: its cards' places and the speculators' sentences. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { tally } from './setup.mjs';

// 429: the Adversaries cards keep their places while the pointer is over the panel.
{
  const { heldOrder } = await import('../../src/ui/heldOrder.ts');
  const sorted = ['atlas', 'swarm', 'speculators'];
  assert.deepEqual(heldOrder(sorted, null), sorted, 'nothing held: the list is in its own order');
  assert.deepEqual(heldOrder(sorted, ['swarm', 'atlas', 'speculators']), ['swarm', 'atlas', 'speculators'], 'held: a card turning Active moves none');
  assert.deepEqual(heldOrder(['new', ...sorted], ['swarm', 'atlas']), ['swarm', 'atlas', 'new', 'speculators'], 'a new card joins after the held ones');
  assert.deepEqual(heldOrder(['swarm'], ['atlas', 'swarm']), ['swarm'], 'a card gone from the list is dropped');
  tally.n += 4;
}

// 483: the speculators' sentences, a market's demand hover and a wave's Recent Activity line.
{
  const { bonusTip, crowdText, demandCell, demandPercent, demandTip, keptTip, leaveText, promoteText, speculatorsHere, waveLine, waveText } = await import('../../src/ui/speculatorText.ts');
  const { times2 } = await import('../../src/format.ts');
  const wave = { size: '215.000000', lands: true, min: 5, credits: '4300.000000', credit_days: 730, per_speculator: '20.000000', mult: '1.000000', split: [] };
  assert.equal(waveText(wave, 365, 730), 'Today it would bring 215 speculators, from the 4,300 credits you earned in the past 2 years.');
  assert.equal(waveText({ ...wave, size: '151.000000', mult: '0.700000' }, 365, 900), 'Today it would bring 151 speculators, from the 4,300 credits you earned in the past 2 years. Your talents make it 30% smaller.');
  assert.equal(waveText({ ...wave, size: '1.000000', lands: false, credits: '20.000000' }, 365, 730), 'Today it would be too small to land: 1 speculator, from the 20 credits you earned in the past 2 years. A wave needs at least 5.');
  assert.equal(waveText({ ...wave, credit_days: 365 }, 365, 365), 'Today it would bring 215 speculators, from the 4,300 credits you earned in the past year.');
  assert.equal(waveText(wave, 365, 729), 'Today it would bring 215 speculators, from the 4,300 credits you earned so far this run.', 'only the run counts');
  const crowd = (speculators, taken) => ({ good: 'titanium', speculators, taken });
  assert.equal(crowdText('Titanium', crowd('47.000000', '0.319728')), '47 speculators cut the price of Titanium by 32%.');
  assert.equal(crowdText('Titanium', crowd('1.000000', '0.009901')), '1 speculator cuts the price of Titanium by 1%.');
  assert.equal(crowdText('Titanium', crowd('0.040000', '0.000400')), '<0.1 speculators cut the price of Titanium by <0.1%.');
  assert.equal(crowdText('Titanium', crowd('0.000000', '0.000000')), 'No speculators are on Titanium.');
  assert.equal(crowdText('Titanium', crowd('15.000000', '0.000000')), '15 speculators are on Titanium, without lowering its price today.');
  const all = { landed: true, countdown: 41, every: 45, markets: [crowd('0.000000', '0.000000')], leave: '0.010000', removed: '0.000000', crowd_min: '1.000000', promote_removed: '0.000000', forecast: null };
  assert.equal(speculatorsHere(all), false);
  assert.equal(speculatorsHere({ ...all, markets: [crowd('0.5', '0.005')] }), true);
  assert.equal(leaveText(all), '1% of the speculators on each market leave every day. Once less than 1 speculator is left on a market, the rest leaves too.');
  assert.equal(leaveText({ ...all, removed: '8.000000' }), '1% of the speculators on each market leave every day. Your working Arbitrage Engines remove 8 more from each market a day. Once less than 1 speculator is left on a market, the rest leaves too.');
  assert.match(leaveText({ ...all, removed: '0.150000' }), / remove 0\.15 more from each market a day\. Once /);
  assert.match(leaveText({ ...all, removed: '0.187500' }), / remove 0\.1875 more from each market a day\. Once /, 'one engine with Speculator Analysis');
  assert.match(leaveText({ ...all, removed: '10.500000' }), / remove 10\.5 more from each market a day\. Once /, '21 engines');
  assert.equal(promoteText({ ...all, promote_removed: '0.200000' }), 'Each time you promote a good, your Rhetoric talent drives 0.2 speculators out of its market.');
  // The demand hover: the formula's parts in order, the bound only where it binds.
  const market = { good: 'he3', name: 'Helium-3', demand: '0.318621', tier: 'LOW', speculators: '45.000000', parts: { level: '0.420000', swing: '1.100000', kept: '0.689655', min: '0.050000', max: '1.500000' }, pay: { base: '35.000000', demand: '0.462000', tier: 'MEDIUM', kept: '0.689655', bonus: '1.670000', bonuses: [], unit: '18.623397' } };
  const lines = (m, promotes = true, reads = true) => demandTip(m, promotes, reads).split('\n');
  assert.deepEqual(lines(market), [
    'Demand level 42%',
    "× 1.10 (the market's own rise and fall)",
    '= 46.2%',
    'With the 45 speculators on it, programs read a demand of 31.8%.',
    'Each launch lowers the level, and each Promote raises it.',
    'Every day the level drifts back toward its usual value.',
  ]);
  assert.equal(lines(market, false)[4], 'Each launch lowers the level.', 'Promote not unlocked: not named');
  assert.equal(lines(market, true, false)[3], 'With the 45 speculators on it, demand is 31.8%.', '493: before programs can read it');
  assert.ok(!demandTip({ ...market, speculators: null }, true, true).includes('speculators'), 'before the first wave: no speculators line');
  assert.equal(lines({ ...market, demand: '0.050000' })[3], 'With the 45 speculators on it, programs read a demand of 5% (demand never falls lower).');
  assert.equal(lines({ ...market, pay: { ...market.pay, demand: '1.500000' } })[2], '= 150% (demand never rises higher)');
  assert.equal(keptTip(market), '45 speculators cut the price of Helium-3 by 31%.');
  assert.equal(bonusTip({ ...market, pay: { ...market.pay, bonuses: [{ label: 'Credits record', value: '1.670000', add: false }] } }), '× 1.67 (Credits record)\n= ×1.67');
  assert.equal(demandTip({ ...market, demand: null, parts: null }, true, true), undefined, 'before Market Awareness: no hover');
  assert.equal(demandPercent('0.599600'), '59.9%', 'floored');
  assert.deepEqual([demandCell('0.474900'), times2('0.784314'), times2('1.400000')], ['×47.4%', '×0.78', '×1.40'], '495, floored (516): the table is shorter than its hovers');
  assert.equal(waveLine('215.000000', '96.750000'), 'A wave of 215 speculators arrived, 97 of them on');
  tally.n += 20;
}
