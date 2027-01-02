//! A program's edits: its lines set, edited in place (the pointer and each kept line's day
//! carried along), cleared and undone, its draft mark, Restart (docs/rules/programs.md).

use super::*;
use crate::state::Jump;

pub(super) fn program_mut(g: &mut GameState, program: u32) -> Result<&mut Program, String> {
    let n = g.run.programs.len();
    g.run.programs.get_mut(program as usize).ok_or_else(|| format!("Program {}: there are {n}", slot_letter(program)))
}

/// Replaces a program's queue; its pointer restarts at the top. What this run
/// hasn't unlocked yet is accepted: run, such a line is passed over free
/// ([`locked`] says why). A line its variables or (496) the program's lists refuse is kept as text
/// ([`placed`]).
pub fn set_program(r: &Rules, g: &mut GameState, program: u32, entries: &[Entry]) -> Result<(), String> {
    let source = program_mut(g, program)?.source.filter(|_| !entries.is_empty());
    let entries = &*placed(r, g, program, entries, source)?;
    let edited = variables::edited(g, &g.run.programs[program as usize].entries, entries);
    if respace(program_mut(g, program)?, entries) {
        return Ok(());
    }
    variables::start(g, program, &edited);
    // (395) An edit, not a load: the lines last loaded or saved are kept to compare with.
    let cleared = clearing(g, program, entries);
    program_mut(g, program)?.editing();
    put_entries(g, program, entries)?;
    program_mut(g, program)?.clear(cleared);
    variables::refresh(r, g);
    Ok(())
}

/// (524) `entries` as tab `program` would hold them, standing for Library program `source`: read
/// with the variables the programs declare once they are there (`Run.declared`, left so for the
/// caller, who puts them in), each line that then can't stand kept as text
/// ([`variables::fitted`]). `Err` where the tab can't take them; the game is then as it was.
pub(super) fn placed(
    r: &Rules,
    g: &mut GameState,
    program: u32,
    entries: &[Entry],
    source: Option<u32>,
) -> Result<Vec<Entry>, String> {
    let p = program_mut(g, program)?;
    let lines = std::mem::replace(&mut p.entries, entries.to_vec());
    let from = std::mem::replace(&mut p.source, source);
    let declared = variables::walk(r, g, &[]).declared;
    let declared = std::mem::replace(&mut g.run.declared, declared);
    let out = variables::fitted(r, g, entries).into_owned();
    let fits = check_entries(r, g, program, &out);
    let p = &mut g.run.programs[program as usize];
    (p.entries, p.source) = (lines, from);
    if let Err(why) = fits {
        g.run.declared = declared;
        return Err(why);
    }
    Ok(out)
}

/// (492) `entries` are the program's lines with other blank lines between them.
fn only_blanks(p: &Program, entries: &[Entry]) -> bool {
    p.entries != entries && same_lines(&p.entries, entries)
}

/// (492, 665) Whether action `a` leaves a program the lines it had, blank ones aside: no program edit for a
/// hands-free run, though its pointer may go back to the top, as a Restart's does.
pub fn same_program(r: &Rules, g: &GameState, a: &crate::action::Action) -> bool {
    use crate::action::Action as A;
    match a {
        A::SetProgram { program, entries } | A::EditProgram { program, entries, .. } => {
            g.run.programs.get(*program as usize).is_some_and(|p| same_lines(&p.entries, entries))
        }
        A::LoadLoadout { loadout, program } => super::holds_loadout(r, g, *loadout, *program),
        _ => false,
    }
}

/// (492) An edit of blank lines alone: the lines take them and nothing else moves, the pointer,
/// its days and this pass's results included; the tab counts as edited (395). False for any other.
fn respace(p: &mut Program, entries: &[Entry]) -> bool {
    let only = only_blanks(p, entries);
    if only {
        p.editing();
        p.entries = entries.to_vec();
        p.settle_startup();
    }
    only
}

