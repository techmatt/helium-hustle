// A demand label's color (644), the same on a pad, in Markets and in Recent Activity: LOW red, MEDIUM the
// usual text, HIGH light green, VERY HIGH strong green. The label is the engine's; no threshold is known here.

import type { DemandTier } from '../engine';

const CLASS: Record<DemandTier, string | undefined> = {
  LOW: 'demand-low',
  MEDIUM: undefined,
  HIGH: 'demand-high',
  'VERY HIGH': 'demand-very-high',
};

export function demandClass(tier: DemandTier | null | undefined): string | undefined {
  return tier ? CLASS[tier] : undefined;
}
