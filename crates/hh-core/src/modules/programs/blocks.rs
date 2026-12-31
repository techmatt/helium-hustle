//! The pointer among a program's blocks (docs/rules/programs.md): a block line's body, the
//! loops around a line, where a check, a jump, a `continue` or `break` and a pass's end send the
//! pointer, and what an `until done` pass left unfinished, the goals an `if` skipped among it.
//! What a line does, and the day's step that calls these: `interpreter.rs`.

use super::*;
use crate::state::{How, Jump};

/// The end of `line`'s body, not wrapping: the first line below it no deeper than
/// it (or the program's length).
fn body_end(p: &Program, line: usize) -> usize {
    let depth = p.entries[line].depth;
    let mut j = line + 1;
    while p.entries.get(j).is_some_and(|e| e.depth > depth) {
        j += 1;
    }
    j
}

/// The line after `line`'s body (wrapping).
fn past_body(p: &Program, line: usize) -> usize {
    p.wrap(body_end(p, line))
}

/// Whether line `to` is in the body of block line `block`.
fn in_body(p: &Program, block: usize, to: usize) -> bool {
    to > block && to < body_end(p, block)
}

/// The loop lines (`while`, 311; `until done`, 374) whose bodies hold `line`, innermost
/// first. Each body line's block line is the first line above it less deep (`check_line`
/// keeps it one less).
pub(super) fn loops_around(entries: &[Entry], line: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut depth = entries[line].depth;
    let mut j = line;
    while depth > 0 && j > 0 {
        j -= 1;
        if entries[j].depth < depth {
            depth = entries[j].depth;
            if matches!(entries[j].op, Op::While { .. } | Op::UntilDone {}) {
                out.push(j);
            }
        }
    }
    out
}

/// (374) Whether a step's line counts as done for an `until done` pass: run or done with its
/// goal, if it has one, met now ([`goal_met`]: 405, a `fund <project>` line only once its
/// project is completed, 466, N times with `up to N`; 592, a `research cheapest` line only once nothing it could buy is on sale), or an
/// `if`/`while` decided; not failed or skipped. (561, Matt, #20569) A pad line always is: loading
/// and launching are chores done each time round, not something to reach.
fn pass_done(r: &Rules, g: &GameState, op: &Op, outcome: LineOutcome) -> bool {
    if pads_line(op) {
        return true;
    }
    match outcome {
        LineOutcome::Failed | LineOutcome::Skipped => false,
        LineOutcome::Ran | LineOutcome::Done => goal_met(r, g, op) != Some(false),
        LineOutcome::True | LineOutcome::False | LineOutcome::Jumped => true,
    }
}

/// (374) After a step at `line`: a line not done marks every `until done` around it as
/// unfinished this pass.
pub(super) fn note_pass(r: &Rules, g: &mut GameState, i: usize, line: usize, op: &Op, outcome: LineOutcome) {
    if !pass_done(r, g, op, outcome) {
        mark_unfinished(g, i, line);
    }
}

/// Marks every `until done` around `line` as unfinished this pass.
pub(super) fn mark_unfinished(g: &mut GameState, i: usize, line: usize) {
    let p = &mut g.run.programs[i];
    for u in loops_around(&p.entries, line) {
        if matches!(p.entries[u].op, Op::UntilDone {}) {
            p.unfinished.insert(u as u32);
        }
    }
}

/// (456, Matt) An `if` chain ended at `last` with no branch run: an unmet goal under any of
/// its false branches, `last` the latest of them, marks every `until done` around it, as if
/// the line had run and fallen short. Reads only: no day, no line's outcome or result.
pub(super) fn note_skipped(r: &Rules, g: &mut GameState, i: usize, last: usize) {
    let p = &g.run.programs[i];
    if !loops_around(&p.entries, last).iter().any(|&u| matches!(p.entries[u].op, Op::UntilDone {})) {
        return;
    }
    let depth = p.entries[last].depth;
    // An `if` heads its own chain.
    let head = match p.entries[last].op {
        Op::ElseIf { .. } => chain_head(&p.entries, last).unwrap_or(last),
        _ => last,
    };
    let branches: Vec<usize> = (head..=last)
        .filter(|&j| p.entries[j].depth == depth && matches!(p.entries[j].op, Op::If { .. } | Op::ElseIf { .. }))
        .collect();
    if branches_unmet(r, g, p, &branches) {
        mark_unfinished(g, i, last);
    }
}