/// (443) What an edit to `entries` clears, for [`Program::clear`]: the tab as it stands when
/// the edit takes its last lines; `None` when lines stay or there were none.
fn clearing(g: &GameState, program: u32, entries: &[Entry]) -> Option<Cleared> {
    let p = g.run.programs.get(program as usize)?;
    (entries.is_empty() && !p.entries.is_empty()).then(|| Cleared {
        entries: p.entries.clone(),
        saved: p.saved.clone(),
        source: p.source,
        inline: p.inline,
    })
}

/// (443) Undoes an emptied tab: into a tab with no lines, clear `at` of `Program::cleared`
/// (`None`: the latest) comes back, standing against the Library as it did; it and any clear
/// after it leave the list. The pointer starts at the top.
pub fn undo_clear(r: &Rules, g: &mut GameState, program: u32, at: Option<u32>) -> Result<(), String> {
    let n = slot_letter(program);
    let p = program_mut(g, program)?;
    if !p.entries.is_empty() {
        return Err(format!("Program {n} is not empty"));
    }
    let at = at.map(|a| a as usize).or(p.cleared.len().checked_sub(1)).unwrap_or(0);
    let c = p.cleared.get(at).cloned().ok_or_else(|| format!("Program {n}: no clear to undo"))?;
    p.cleared.truncate(at);
    let entries = placed(r, g, program, &c.entries, c.source)?;
    put_entries(g, program, &entries)?;
    let p = program_mut(g, program)?;
    p.saved = c.saved;
    p.source = c.source;
    p.inline = c.inline;
    p.settle_startup();
    variables::refresh(r, g);
    Ok(())
}

/// (398) The page's Text draft of a tab stands (`draft`) or is gone (applied or discarded):
/// [`Program::unsaved`] counts it, so a program's `load` into the tab is held back.
pub fn set_draft(g: &mut GameState, program: u32, draft: bool) -> Result<(), String> {
    let p = program_mut(g, program)?;
    p.draft = draft;
    p.settle_startup();
    Ok(())
}

/// (377) Restarts a program: the pointer back to the top with no runs done, every repeat
/// line's pass and `until done` mark cleared, so each line runs fresh from the next step
/// (paused: the next tick). Its lines and today's outcomes stay; today's loop mark goes.
pub fn restart(g: &mut GameState, program: u32) -> Result<(), String> {
    program_mut(g, program)?.rewind();
    retry::forget_broken(g, program);
    if let Some(t) = g.run.today.steps.get_mut(&program) {
        t.looped = None;
    }
    Ok(())
}

/// (446) The `if` whose chain the branch line `at` continues, going up over its earlier branches
/// (an unparsed line among them is one half typed, or its body); `None` when there is none.
pub(super) fn chain_head(entries: &[Entry], at: usize) -> Option<usize> {
    let depth = entries.get(at)?.depth;
    for (j, e) in entries[..at].iter().enumerate().rev() {
        match &e.op {
            _ if e.depth > depth => {}
            _ if e.depth < depth => return None,
            Op::If { .. } => return Some(j),
            Op::ElseIf { .. } | Op::Unparsed { .. } => {}
            _ => return None,
        }
    }
    None
}

/// (446) The days a line's repeats ask for: a command's count, or its variable's value now
/// (328); 1 for any other line.
pub fn line_days(g: &GameState, e: &Entry) -> u32 {
    match (&e.op, &e.var) {
        (Op::Command { .. }, Some(v)) => variables::count(g, v),
        (Op::Command { count, .. }, None) => *count,
        _ => 1,
    }
}

