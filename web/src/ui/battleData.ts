// The space battle's data (209): the battle config (configs/battle.json, the engine's, read
// here for names and drawing only), the unit types in the engine's order and how each is
// drawn. No rules: battles and results come from hh-core through wasm (engine.ts).
// Spec: docs/ui/battle.md.

import battleConfigText from '../../../configs/battle.json?raw';
import { panelText } from '../panelText.ts';

export const BATTLE_CONFIG: string = battleConfigText;

export type AbilityKind = 'burst' | 'beam' | 'rail' | 'missiles' | 'repair';
export type Ability = { kind: AbilityKind; strength: string; targets: number; reach: string; period: number };
type ClassRow = { size: 'light' | 'heavy'; hull: string; speed: string; cost: string; abilities: Ability[] };
type ShipRow = { id: string; name: string; class: string; color: string | null };
type ColorRow = { id: string; strong: string; weak: string };
type EnemyRow = { id: string; name: string; hull: string; speed: string; boss: boolean; scout: boolean; abilities: Ability[] };
type ConfigView = {
  ticks_per_second: number;
  field: Record<string, string>;
  colors: { list: ColorRow[] };
  classes: Record<string, ClassRow>;
  ships: ShipRow[];
  enemies: EnemyRow[];
  waves: { list: { entries: number; units: { unit: string; count: number }[] }[] };
};

const battleConfig: ConfigView = JSON.parse(battleConfigText);

/** A unit type as the view draws it, indexed as the engine's `Rules::defs` (ships, then the enemy's). */
export type Def = {
  id: string;
  name: string;
  human: boolean;
  big: boolean;
  boss: boolean;
  /** A swarm scout (225): no weapons. */
  scout: boolean;
  abilities: Ability[];
  /** A ship's color, or the color that beats a swarm type (542: an Earth Tech track's id). */
  color: string | null;
  /** What it does, in a few words (the legend and the hover line). */
  does: string;
};

const ABILITY_WORDS: Record<AbilityKind, (a: Ability) => string> = {
  burst: (a) => (a.targets > 1 ? panelText('battle.flak', { targets: a.targets }) : 'sting'),
  beam: () => 'laser',
  rail: () => 'railgun',
  missiles: (a) => panelText('battle.missiles', { targets: a.targets }),
  repair: (a) => `repairs ${a.targets}`,
};

const abilityWords = (a: Ability): string => ABILITY_WORDS[a.kind](a);
const enemyName = (id: string): string => battleConfig.enemies.find((e) => e.id === id)?.name ?? id;

export const DEFS: Def[] = [
  ...battleConfig.ships.map((s) => ({
    id: s.id,
    name: s.name,
    human: true,
    big: battleConfig.classes[s.class].size === 'heavy',
    boss: false,
    scout: false,
    abilities: battleConfig.classes[s.class].abilities,
    color: s.color,
    // Read when shown: this list is built before the engine (and so the text) loads.
    get does() {
      const c = battleConfig.colors.list.find((x) => x.id === s.color);
      return c ? panelText('fleet.beats', { strong: enemyName(c.strong), weak: enemyName(c.weak) }) : battleConfig.classes[s.class].abilities.map(abilityWords).join(' + ');
    },
  })),
  ...battleConfig.enemies.map((e) => ({
    id: e.id,
    name: e.name,
    human: false,
    big: e.boss,
    boss: e.boss,
    scout: e.scout,
    abilities: e.abilities,
    color: battleConfig.colors.list.find((c) => c.strong === e.id)?.id ?? null,
    get does() {
      return e.scout ? panelText('battle.no_weapons') : e.abilities.map(abilityWords).join(' + ');
    },
  })),
];

export const SHIP_IDS: string[] = battleConfig.ships.map((s) => s.id);
export const defIndex = (id: string): number => DEFS.findIndex((d) => d.id === id);
export const TICKS_PER_SECOND = battleConfig.ticks_per_second;
export const FIELD = Object.fromEntries(Object.entries(battleConfig.field).map(([k, v]) => [k, Number(v)])) as Record<string, number>;

/** How a battle unit is drawn: a wing or cloud or pack of small craft, or one big ship. */
export type Style = 'wing' | 'cloud' | 'pack' | 'single';

/** `px`: a craft's sprite in screen pixels in the flock picture (`flock/world.ts`, times its `sizeK`).
 * `shown`: its sprite's longest side beside an Earth of 480, as 240's picker had it (`spacePlace.ts`).
 * `style`: a swarm type's flock; one big ship without it. */
type Look = { color: string; trim: string; size: number; px: number; shown: number; style?: Style };

/** How each type is drawn, a row for every ship and enemy of configs/battle.json (web/scripts/unit/
 * battleLook.mjs checks it): its silhouette's hull and trim colors (583, Matt's pick: the six
 * ships in their track's hue, a light one a dim hull outlined in it, a heavy one solid; the enemy's
 * in reds and ambers) and its size in field units. Since 239 every ship and every
 * Drone and Lancer is three times 238's (fewer, stronger units), drawn about 1.2 times the
 * size (Picket 11 → 13.5; larger crowds the formation's slots); the Scout and Surveyor are
 * unchanged, and the mothership grew (48 → 60) to stay well above the Dreadnought. */
export const LOOK: Record<string, Look> = {
  picket: { color: '#7fe3ff', trim: '#e8fbff', size: 13.5, px: 15, shown: 72 },
  cutter: { color: '#17683a', trim: '#62d98b', size: 14.5, px: 16, shown: 72 },
  hornet: { color: '#2c4f8f', trim: '#8ab4f8', size: 14.5, px: 16, shown: 72 },
  tender: { color: '#5c3a00', trim: '#f5a524', size: 14.5, px: 16, shown: 72 },
  ranger: { color: '#8ab4f8', trim: '#c9dcfd', size: 32, px: 46, shown: 150 },
  carrier: { color: '#62d98b', trim: '#e2ffec', size: 33, px: 46, shown: 150 },
  dreadnought: { color: '#f5a524', trim: '#fff0cf', size: 38, px: 54, shown: 170 },
  aegis: { color: '#e8d27a', trim: '#ffffff', size: 76, px: 96, shown: 340 }, // 261: twice the Dreadnought (Matt)
  drone: { color: '#ff4d3d', trim: '#ff9a8a', size: 7, px: 10, shown: 36, style: 'cloud' },
  lancer: { color: '#ff8a3d', trim: '#ffd2a8', size: 13.5, px: 15, shown: 64, style: 'pack' },
  monolith: { color: '#c2361f', trim: '#ffb39a', size: 24, px: 34, shown: 100 }, // 542: a placeholder, drawn as its silhouette (no sprite yet)
  mothership: { color: '#5a0f14', trim: '#ff4d3d', size: 60, px: 110, shown: 280 },
  scout: { color: '#ffb03d', trim: '#fff0c8', size: 10, px: 26, shown: 56 },
  surveyor: { color: '#e06a3a', trim: '#ffd8b8', size: 16, px: 32, shown: 84 },
};

/** A light ship flies as a wing and a heavy one alone; a swarm type as its look says. */
export const styleOf = (d: Def): Style => (d.human ? (d.big ? 'single' : 'wing') : (LOOK[d.id].style ?? 'single'));