/// (458) An edit made mid-pass: each `until done` around the pointer goes round once more where
/// a line above the pointer in its body wasn't done this pass (`undone(block, line)`: new, changed,
/// moved up from below the pointer or under another block line), or the block line itself is new
/// (`undone(block, block)`) with lines already passed. `at`: the pointer's line, or the length past the last; `left`: the loops around the line it was on, which
/// it may be leaving. `ended`: the last branch of an `if` chain the edit ended with no branch run
/// ([`note_skipped`]).
pub(super) fn note_edit(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    undone: &dyn Fn(usize, usize) -> bool,
    left: &[usize],
    at: usize,
    ended: Option<usize>,
) {
    let p = &mut g.run.programs[i];
    let mut around = if at < p.entries.len() { loops_around(&p.entries, at) } else { Vec::new() };
    around.extend(left.iter().filter(|u| !around.contains(u)).copied().collect::<Vec<_>>());
    for &u in &around {
        let passed = u + 1..at.min(body_end(p, u));
        if matches!(p.entries[u].op, Op::UntilDone {})
            && !passed.is_empty()
            && (undone(u, u) || passed.into_iter().any(|j| undone(u, j)))
        {
            p.unfinished.insert(u as u32);
        }
    }
    if let Some(last) = ended.filter(|&l| around.iter().any(|&u| in_body(p, u, l))) {
        note_skipped(r, g, i, last);
    }
}

/// (456) Whether a line under one of these false branches has an unmet goal, leaving out a
/// branch that waiting can't make true ([`can_turn_true`]).
fn branches_unmet(r: &Rules, g: &GameState, p: &Program, branches: &[usize]) -> bool {
    branches.iter().any(|&b| match &p.entries[b].op {
        Op::If { when } | Op::ElseIf { when } => {
            can_turn_true(r, g, when) && goals_unmet(r, g, p, b + 1, body_end(p, b)) == Goals::Unmet
        }
        _ => false,
    })
}

/// (456, Matt) Whether waiting this run can make a false condition true. The run and timeline
/// numbers stand still all run: a condition on them alone never turns; joined to another
/// reading by `and`, it can only where the number's part holds already; by `or`, the other
/// part can.
fn can_turn_true(r: &Rules, g: &GameState, when: &Condition) -> bool {
    let still = |c: &Clause| matches!(c.reading, Reading::RunNumber | Reading::Timeline);
    match &when.rest {
        None => !still(&when.first),
        Some(Joined { join, clause }) => match (still(&when.first), still(clause)) {
            (false, false) => true,
            (true, true) => false,
            (true, false) => *join == Join::Or || clause_holds(r, g, &when.first),
            (false, true) => *join == Join::Or || clause_holds(r, g, clause),
        },
    }
}

/// What reading a skipped body's goals found ([`goals_unmet`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Goals {
    /// None unmet, to the end.
    Met,
    Unmet,
    /// None unmet before a `continue` or `break` that would leave the body.
    Jump,
}