/// Edits a program's queue without moving its pointer (Matt, 140): `from[j]` is
/// the old line new line `j` came from (`None`: a new line), each old line at
/// most once. The pointer stays on its instruction wherever that line went,
/// with its runs done (a count raised to 4 at 2 of 3 goes on at 3 of 4); a
/// count lowered to or below the runs done, it moves to the next line. An
/// instruction changed in place keeps the pointer, with no runs done. The
/// current line deleted, the pointer goes to the line now in its place (the
/// one after the last kept line above it), fresh. Each line's repeat record and
/// today's outcome go with it. A line its variables or (496) the program's lists refuse is kept as
/// text ([`placed`]). (524) A `var` line whose value this edit changed sets the current value too.
pub fn edit_program(
    r: &Rules,
    g: &mut GameState,
    program: u32,
    entries: &[Entry],
    from: &[Option<u32>],
) -> Result<(), String> {
    let source = program_mut(g, program)?.source.filter(|_| !entries.is_empty());
    let entries = &*placed(r, g, program, entries, source)?;
    let edited = variables::edited(g, &g.run.programs[program as usize].entries, entries);
    if respace(program_mut(g, program)?, entries) {
        return Ok(());
    }
    // 665: the same lines in the same places (a variable set to the value it starts at) are no edit.
    let p = program_mut(g, program)?;
    if p.entries == entries && from.iter().enumerate().all(|(j, k)| *k == Some(j as u32)) {
        return Ok(());
    }
    variables::start(g, program, &edited);
    let n = slot_letter(program);
    let cleared = clearing(g, program, entries);
    let old_len = g.run.programs[program as usize].entries.len();
    if from.len() != entries.len() {
        return Err(format!("Program {n}: {} lines but {} origins", entries.len(), from.len()));
    }
    let mut used = vec![false; old_len];
    for k in from.iter().flatten() {
        let k = *k as usize;
        if k >= old_len || std::mem::replace(&mut used[k], true) {
            return Err(format!("Program {n}: a bad origin, line {}", k + 1));
        }
    }
    // Old line -> new line.
    let to: BTreeMap<u32, u32> = from.iter().enumerate().filter_map(|(j, k)| k.map(|k| (k, j as u32))).collect();
    let (len, top) = (entries.len() as u32, crate::state::top_of(entries) as u32);
    let days: Vec<u32> = entries.iter().map(|e| line_days(g, e)).collect();
    let p = program_mut(g, program)?;
    // (645) A line that broke today, and one to be run again, go where their line does, typed over too.
    let broke = |line: u32, p: &Program| retry::carried(&p.entries, entries, from, line);
    let again = retry::carried_retry(&p.entries, entries, from, &days, p.retry);
    let p = &g.run.programs[program as usize];
    g.run.today.broke.0.retain_mut(|x| x.0 != program || broke(x.1, p).map(|j| x.1 = j).is_some());
    let p = program_mut(g, program)?;
    p.retry = again;
    let (entry, step) = (p.entry, p.step);
    let old_entry = entry;
    let wrap = |j: u32| if j >= len { top } else { j };
    let (raw, step) = match to.get(&entry) {
        Some(&j) => {
            let (old, new) = (&p.entries[entry as usize].op, &entries[j as usize].op);
            match (old, new) {
                (Op::Command { command: a, target: ta, .. }, Op::Command { command: b, target: tb, .. })
                    if a == b && ta == tb =>
                {
                    // None done yet, it stays, a variable at 0 too: that line still takes its day.
                    if step > 0 && step >= days[j as usize] {
                        (j + 1, 0)
                    } else {
                        (j, step)
                    }
                }
                _ if old == new => (j, step),
                // (487) `3x fund AXIS` made `fund AXIS`, or the other way.
                _ if step > 0 && same_instruction(old, new) && funds_variable(old).is_some() => {
                    if step >= days[j as usize] {
                        (j + 1, 0)
                    } else {
                        (j, step)
                    }
                }
                _ => (j, 0),
            }
        }
        // The line now in its place: after the last kept line that stood above it.
        None => (to.range(..entry).map(|(_, &j)| j + 1).max().unwrap_or(0), 0),
    };
    // 524: never on a `var` line, nor above one.
    let (raw, step) = if raw < top { (top, 0) } else { (raw, step) };
    let entry = wrap(raw);
    let repeats = std::mem::take(&mut p.repeats);
    // (458) A line made another instruction keeps nothing of the old one's.
    let to_same: BTreeMap<u32, u32> = to
        .iter()
        .filter(|&(&k, &j)| same_line(&p.entries[k as usize], &entries[j as usize]))
        .map(|(&k, &j)| (k, j))
        .collect();
    // A line the pointer left keeps no pass in progress; one it stays on keeps its own.
    p.repeats = repeats
        .into_iter()
        .filter_map(|(k, rep)| to_same.get(&k).map(|&j| (j, rep)))
        .filter(|&(j, _)| days[j as usize] > 1)
        .collect();
    // (374) An `until done` pass's mark goes with its block line.
    let unfinished = std::mem::take(&mut p.unfinished);
    p.unfinished = unfinished
        .into_iter()
        .filter_map(|k| to.get(&k).copied())
        .filter(|&j| matches!(entries[j as usize].op, Op::UntilDone {}))
        .collect();
    // (438) An `else if` waiting to be checked still is, where the pointer stays on it; (446) or
    // where a new `else if` or `else` of its depth stands in its place (its condition typed over
    // in Text; half typed, the line doesn't read and holds the mark for the next edit), in the
    // chain of the same `if`: another chain's branch may already be decided.
    let same_chain = |k: u32, j: u32| {
        let head = chain_head(&p.entries, k as usize).and_then(|h| to.get(&(h as u32)).copied());
        p.entries.get(k as usize).map(|e| e.depth) == entries.get(j as usize).map(|e| e.depth)
            && head.is_some()
            && head == chain_head(entries, j as usize).map(|h| h as u32)
    };
    let waited = p.else_if;
    p.else_if =
        p.else_if.and_then(|k| to.get(&k).copied().or_else(|| same_chain(k, entry).then_some(entry))).filter(|&j| {
            j == entry
                && step == 0
                && matches!(entries[j as usize].op, Op::ElseIf { .. } | Op::Else {} | Op::Unparsed { .. })
        });
    // (458) The edit took away the `else if` that waited: its chain ended with no branch run, at
    // the last branch left above the pointer.
    let ended = waited.filter(|_| p.else_if.is_none()).and_then(|k| {
        let head = *to.get(&(chain_head(&p.entries, k as usize)? as u32))? as usize;
        let depth = entries[head].depth;
        (head..(raw.min(len) as usize)).rev().find(|&j| {
            entries[j].depth == depth
                && match entries[j].op {
                    Op::If { .. } => j == head,
                    Op::ElseIf { .. } => chain_head(entries, j) == Some(head),
                    _ => false,
                }
        })
    });
    // (458) The lines this pass hasn't run: new or changed in this edit (its indent and blank lines aside), or moved
    // up from below the pointer. A note, `continue`, `break` or `breakpoint` has nothing to do; the line the pointer was on
    // has its own rule above.
    let flat = |e: &Entry| Entry { depth: 0, gap: 0, ..e.clone() };
    let runs = |e: &Entry| !e.op.is_text() && !e.op.is_free_control();
    let fresh: Vec<bool> = from
        .iter()
        .zip(entries)
        .map(|(k, e)| {
            runs(e) && k.is_none_or(|k| k != old_entry && (k > old_entry || flat(&p.entries[k as usize]) != flat(e)))
        })
        .collect();
    // One now under another block line than before: it hasn't run there.
    let moved: Vec<bool> = (0..entries.len())
        .map(|j| {
            from[j].is_some_and(|k| {
                k != old_entry
                    && runs(&entries[j])
                    && match (block_line(entries, j), block_line(&p.entries, k as usize)) {
                        (None, None) => false,
                        (Some(q), Some(o)) => from[q] != Some(o as u32),
                        _ => true,
                    }
            })
        })
        .collect();
    let undone = |u: usize, j: usize| fresh[j] || (j != u && moved[j]);
    // (458) The pointer left its line: it was deleted, or its lowered count is already done.
    let left = to.get(&old_entry) != Some(&raw);
    // The loops around that line, innermost first, which this edit keeps.
    let around: Vec<usize> = match to.get(&old_entry) {
        Some(&j) => loops_around(entries, j as usize),
        None if (old_entry as usize) < p.entries.len() => loops_around(&p.entries, old_entry as usize)
            .into_iter()
            .filter_map(|w| to.get(&(w as u32)).map(|&j| j as usize))
            .filter(|&j| matches!(entries[j].op, Op::While { .. } | Op::UntilDone {}))
            .collect(),
        None => Vec::new(),
    };
    // (413) This pass's results move with their lines; a line edited into another has none. (458)
    // Its repeat count and its indent aside: a repeat raised or lowered goes on with its days.
    let bare = |e: &Entry| match &e.op {
        Op::Command { .. } => {
            let mut bare = flat(e);
            if let Op::Command { count, .. } = &mut bare.op {
                *count = 0;
            }
            Entry { var: None, ..bare }
        }
        // (487) `fund AXIS`, as `3x fund AXIS` with its count aside.
        op => match funds_variable(op) {
            Some(v) => Entry { op: Op::command(FUND, Some(v), 0), var: None, ..flat(e) },
            None => flat(e),
        },
    };
    let mut results = std::mem::take(&mut p.results);
    let old_kept = std::mem::take(&mut results.kept);
    let old = std::mem::take(&mut results.lines);
    for (k, r) in old.into_iter().enumerate() {
        if let (Some(r), Some(&j)) = (r, to.get(&(k as u32))) {
            if bare(&p.entries[k]) == bare(&entries[j as usize]) {
                results.set(j as usize, r);
            }
        }
    }
    // (543) A line's kept trouble goes with any edit to it, its count included; its indent and
    // blank lines aside.
    for (k, r) in old_kept.into_iter().enumerate() {
        if let (Some(r), Some(&j)) = (r, to.get(&(k as u32))) {
            if flat(&p.entries[k]) == flat(&entries[j as usize]) {
                results.keep(j as usize, Some(r));
            }
        }
    }
    // (614) What an `if` or `while` read goes with it the same way.
    for (k, r) in std::mem::take(&mut results.reads).into_iter().enumerate() {
        if let (Some(r), Some(&j)) = (r, to.get(&(k as u32))) {
            if flat(&p.entries[k]) == flat(&entries[j as usize]) {
                results.note_read(j as usize, r);
            }
        }
    }
    let (old, mut jumps) = (std::mem::take(&mut results.passed), std::mem::take(&mut results.jumps));
    for (k, o) in old.into_iter().enumerate() {
        if let (Some(o), Some(&j)) = (o, to.get(&(k as u32))) {
            if bare(&p.entries[k]) == bare(&entries[j as usize]) {
                // (581) What jumped it, where that line went; a line whose block is gone, or (584) is
                // another line now, says no more.
                let jump = jumps.get_mut(k).and_then(Option::take);
                let same = |by: u32| {
                    let j = *to.get(&by)?;
                    (bare(&p.entries[by as usize]) == bare(&entries[j as usize])).then_some(j)
                };
                match jump.and_then(|x| Some(Jump { by: same(x.by)?, ..x })) {
                    Some(jump) if o == LineOutcome::Jumped => results.pass_over(j as usize, jump),
                    _ => results.pass(j as usize, o),
                }
            }
        }
    }
    p.results = results;
    p.editing();
    p.entries = entries.to_vec();
    p.clear(cleared);
    p.entry = entry;
    p.step = step;
    note_edit(r, g, program as usize, &undone, &around, raw as usize, ended);
    // The line itself, its count now done: a goal the edit gave it is still to meet.
    if let Some(j) = to.get(&old_entry).filter(|_| left).map(|&j| j as usize) {
        if goal_met(r, g, &resolved(r, g, &entries[j])) == Some(false) {
            mark_unfinished(g, program as usize, j);
        }
    }
    if let Some(lines) = g.run.today.lines.remove(&program) {
        let moved: BTreeMap<u32, LineOutcome> =
            lines.into_iter().filter_map(|(k, o)| to_same.get(&k).map(|&j| (j, o))).collect();
        if !moved.is_empty() {
            g.run.today.lines.insert(program, moved);
        }
    }
    // Today's loop mark (the tab's hover) follows its `while` line, or goes with it (322).
    if let Some(t) = g.run.today.steps.get_mut(&program) {
        t.looped = t.looped.and_then(|w| to.get(&w).copied());
    }
    let prefix = format!("program:{program}:");
    let mine: Vec<String> = g.run.today.shorts.keys().filter(|k| k.starts_with(&prefix)).cloned().collect();
    let mut moved = Vec::new();
    for k in mine {
        let s = g.run.today.shorts.remove(&k).expect("listed above");
        if let Some(&j) = k[prefix.len()..].parse::<u32>().ok().and_then(|line| to_same.get(&line)) {
            moved.push((format!("{prefix}{j}"), s));
        }
    }
    g.run.today.shorts.extend(moved);
    // (458) A pointer whose line went leaves its loop as a step does: at the body's end a true
    // `while` or an `until done` pass not done goes back to the body's first line.
    if left && len > 0 {
        let to = land_from(r, g, program as usize, around, entry as usize, false) as u32;
        let p = program_mut(g, program)?;
        p.entry = to;
        // Back at the top, the pass is over, as a step's wrap has it.
        p.results.stale |= to == top && raw != top;
    }
    variables::refresh(r, g);
    Ok(())
}

