// The states 596's browser check starts from: the mid-Act 2 checkpoint, moved to 2168 with the
// scouts, warships and keels asked for.
import { start, edit, days, view } from '../../../web/scripts/engine.mjs';

/** 2168, the year Matt played: day 0 of a timeline is 2100. */
export const DAY = 68 * 365;
const fx = (x) => x.toFixed(6);
const scout = (number, x, y, leave, hull = 400) => ({
  number, kind: 'scout', wave: 1, hull: fx(hull), max_hull: fx(400), arrived: DAY - 5,
  from: { x: fx(x), y: fx(y) }, at: { x: fx(x), y: fx(y) }, depart: DAY - 5, land: DAY - 5, leave: DAY + leave,
});
const ship = (kind) => ({ kind, from: { x: fx(0), y: fx(0) }, at: { x: fx(0), y: fx(0) }, depart: DAY, land: DAY, target: null, hull: fx(1), yours: false });

/** Hull left by type: a light ship's full hull; the others' only has to be some. */
const HULL = { cutter: 900, picket: 200, dreadnought: 900, carrier: 900, aegis: 900 };

/** `scouts` of the two places below, `ships` by type, `keels` as [type, points done]; `alert` the
 * concern's share of full, `production` Earth's output a year at full alert (0: the game's).
 * `hull` multiplies the scouts' hull left. The first scout darts on day 20, the second on day 33. */
export function space({ scouts = 2, ships = ['cutter', 'cutter'], keels = [], alert = 0, points = 0, production = 0, hull = 1 } = {}) {
  return edit(start('mid_act2'), (g) => {
    const t = g.saga.timeline;
    t.day = DAY;
    Object.assign(t.swarm, {
      waves: 1,
      next_wave: DAY + 8 * 365,
      arrived: scouts,
      scouts: [scout(1, 560, -240, 20, 400 * hull), scout(2, -600, 180, 33, 316 * hull)].slice(0, scouts),
      concern: fx(10000 * alert),
      concern_from: { start: fx(10000 * alert) },
      points: fx(points),
      building: keels.map(([kind, done]) => ({ kind, laid: DAY - 400, done: fx(done) })),
      ships: ships.map((k) => ({ ...ship(k), hull: fx(HULL[k]) })),
      ...(production ? { production: fx(production), production_day: DAY } : {}),
    });
  });
}

if (process.argv[1]?.endsWith('states.mjs')) {
  for (const [name, o] of Object.entries({ two: {}, short: { keels: [['cutter', 300]], alert: 0.1 }, covered: { keels: [['cutter', 300]], alert: 1, production: 12000 } })) {
    const sw = view(days(space(o), 1)).swarm;
    console.log(name, JSON.stringify({ day: sw.day, building: sw.building, ships: sw.ships, scouts: sw.scouts, s: sw.fleet_strength }));
  }
}