/// (456) Whether a skipped line of `p` in `from..to` (a body, or part of one) has an unmet
/// goal ([`goal_met`]). Locked lines count neither way, a locked block with its body. A
/// nested `if` chain is read as the pass would meet it now: its true branch or its `else`,
/// else every false branch; a `while` that holds and an `until done` by their bodies, a false
/// `while` neither way. (463) A `continue` or `break` the pass would meet ends the reading of its
/// loop's body: what it would skip counts neither way.
fn goals_unmet(r: &Rules, g: &GameState, p: &Program, from: usize, to: usize) -> Goals {
    let mut j = from;
    while j < to {
        let e = &p.entries[j];
        let end = body_end(p, j);
        let unmet = match &e.op {
            Op::If { .. } => {
                let (goals, past) = chain_unmet(r, g, p, j);
                j = past;
                if goals != Goals::Met {
                    return goals;
                }
                continue;
            }
            Op::Continue {} | Op::Break {} if locked(r, g, e).is_none() => return Goals::Jump,
            Op::While { when } => {
                locked(r, g, e).is_none() && holds(r, g, when) && goals_unmet(r, g, p, j + 1, end) == Goals::Unmet
            }
            Op::UntilDone {} => locked(r, g, e).is_none() && goals_unmet(r, g, p, j + 1, end) == Goals::Unmet,
            _ => goal_met(r, g, &resolved(r, g, e)) == Some(false) && locked(r, g, e).is_none(),
        };
        if unmet {
            return Goals::Unmet;
        }
        j = end;
    }
    Goals::Met
}

/// (456) [`goals_unmet`] for the skipped `if` chain at `head`, and the line after the chain. A
/// locked branch takes the rest of the chain with it, as when the pointer meets it
/// ([`jump_chain`]).
fn chain_unmet(r: &Rules, g: &GameState, p: &Program, head: usize) -> (Goals, usize) {
    let depth = p.entries[head].depth;
    let mut chain = vec![head];
    let mut past = body_end(p, head);
    while p.entries.get(past).is_some_and(|e| e.depth == depth && matches!(e.op, Op::Else {} | Op::ElseIf { .. })) {
        chain.push(past);
        past = body_end(p, past);
    }
    let mut missed = Vec::new();
    for b in chain {
        let e = &p.entries[b];
        if locked(r, g, e).is_some() {
            break;
        }
        let runs = match &e.op {
            Op::If { when } | Op::ElseIf { when } => holds(r, g, when),
            _ => true,
        };
        if runs {
            return (goals_unmet(r, g, p, b + 1, body_end(p, b)), past);
        }
        missed.push(b);
    }
    (if branches_unmet(r, g, p, &missed) { Goals::Unmet } else { Goals::Met }, past)
}

/// Where the pointer lands moving from `from` to `to` (311): with `checked` (a step was
/// taken at `from`), each `while` around `from`, outermost first, is checked again and the
/// first false one sends the pointer past its body; then a move that leaves the body of a
/// loop still around it, innermost first: a `while` (its condition held) goes back to that
/// body's first line, noted as looping in the day's tally; an `until done` (374) goes back
/// likewise when its pass had a line not done, else it ends and the move goes on to the
/// next loop out. A free move (no step) that would go round is checked too, so a body of
/// free lines still ends when its `while` turns false.
pub(super) fn land(r: &Rules, g: &mut GameState, i: usize, from: usize, to: usize, checked: bool) -> usize {
    let around = loops_around(&g.run.programs[i].entries, from);
    land_from(r, g, i, around, to, checked)
}

