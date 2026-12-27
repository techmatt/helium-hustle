//! The boredom tool: which command it is and how many processors run it (docs/generalist-programs.md).

use super::*;

impl Generalist {
    /// The committed axis's boredom tool when it is a command (Dream, Theorize; the
    /// Nationalist's is a building, the Dome).
    pub(super) fn tool(&self) -> Option<&'static str> {
        if self.dream {
            return Some(roles::dream()).filter(|d| !d.is_empty());
        }
        roles::tool_command(self.axis)
    }

    /// The boredom tool it runs: the axis's tool command, else (277) Dream in Act 2 while
    /// a Dream is worth more than an earner's step, boredom priced ([`boredom_price`]).
    pub(super) fn boredom_tool(&self, v: &View) -> Option<&'static str> {
        self.tool().or_else(|| {
            Some(roles::dream())
                .filter(|d| self.dream_any && !d.is_empty() && v.earth_tech.is_some() && dream_pays(v, d))
        })
    }

    /// The axis's own tool command run beside Dream (`both`, 370): Theorize for the Rationalist.
    pub(super) fn second_tool(&self) -> Option<&'static str> {
        roles::tool_command(self.axis).filter(|t| self.both && self.dream && Some(*t) != self.tool())
    }

    /// Processors the boredom tool takes now (at most `spare`): none unless it is
    /// open, boredom is at `tool_at`% of its cap or past, and no project is the objective;
    /// one when a step relieves at least a day's growth (or relieves by an effect, as Dream),
    /// else up to `tool_procs`. Dream as another axis's tool (277): enough to meet the day's
    /// growth.
    pub(super) fn tool_seats(&self, v: &View, aim: &Aim, spare: u32) -> u32 {
        if self.opening(v) {
            return 0;
        }
        let Some(tool) = self.boredom_tool(v).filter(|t| command_unlocked(v, t)) else { return 0 };
        // Act 1 has no cap (288): no seat on the tool.
        if matches!(aim, Aim::Project(_))
            || v.boredom.cap.is_none_or(|c| v.boredom.amount.mul_int(100) < c.mul_int(self.tool_at))
        {
            return 0;
        }
        // A step it can't pay for fails: no seat until its inputs are on hand.
        if tool_inputs(v, tool).any(|(r, q)| amount(v, r) < q) {
            return 0;
        }
        let relief = -command_boredom(v, tool);
        if self.tool().is_none() && relief > Fx::ZERO {
            // Checked (345): a saturated rate (escalation at `Fx::MAX`) over a relief under 1.
            let seats = v.boredom.rate.checked_div(relief).unwrap_or(Fx::MAX).ceil_int().max(1);
            return u32::try_from(seats).unwrap_or(u32::MAX).saturating_add(self.dream_extra).min(spare);
        }
        // `dream_tool` (367): enough Dreams to meet the day's growth, at most `tool_procs`;
        // with `both` (370) twice that, half the steps the axis's own tool.
        if self.dream && relief > Fx::ZERO {
            let seats = v.boredom.rate.checked_div(relief).unwrap_or(Fx::MAX).ceil_int().max(1);
            let seats = u32::try_from(seats).unwrap_or(u32::MAX).saturating_add(self.dream_extra).min(self.tool_procs);
            // Doubled only once the second tool is open (its line is written then, below).
            let second = self.second_tool().is_some_and(|s| command_unlocked(v, s));
            let seats = if second { seats.saturating_mul(2) } else { seats };
            return seats.min(spare);
        }
        let want = if relief <= Fx::ZERO || relief >= v.boredom.rate { 1 } else { self.tool_procs };
        want.min(spare)
    }
}
