//! Plan-following for the author (docs/agents.md, *Plans*): the current phase set on the
//! directives at each look, and the build-out's stall clock (`Author::grew_day`).

use hh_core::View;

use super::Author;

impl Author {
    /// Sets the plan's current phase on the directives.
    pub(crate) fn follow_plan(&mut self, v: &View) {
        if let Some(plan) = &self.run_plan {
            let stale = plan.apply(v, &mut self.dir);
            self.stale_days = stale.unwrap_or(self.own_stale).max(1);
            let seen = (v.run, plan.phase(v));
            let progress = self.dir.build_progress(v);
            if seen != self.out_seen || progress > self.out_best {
                self.out_seen = seen;
                self.out_best = progress;
                self.grew_day = v.day;
            }
        }
    }
}