/// [`land`], from a line with the loops `around` it, innermost first (458: an edit may have
/// deleted the line itself, and the whole body with it: an empty `while` waits on its own line,
/// an empty `until done` is done).
pub(super) fn land_from(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    mut around: Vec<usize>,
    to: usize,
    checked: bool,
) -> usize {
    let p = &g.run.programs[i];
    let mut to = to;
    if checked || around.iter().any(|&w| !in_body(p, w, to)) {
        let mut when = |w: usize| match &g.run.programs[i].entries[w].op {
            Op::While { when } => {
                let when = when.clone();
                check(r, g, i, w, &when)
            }
            _ => true,
        };
        if let Some(k) = (0..around.len()).rev().find(|&k| !when(around[k])) {
            to = past_body(&g.run.programs[i], around[k]);
            g.run.programs[i].results.pass(around[k], LineOutcome::False);
            // Display (322): a `while` checked again has an outcome today, true once it held.
            g.run.today.lines.entry(i as u32).or_default().entry(around[k] as u32).or_insert(LineOutcome::False);
            // The loops inside the one left are left with it.
            for w in around.drain(..k) {
                note_left(g, i, w);
            }
            around.remove(0);
        }
    }
    // Bodies nest: once `to` is in one, it is in every one around it.
    for w in around {
        if in_body(&g.run.programs[i], w, to) {
            break;
        }
        let empty = body_end(&g.run.programs[i], w) == w + 1;
        if matches!(g.run.programs[i].entries[w].op, Op::UntilDone {})
            && (!g.run.programs[i].unfinished.remove(&(w as u32)) || empty)
        {
            // 374: every line done this pass: the block ends, the move goes on.
            g.run.programs[i].results.pass(w, LineOutcome::Done);
            g.run.today.lines.entry(i as u32).or_default().insert(w as u32, LineOutcome::Done);
            continue;
        }
        to = if empty { w } else { w + 1 };
        g.run.today.steps.entry(i as u32).or_default().looped = Some(w as u32);
        g.run.today.lines.entry(i as u32).or_default().insert(w as u32, LineOutcome::True);
        g.run.programs[i].results.pass(w, LineOutcome::True);
        break;
    }
    to
}

/// (468) An `until done` the pointer leaves with its pass unfinished (a `break`, a `while` around
/// it turning false), for its row's hover: `False`. A `while` keeps its last check.
fn note_left(g: &mut GameState, i: usize, w: usize) {
    let p = &mut g.run.programs[i];
    if matches!(p.entries[w].op, Op::UntilDone {}) {
        p.results.pass(w, LineOutcome::False);
    }
}

/// Jumps the body of program `i`'s block line at `line` (a false `if` or `while`, a
/// passed `else`, a locked block): marks its lines [`LineOutcome::Jumped`] (one that
/// ran earlier today keeps that outcome; notes and unparsed lines never have one) and
/// returns the line after it. `how`: why, for their reason.
pub(super) fn jump_body(g: &mut GameState, i: usize, line: usize, how: How) -> usize {
    let end = body_end(&g.run.programs[i], line);
    jump_lines(g, i, line + 1..end, Jump { by: line as u32, how });
    g.run.programs[i].wrap(end)
}

/// Marks program `i`'s `lines` [`LineOutcome::Jumped`], as [`jump_body`] says.
fn jump_lines(g: &mut GameState, i: usize, lines: std::ops::Range<usize>, jump: Jump) {
    for l in lines {
        if g.run.programs[i].entries[l].op.is_text() {
            continue;
        }
        g.run.today.lines.entry(i as u32).or_default().entry(l as u32).or_insert(LineOutcome::Jumped);
        g.run.programs[i].results.pass_over(l, jump.clone());
    }
}

/// (463) Where a `continue` or (`leave`) a `break` at `line` sends the pointer, the lines it
/// passes over jumped. The loop it acts on is the innermost around it. `continue` goes round it
/// as the end of its body does ([`land_from`]: every `while` around is checked, outermost
/// first), an `until done` as if its pass had a line not done; with no loop, to the top, as the wrap.
/// `break` ends it: the line after its body, and the move goes on through the loops around that.
pub(super) fn jump_loop(r: &Rules, g: &mut GameState, i: usize, line: usize, leave: bool) -> usize {
    let p = &g.run.programs[i];
    let n = p.entries.len();
    let jump = Jump { by: line as u32, how: How::Loop };
    let mut around = loops_around(&p.entries, line);
    let Some(&w) = around.first() else {
        jump_lines(g, i, line + 1..n, jump);
        return g.run.programs[i].top();
    };
    let end = body_end(p, w);
    let until = matches!(p.entries[w].op, Op::UntilDone {});
    jump_lines(g, i, line + 1..end, jump);
    let unfinished = &mut g.run.programs[i].unfinished;
    if leave {
        unfinished.remove(&(w as u32));
        note_left(g, i, w);
        around.remove(0);
    } else if until {
        unfinished.insert(w as u32);
    }
    let past = g.run.programs[i].wrap(end);
    land_from(r, g, i, around, past, false)
}