/// The block line whose body holds `line`: the first above it less deep.
fn block_line(entries: &[Entry], line: usize) -> Option<usize> {
    (0..line).rev().find(|&q| entries[q].depth < entries[line].depth)
}

/// [`same_instruction`], and (616) a `load` line's still loads by the same variable.
pub(super) fn same_line(a: &Entry, b: &Entry) -> bool {
    same_instruction(&a.op, &b.op) && variables::loads_by(a) == variables::loads_by(b)
}

/// (458) Whether an edited line is still the instruction it was: its verb and what it names, its
/// count, target number and condition aside.
fn same_instruction(a: &Op, b: &Op) -> bool {
    if funds_variable(a).is_some_and(|v| funds_variable(b) == Some(v)) {
        return true;
    }
    match (a, b) {
        (Op::Command { command: a, target: ta, .. }, Op::Command { command: b, target: tb, .. }) => a == b && ta == tb,
        (Op::Build { building: a, .. }, Op::Build { building: b, .. }) => a == b,
        (Op::Act { verb: a, target: ta, resource: ra, .. }, Op::Act { verb: b, target: tb, resource: rb, .. }) => {
            a == b && ta == tb && ra == rb
        }
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

/// (487) The variable a `fund X` line names, whichever form its count and rank give it: alone it
/// is a verb's (X may hold a project), with a count or a rank a command's.
fn funds_variable(op: &Op) -> Option<&str> {
    match op {
        Op::Command { command, target: Some(t), .. } if command == FUND => Some(t),
        Op::Act { verb: Verb::Fund, target: Some(t), resource: None, amount: None, up_to: None, .. }
            if variables::is_name(t) =>
        {
            Some(t)
        }
        _ => None,
    }
}

/// Whether `entries` may go in a program: on their form only, never on what
/// this run has unlocked.
pub(super) fn check_entries(r: &Rules, g: &GameState, program: u32, entries: &[Entry]) -> Result<(), String> {
    let n = slot_letter(program);
    if entries.len() > r.p.programs.max_entries {
        return Err(format!("Program {n}: at most {} lines", r.p.programs.max_entries));
    }
    if program as usize >= g.run.programs.len() {
        return Err(format!("Program {n}: there are {}", g.run.programs.len()));
    }
    let lists = lists::Lists::of(entries);
    for ((i, e), block) in entries.iter().enumerate().zip(blocks(entries)) {
        let fits = lists.error(g, i, e).map_or(Ok(()), Err).and_then(|()| check_line(r, g, e, &block));
        fits.map_err(|why| format!("Program {n}, line {}: {why}", i + 1))?;
    }
    Ok(())
}
