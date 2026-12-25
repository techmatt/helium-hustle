//! Plan-following for the author (docs/author.md, *Plans*): the current phase set on the
//! directives at each look.

use hh_core::View;

use super::Author;

impl Author {
    /// Sets the plan's current phase on the directives.
    pub(crate) fn follow_plan(&mut self, v: &View) {
        if let Some(plan) = &self.run_plan {
            let stale = plan.apply(v, &mut self.dir);
            self.stale_days = stale.unwrap_or(self.own_stale).max(1);
        }
    }
}
