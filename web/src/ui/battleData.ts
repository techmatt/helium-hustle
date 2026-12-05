// The space battle mock's data (209): the battle config (configs/battle.json, the engine's,
// read here for names and drawing only), the unit types in the engine's order, how each is
// drawn, and the build-up's placeholders. No rules: fleets, battles and results come from
// hh-core through wasm (engine.ts). Spec: docs/ui/battle.md.

import battleConfigText from '../../../configs/battle.json?raw';

export const BATTLE_CONFIG: string = battleConfigText;

export type AbilityKind = 'burst' | 'beam' | 'rail' | 'missiles' | 'repair';
export type Ability = { kind: AbilityKind; strength: string; targets: number; reach: string; period: number };
type ShipRow = { id: string; name: string; size: 'small' | 'big'; hull: string; speed: string; cost: string; abilities: Ability[] };
type EnemyRow = { id: string; name: string; hull: string; speed: string; boss: boolean; scout: boolean; abilities: Ability[] };
type ConfigView = {
  ticks_per_second: number;
  field: Record<string, string>;
  ships: ShipRow[];
  enemies: EnemyRow[];
  waves: { list: { entries: number; units: { unit: string; count: number }[] }[] };
  warships: { start: string[]; build_days: Record<string, number> };
};

export const battleConfig: ConfigView = JSON.parse(battleConfigText);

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
  /** What it does, in a few words (the legend and the hover line). */
  does: string;
};

const ABILITY_WORDS: Record<AbilityKind, (a: Ability) => string> = {
  burst: (a) => (a.targets > 1 ? `flak at ${a.targets}` : 'sting'),
  beam: () => 'laser',
  rail: () => 'railgun',
  missiles: (a) => `missiles at ${a.targets}`,
  repair: (a) => `repairs ${a.targets}`,
};

export const abilityWords = (a: Ability): string => ABILITY_WORDS[a.kind](a);

export const DEFS: Def[] = [
  ...battleConfig.ships.map((s) => ({
    id: s.id,
    name: s.name,
    human: true,
    big: s.size === 'big',
    boss: false,
    scout: false,
    abilities: s.abilities,
    does: s.abilities.map(abilityWords).join(' + '),
  })),
  ...battleConfig.enemies.map((e) => ({
    id: e.id,
    name: e.name,
    human: false,
    big: e.boss,
    boss: e.boss,
    scout: e.scout,
    abilities: e.abilities,
    does: e.scout ? 'no weapons: it watches' : e.abilities.map(abilityWords).join(' + '),
  })),
];

export const SHIP_IDS: string[] = battleConfig.ships.map((s) => s.id);
/** The mock's unlock presets (236: production draws from whatever is unlocked): the start's
 * types, or every type. */
export const UNLOCKS: { name: string; types: string[] }[] = [
  { name: 'start', types: battleConfig.warships.start },
  { name: 'all', types: SHIP_IDS },
];
export const defIndex = (id: string): number => DEFS.findIndex((d) => d.id === id);
export const TICKS_PER_SECOND = battleConfig.ticks_per_second;
export const num = (fx: string): number => Number(fx);
export const FIELD = Object.fromEntries(Object.entries(battleConfig.field).map(([k, v]) => [k, Number(v)])) as Record<string, number>;

/** How each type is drawn: its color (humanity's in cool and green families, the enemy's in
 * reds and ambers) and its silhouette's size in field units. Since 239 every ship and every
 * Drone and Lancer is three times 238's (fewer, stronger units), drawn about 1.2 times the
 * size (Picket 11 → 13.5; larger crowds the formation's slots); the Scout and Surveyor are
 * unchanged, and the mothership grew (48 → 60) to stay well above the Dreadnought. */
export const LOOK: Record<string, { color: string; trim: string; size: number }> = {
  picket: { color: '#7fe3ff', trim: '#e8fbff', size: 13.5 },
  cutter: { color: '#5fb0ff', trim: '#d8ecff', size: 14.5 },
  hornet: { color: '#ffd35f', trim: '#fff2c4', size: 14.5 },
  tender: { color: '#6fe08a', trim: '#e0ffe8', size: 14.5 },
  ranger: { color: '#c39bff', trim: '#f0e6ff', size: 17 },
  carrier: { color: '#4f8ff0', trim: '#cfe2ff', size: 33 },
  dreadnought: { color: '#b8c6dc', trim: '#ffffff', size: 38 },
  ark: { color: '#47c46a', trim: '#d4ffe0', size: 32 },
  aegis: { color: '#e8d27a', trim: '#ffffff', size: 76 }, // 261: twice the Dreadnought (Matt)
  drone: { color: '#ff4d3d', trim: '#ff9a8a', size: 7 },
  lancer: { color: '#ff8a3d', trim: '#ffd2a8', size: 13.5 },
  mothership: { color: '#5a0f14', trim: '#ff4d3d', size: 60 },
  scout: { color: '#ffb03d', trim: '#fff0c8', size: 10 },
  surveyor: { color: '#e06a3a', trim: '#ffd8b8', size: 16 },
};

/** The build-up's placeholders (Integration, docs/ui/battle.md): the arrival's year (about
 * 2200, docs/storyline.md), and a year's days (the game's `days_per_year`). */
export const ARRIVAL_YEAR = 2200;
export const DAYS_PER_YEAR = 365;

/** The mock's presets: an early fleet that falls, an Act 2 fleet that wins, an end game. Their
 * industry is 239's ×2.4 over the earlier presets (ship costs scaled with 239's ships). */
export type BuildUp = { industry: number; combatStrength: number; opening: number; unlocked: string[]; seed: number };
const unlockTypes = (name: string): string[] => UNLOCKS.find((s) => s.name === name)?.types ?? [];
export const PRESETS: { id: string; label: string; start: Omit<BuildUp, 'seed'> }[] = [
  { id: 'early', label: 'Early fleet', start: { industry: 3.6, combatStrength: 1, opening: 2170, unlocked: unlockTypes('start') } },
  { id: 'act2', label: 'Act 2 fleet', start: { industry: 25.2, combatStrength: 1, opening: 2170, unlocked: unlockTypes('all') } },
  { id: 'end', label: 'End game', start: { industry: 72, combatStrength: 1.5, opening: 2160, unlocked: unlockTypes('all') } },
];
