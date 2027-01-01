//! (645) A `load` line that broke, run again once it is fixed (docs/rules/programs-actions.md, *A broken
//! load run again*): which line broke and where it stands after edits, whether it would be run again
//! now, the action that asks for it, and the day it takes, the pointer left where it stood.

use super::blocks::loops_around;
use super::*;
use crate::state::Retry;

/// The `load` line of tab `program` that failed or was held back on the day just played
/// (`Today.broke`), where the edits since have left it, and as it was then.
fn broken(g: &GameState, program: u32) -> Option<(u32, &Entry)> {
    g.run.today.broke.0.iter().find(|x| x.0 == program).map(|(_, line, was)| (*line, was))
}

/// Notes that `load` line `line` of tab `program` failed or was held back today. A line has one day's
/// runs, so a program has one such line a day.
pub(super) fn note_broken(g: &mut GameState, program: u32, line: u32) {
    let was = g.run.programs[program as usize].entries[line as usize].clone();
    forget_broken(g, program);
    g.run.today.broke.0.push((program, line, was));
}

/// Tab `program`'s lines were replaced or restarted: none of them broke.
pub(super) fn forget_broken(g: &mut GameState, program: u32) {
    g.run.today.broke.0.retain(|x| x.0 != program);
}

/// Whether `e` takes a day by itself: no block line, and nothing free (a note, `breakpoint`, a line that
/// doesn't read, one locked now).
fn takes_a_day(r: &Rules, g: &GameState, e: &Entry) -> bool {
    !e.op.is_text() && !e.op.is_free_control() && !e.op.opens_block() && locked(r, g, e).is_none()
}

/// The same line, its indent and blank lines aside.
fn unchanged(a: &Entry, b: &Entry) -> bool {
    let flat = |e: &Entry| Entry { depth: 0, gap: 0, ..e.clone() };
    flat(a) == flat(b)
}

/// The line of tab `program` that broke on the day just played, and whether it is run again when play goes
/// on: changed since, if it still takes a day; as it was, if it would work now (so a break never
/// repeats by itself). `None`: none broke, or it is gone.
pub fn broken_line(r: &Rules, g: &GameState, program: u32) -> Option<(u32, bool)> {
    let (line, was) = broken(g, program)?;
    let e = g.run.programs.get(program as usize)?.entries.get(line as usize)?;
    let works = || {
        load_failure(r, g, program, e).is_none()
            && variables::value_error(r, g, e).is_none()
            && load_blocked(r, g, program, &resolved(r, g, e)).is_none()
    };
    Some((line, takes_a_day(r, g, e) && (!unchanged(was, e) || works())))
}

/// Line `line` of tab `program` runs on the program's next step, alone: the pointer waits where it
/// stands and goes on from there after. Standing on the line already, it runs next as it is. No
/// program edit (`achievements::hand_act`).
pub fn retry_line(r: &Rules, g: &mut GameState, program: u32, line: u32) -> Result<(), String> {
    let n = slot_letter(program);
    let p = program_mut(g, program)?;
    let e = p.entries.get(line as usize).cloned().ok_or_else(|| format!("Program {n}: no line {}", line + 1))?;
    if !takes_a_day(r, g, &e) {
        return Err(format!("Program {n}, line {}: nothing to run again", line + 1));
    }
    let p = program_mut(g, program)?;
    p.retry = (p.entry != line).then_some(Retry { line, step: 0 });
    Ok(())
}

/// Program `i`'s step of the day where a line is to be run again: that line's day, with nothing else of the
/// program moved (its pointer, the days done there, an `else if` waiting). False: there is
/// none, and the step is the pointer's.
pub(super) fn step_again(r: &Rules, g: &mut GameState, i: usize, src: &str, k: u32) -> bool {
    let Some(Retry { line, step }) = g.run.programs[i].retry.take() else { return false };
    // Locked since (its variable's value, say): it would be passed over free.
    let runs = g.run.programs[i].entries.get(line as usize).is_some_and(|e| takes_a_day(r, g, e));
    if !runs {
        return false;
    }
    let p = &mut g.run.programs[i];
    let (entry, days, else_if, stale) = (p.entry, p.step, p.else_if.take(), p.results.stale);
    let unfinished = p.unfinished.clone();
    (p.entry, p.step, p.results.stale) = (line, step, false);
    // A load into its own tab put new lines there, from their top.
    let Some(through) = step_line(r, g, i, src, k, true) else { return true };
    let p = &mut g.run.programs[i];
    // 524: the load may have made a red `var` line of this program read.
    let entry = p.wrap((entry as usize).max(p.top())) as u32;
    (p.entry, p.step, p.else_if, p.results.stale) = (entry, days, else_if, stale);
    p.retry = (!through).then_some(Retry { line, step: step + 1 });
    // Failed again, it holds an `until done:` only while the pointer is still in it: one left is over.
    let around = loops_around(&p.entries, entry as usize);
    p.unfinished.retain(|u| unfinished.contains(u) || around.contains(&(*u as usize)));
    true
}

/// Where an edit (`from`, as `edit_program`'s) leaves old line `line`: the line that names it; else, moved or typed
/// over, one of the new lines, as an editor matching lines by what they say sends it (one deleted, one
/// added): the same line elsewhere; the one at its place between its kept neighbors, when as many
/// came there as went; or its place among the `load` lines, when as many came as went. `None`: deleted.
pub(super) fn carried(old: &[Entry], new: &[Entry], from: &[Option<u32>], line: u32) -> Option<u32> {
    let at = |k: u32| from.iter().position(|f| *f == Some(k));
    if let Some(j) = at(line) {
        return Some(j as u32);
    }
    let was = old.get(line as usize)?;
    let came = |j: &usize| from[*j].is_none();
    if let Some(j) = (0..new.len()).filter(came).find(|&j| unchanged(was, &new[j])) {
        return Some(j as u32);
    }
    let above = (0..line).rev().find_map(|k| at(k).map(|j| (k + 1, j + 1))).unwrap_or((0, 0));
    let below =
        (line + 1..old.len() as u32).find_map(|k| at(k).map(|j| (k, j))).unwrap_or((old.len() as u32, new.len()));
    let between: Vec<usize> = (above.1..below.1).filter(came).collect();
    if between.len() == (below.0 - above.0) as usize {
        return Some(between[(line - above.0) as usize] as u32);
    }
    let went: Vec<u32> = (0..old.len() as u32).filter(|&k| is_load_line(&old[k as usize]) && at(k).is_none()).collect();
    let loads: Vec<usize> = (0..new.len()).filter(came).filter(|&j| is_load_line(&new[j])).collect();
    let place = went.iter().position(|&k| k == line).filter(|_| went.len() == loads.len())?;
    Some(loads[place] as u32)
}

/// The line to be run again after an edit: where the line went, its days done kept while it is the same
/// instruction and has more to run.
pub(super) fn carried_retry(
    old: &[Entry],
    new: &[Entry],
    from: &[Option<u32>],
    days: &[u32],
    retry: Option<Retry>,
) -> Option<Retry> {
    let Retry { line, step } = retry?;
    let j = carried(old, new, from, line)?;
    let (was, now) = (old.get(line as usize)?, &new[j as usize]);
    let step = if edit::same_line(was, now) { step } else { 0 };
    (step == 0 || step < days[j as usize]).then_some(Retry { line: j, step })
}