/// Whether program `i`'s line `line` is the `else` of an `if` at `depth`.
fn is_else(g: &GameState, i: usize, line: usize, depth: u8) -> bool {
    g.run.programs[i].entries.get(line).is_some_and(|e| matches!(e.op, Op::Else {}) && e.depth == depth)
}

/// (438) Whether program `i`'s line `line` is an `else if` of an `if` at `depth`.
fn is_else_if(g: &GameState, i: usize, line: usize, depth: u8) -> bool {
    g.run.programs[i].entries.get(line).is_some_and(|e| matches!(e.op, Op::ElseIf { .. }) && e.depth == depth)
}

/// (438) Jumps the body of program `i`'s `if` or `else if` at `line` and every branch of
/// its chain after it (each `else if` and the `else` at `depth`, with their bodies): a
/// locked branch takes the rest of its chain with it. Returns the line after the chain.
pub(super) fn jump_chain(g: &mut GameState, i: usize, line: usize, depth: u8, lock: String) -> usize {
    let n = g.run.programs[i].entries.len();
    // Every one of them is passed over for the branch that is locked.
    let jump = Jump { by: line as u32, how: How::Locked(lock) };
    let body = |g: &mut GameState, at: usize| {
        let end = body_end(&g.run.programs[i], at);
        jump_lines(g, i, at + 1..end, jump.clone());
        g.run.programs[i].wrap(end)
    };
    let mut past = body(g, line);
    // `past` wraps to the top at the program's end, where no chain line stands.
    while past > line && past < n && (is_else(g, i, past, depth) || is_else_if(g, i, past, depth)) {
        past = body(g, past);
    }
    past
}

/// (438) Where a false `if` or `else if` at `line` sends the pointer, its body jumped: onto
/// the chain's next `else if` (to be checked: `else_if`, the second value), into its
/// `else`'s body, or past the body when the chain ends there (456: no branch ran, so the
/// goals under them all are read, [`note_skipped`]).
fn false_branch(r: &Rules, g: &mut GameState, i: usize, line: usize, depth: u8) -> (usize, Option<u32>) {
    let past = jump_body(g, i, line, How::False);
    if is_else(g, i, past, depth) {
        (g.run.programs[i].wrap(past + 1), None)
    } else if is_else_if(g, i, past, depth) {
        (past, Some(past as u32))
    } else {
        note_skipped(r, g, i, line);
        (past, None)
    }
}

/// Checks a block line, once whatever the processors: its outcome, where the pointer goes and
/// (438) the `else if` a false branch sends it to; `None` for a line that opens no block.
pub(super) fn check_block(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    (line, depth): (usize, u8),
    op: &Op,
) -> Option<(LineOutcome, usize, Option<u32>)> {
    let next = g.run.programs[i].wrap(line + 1);
    match op {
        Op::If { when } | Op::ElseIf { when } => Some(if check(r, g, i, line, when) {
            (LineOutcome::True, next, None)
        } else {
            let (to, else_if) = false_branch(r, g, i, line, depth);
            (LineOutcome::False, to, else_if)
        }),
        // 311: true, into the body (an empty one: the pointer stays, a wait); false, past it.
        Op::While { when } => Some(if !check(r, g, i, line, when) {
            (LineOutcome::False, jump_body(g, i, line, How::False), None)
        } else if body_end(&g.run.programs[i], line) == line + 1 {
            // A wait is a loop too: the light's hover says so.
            g.run.today.steps.entry(i as u32).or_default().looped = Some(line as u32);
            (LineOutcome::True, line, None)
        } else {
            (LineOutcome::True, next, None)
        }),
        // 374: into its body, a fresh pass (an empty body: done at once, past it).
        Op::UntilDone {} => {
            g.run.programs[i].unfinished.remove(&(line as u32));
            Some((LineOutcome::Ran, next, None))
        }
        _ => None,
    }
}
