//! Plan-following for the author (docs/agents.md, *Plans*): the current phase set on the
//! directives at each look, and a `skip` phase's stalled build-order entries deferred or
//! dropped. Its clocks are `Author::skip_day` and `Author::grew_day`.

use hh_core::View;

use super::{Author, SKIP_DAYS};
use crate::agents::roles;

impl Author {
    /// Sets the plan's current phase on the directives.
    pub(crate) fn follow_plan(&mut self, v: &View) {
        if let Some(plan) = &self.run_plan {
            let stale = plan.apply(v, &mut self.dir);
            self.stale_days = stale.unwrap_or(self.own_stale).max(1);
            let seen = (v.run, plan.phase(v));
            if seen != self.out_seen {
                self.skipped.clear();
                self.deferred.clear();
            }
            if self.dir.skip {
                self.dir.build.retain(|x| !self.skipped.contains(x));
                // Deferred entries go last, in the order they stalled.
                self.dir.build.retain(|x| !self.deferred.contains(x));
                self.dir.build.extend(self.deferred.iter().filter(|x| !self.skipped.contains(x)).cloned());
            }
            let progress = self.dir.build_progress(v);
            if seen != self.out_seen || progress > self.out_best {
                self.out_seen = seen;
                self.out_best = progress;
                self.skip_day = v.day;
                self.grew_day = v.day;
            }
            // A `skip` phase (183): the first build-order entry short of its count that has
            // made no progress for `SKIP_DAYS` (this look's progress counted) is dropped for
            // the phase, never stalled on, and the progress mark rebased on what is left.
            // With `chain` (186) it is first deferred to the order's end, and dropped alone at
            // its second stall, the building's later entries kept: dropping every entry of
            // the building at a Fabricator's first wait for ice left run 3 one Fabricator.
            // Labs are never dropped, and nothing is while they are short: they come first
            // and are the run's science.
            if self.dir.skip && v.day.saturating_sub(self.skip_day) >= SKIP_DAYS {
                let short = |id: &str, n: u32| v.buildings.iter().any(|b| b.id == id && b.unlocked && b.owned < n);
                if !short(roles::maker("science"), self.dir.labs) {
                    if let Some(entry) = self.dir.build.iter().find(|(id, n)| short(id, *n)).cloned() {
                        if self.dir.chain && !self.deferred.contains(&entry) {
                            self.dir.build.retain(|x| *x != entry);
                            self.deferred.push(entry.clone());
                            self.dir.build.push(entry);
                        } else if self.dir.chain {
                            self.dir.build.retain(|x| *x != entry);
                            self.skipped.push(entry);
                        } else {
                            let gone: Vec<(String, u32)> = self.dir.build.iter().filter(|x| x.0 == entry.0).cloned().collect();
                            self.dir.build.retain(|x| x.0 != entry.0);
                            self.skipped.extend(gone);
                        }
                        self.out_best = self.dir.build_progress(v);
                        self.skip_day = v.day;
                    }
                }
            }
        }
    }
}
