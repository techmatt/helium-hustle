//! The boredom tool: which command it is and how many processors run it (docs/generalist-programs.md).

use super::*;

impl Generalist {
    /// Its boredom tool's command: Dream, whatever its axis (657), or with `dream_tool=0` the axis's own (Dream,
    /// Theorize; none for the Nationalist, whose tool is a building, the Dome). None with `tool_procs=0`.
    pub(super) fn tool(&self) -> Option<&'static str> {
        if self.tool_procs == 0 {
            return None;
        }
        if self.dream {
            return Some(roles::dream()).filter(|d| !d.is_empty());
        }
        roles::tool_command(self.axis)
    }

    /// Processors the boredom tool takes now (at most `spare`): none unless it is
    /// open and boredom is at `tool_at`% of its cap or past; Dream's enough to meet the day's growth, at most
    /// `tool_procs` (657: two, as a third costs the run more than the days it adds earn); Theorize's one
    /// while a step relieves at least a day's growth, else up to `tool_procs`.
    pub(super) fn tool_seats(&self, v: &View, spare: u32) -> u32 {
        if self.opening(v) {
            return 0;
        }
        let Some(tool) = self.tool().filter(|t| command_unlocked(v, t)) else { return 0 };
        // Act 1 has no cap (288): no seat on the tool.
        if v.boredom.cap.is_none_or(|c| v.boredom.amount.mul_int(100) < c.mul_int(self.tool_at)) {
            return 0;
        }
        // A step it can't pay for fails: no seat until its inputs are on hand.
        if tool_inputs(v, tool).any(|(r, q)| amount(v, r) < q) {
            return 0;
        }
        let relief = -command_boredom(v, tool);
        // `dream_tool` (367): enough Dreams to meet the day's growth, at most `tool_procs`.
        if self.dream && relief > Fx::ZERO {
            let seats = v.boredom.rate.checked_div(relief).unwrap_or(Fx::MAX).ceil_int().max(1);
            return u32::try_from(seats).unwrap_or(u32::MAX).min(self.tool_procs).min(spare);
        }
        let want = if relief <= Fx::ZERO || relief >= v.boredom.rate { 1 } else { self.tool_procs };
        want.min(spare)
    }
}
