//! `hh-sim checkpoints vs`: a player's game from a checkpoint beside the skilled player's from the
//! same state, as series of what the project was paid and what was earned.

use super::*;

/// A point of a side's series: days since the checkpoint, what the project has been paid,
/// credits earned since the checkpoint.
#[derive(Debug, Clone, Default)]
struct Sample {
    days: u64,
    run: u32,
    day: u64,
    paid: BTreeMap<String, i64>,
    earned: i64,
    done: bool,
}

/// A side's series from its record lines (in order) from `from` on.
fn series(lines: &[Line], from: u64, project: &str, costs: &BTreeMap<String, i64>) -> Vec<Sample> {
    let (mut banked, mut base, mut done, mut out) = (0i64, None::<i64>, false, Vec::new());
    for l in lines {
        match l {
            Line::RunEnd { tick, earned, .. } if *tick >= from && base.is_some() => banked += earned,
            Line::Event { tick, event, .. }
                if *tick >= from && event.strip_prefix("project_done:") == Some(project) =>
            {
                done = true
            }
            Line::Snapshot { tick, run, day, earned, funding, .. } if *tick >= from => {
                let b = *base.get_or_insert(*earned);
                let paid = if done { costs.clone() } else { funding.get(project).cloned().unwrap_or_default() };
                out.push(Sample { days: tick - from, run: *run, day: *day, paid, earned: banked + earned - b, done });
            }
            _ => {}
        }
    }
    out
}

/// The sim player's watch: its play record's lines.
struct Sampler<'a> {
    ms: &'a Milestones,
    rec: Recorder,
    lines: Vec<Line>,
    /// `--dump`: the sim side's play as JSON lines, in order: its record lines, each
    /// action it applied (`kind: action`) and its note whenever that changed (`kind: note`).
    dump: Option<Vec<String>>,
    note: String,
}

impl Sampler<'_> {
    fn keep(&mut self, new: Vec<Line>) {
        if let Some(d) = &mut self.dump {
            d.extend(new.iter().map(|l| serde_json::to_string(l).expect("a record line serializes")));
        }
        self.lines.extend(new);
    }
}

impl Watch for Sampler<'_> {
    fn acted(&mut self, p: &mut Player, agent: &dyn agents::Agent) {
        if let Some(d) = &mut self.dump {
            let note = agent.note();
            if note != self.note {
                let g = p.state();
                d.push(serde_json::json!({ "kind": "note", "tick": g.tick, "run": g.career.run_number, "day": g.run.day, "note": note }).to_string());
                self.note = note;
            }
        }
    }
    fn looked(&mut self, s: &Session, applied: u32) {
        if let Some(d) = &mut self.dump {
            let acts = s.actions();
            for a in &acts[acts.len().saturating_sub(applied as usize)..] {
                d.push(serde_json::json!({ "kind": "action", "run": s.state.career.run_number, "day": s.state.run.day, "action": a }).to_string());
            }
        }
        if applied > 0 {
            let new = self.rec.observe(self.ms, &s.rules, &s.state, false);
            self.keep(new);
        }
    }
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        self.rec.before(&s.state);
        s.advance(1);
        let new = self.rec.observe(self.ms, &s.rules, &s.state, true);
        self.keep(new);
        Ok(())
    }
    fn done(&self, _s: &Session) -> bool {
        false
    }
}

/// A play log's header facts and record lines.
struct HumanLog {
    career: String,
    rules_revision: u64,
    checkpoint: Option<serde_json::Value>,
    /// The header's `human_from_tick`.
    human_from: Option<u64>,
    lines: Vec<Line>,
    last_tick: u64,
}

fn human_log(path: &str) -> Result<HumanLog, Fail> {
    let text = read(path)?;
    let mut h = HumanLog {
        career: String::new(),
        rules_revision: 0,
        checkpoint: None,
        human_from: None,
        lines: Vec::new(),
        last_tick: 0,
    };
    let mut ids = BTreeSet::new();
    for (n, raw) in text.lines().enumerate().filter(|x| !x.1.trim().is_empty()) {
        let v: serde_json::Value =
            serde_json::from_str(raw).map_err(|e| Fail::Usage(format!("{path}:{}: {e}", n + 1)))?;
        // A line sent twice (the page's retry) counts once.
        if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
            if !ids.insert(id.to_string()) {
                continue;
            }
        }
        if v.get("kind").and_then(|k| k.as_str()) == Some("header") {
            h.career = v.get("career").and_then(|x| x.as_str()).unwrap_or("").to_string();
            h.rules_revision = v.get("rules_revision").and_then(|x| x.as_u64()).unwrap_or(0);
            h.checkpoint = v.get("checkpoint").filter(|x| !x.is_null()).cloned();
            h.human_from = v.get("human_from_tick").and_then(|x| x.as_u64());
            continue;
        }
        h.last_tick = h.last_tick.max(v.get("tick").and_then(|x| x.as_u64()).unwrap_or(0));
        if let Ok(l) = serde_json::from_value::<Line>(v) {
            h.lines.push(l);
        }
    }
    if h.career.is_empty() {
        return Err(Fail::Usage(format!("{path}: no header line: not a play log")));
    }
    Ok(h)
}

pub(super) fn vs(args: &[String]) -> Result<String, Fail> {
    let (mut id, mut log, mut days, mut every, mut project, mut dir, mut agent, mut dump) = (
        None::<String>,
        None::<String>,
        None::<u64>,
        10u64,
        None::<String>,
        DIR.to_string(),
        None::<String>,
        None::<String>,
    );
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        match a.as_str() {
            "--days" => days = Some(val()?.parse().map_err(|_| Fail::Usage("bad --days".into()))?),
            "--every" => {
                every = val()?.parse().ok().filter(|d| *d > 0).ok_or_else(|| Fail::Usage("bad --every".into()))?
            }
            "--project" => project = Some(val()?),
            "--dir" => dir = val()?,
            "--agent" => agent = Some(val()?),
            "--dump" => dump = Some(val()?),
            f if f.starts_with("--") => return usage(format!("checkpoints vs: unknown option {f:?}")),
            f if id.is_none() => id = Some(f.to_string()),
            f if log.is_none() => log = Some(f.to_string()),
            f => return usage(format!("checkpoints vs: one log at a time (also given {f:?})")),
        }
    }
    let Some(id) = id else { return usage("checkpoints vs: give a checkpoint id") };
    let cp = load(&dir, &id)?;
    let ms = crate::load_milestones(MILESTONES)?;
    let state = GameState::from_json(&cp.state).map_err(|e| {
        Fail::Check(format!("{id}: made on rules revision {}, and this build ({RULES_REVISION}) can't load it: {e}\nregenerate: hh-sim checkpoints make", cp.rules_revision))
    })?;
    let project = project
        .or_else(|| {
            cp.overrides.iter().find_map(|c| {
                if let Cheat::ProjectCosts { project, .. } = c {
                    Some(project.clone())
                } else {
                    None
                }
            })
        })
        .unwrap_or_else(|| crate::agents::author::CAPSTONES[0].0.to_string());
    let Some(p) = content().project(&project) else {
        return usage(format!("checkpoints vs: unknown project {project:?}"));
    };
    // The project priced by the rules the side plays: the checkpoint's own config.
    let mut s = Session::resume(state).map_err(Fail::Check)?;
    let costs: BTreeMap<String, i64> =
        projects::costs(&s.rules, &s.state, p).iter().map(|(k, v)| (k.clone(), v.floor_int())).collect();
    let human = log.as_deref().map(human_log).transpose()?;
    let span = days.or(human.as_ref().map(|h| h.last_tick.saturating_sub(cp.tick))).unwrap_or(500).max(1);

    // The skilled player, the generalist (221), unless `--agent` names another.
    let player = agent.unwrap_or_else(crate::vs::skilled_player);
    let mut a = agents::build(agents::named(&player).1, cp.seed).map_err(Fail::Usage)?;
    let (rec, lines) = Recorder::new(&ms, &s.rules, &s.state, true);
    let mut w =
        Sampler { ms: &ms, rec, lines: Vec::new(), dump: dump.as_ref().map(|_| Vec::new()), note: String::new() };
    w.keep(lines);
    let first = w.rec.observe(&ms, &s.rules, &s.state, false);
    w.keep(first);
    drive(&mut s, a.as_mut(), span, &mut w).map_err(Fail::Check)?;
    if let (Some(path), Some(d)) = (&dump, &w.dump) {
        std::fs::write(path, d.join("\n") + "\n").map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
    }
    let sim = series(&w.lines, cp.tick, &project, &costs);

    let mut t = format!(
        "checkpoint {id} ({}): seed {}, run {} day {}, made on rules revision {}{}\n",
        cp.name,
        cp.seed,
        cp.run,
        cp.day,
        cp.rules_revision,
        if cp.rules_revision != RULES_REVISION {
            format!(" (STALE: this engine plays {RULES_REVISION})")
        } else {
            String::new()
        },
    );
    for c in &cp.overrides {
        let _ = writeln!(t, "override: {}", serde_json::to_string(c).expect("a cheat serializes"));
    }
    let cost_line: Vec<String> = costs.iter().map(|(k, v)| format!("{k} {v}")).collect();
    let _ = writeln!(t, "{}: costs {}", p.name, cost_line.join(", "));
    let _ = writeln!(t, "player: {player}, {span} days on from the checkpoint");
    let mut human_series = None;
    if let (Some(h), Some(path)) = (&human, &log) {
        let named = h.checkpoint.as_ref().and_then(|c| c.get("id")).and_then(|x| x.as_str());
        let made = h.checkpoint.as_ref().and_then(|c| c.get("rules_revision")).and_then(|x| x.as_u64());
        let _ = writeln!(
            t,
            "human: {path} (career {}), rules revision {}, from checkpoint {} made on revision {}",
            h.career,
            h.rules_revision,
            named.unwrap_or("NONE NAMED"),
            made.map_or("?".to_string(), |r| r.to_string()),
        );
        if named != Some(id.as_str()) {
            let _ = writeln!(t, "warning: the log does not name checkpoint {id}: the two sides may not share a start");
        }
        if made.is_some_and(|r| r != u64::from(cp.rules_revision)) || h.rules_revision != u64::from(RULES_REVISION) {
            let _ = writeln!(t, "warning: the log, the checkpoint file and this engine are not all on one rules revision: the skilled side plays today's rules from today's file");
        }
        if let Some(from) = h.human_from.filter(|f| *f != cp.tick) {
            let _ = writeln!(t, "warning: the log's human play starts at tick {from}, not the checkpoint's {}: the days between were the live autoplayer's, counted here as the human's", cp.tick);
        }
        let sr = series(&h.lines, cp.tick, &project, &costs);
        if sr.is_empty() {
            let _ = writeln!(t, "warning: the log has no record snapshots from tick {} on", cp.tick);
        }
        human_series = Some(sr);
    }
    let res: Vec<&String> = costs.keys().collect();
    let at = |sr: &[Sample], d: u64| sr.iter().rev().find(|x| x.days <= d).cloned();
    let cells = |x: Option<Sample>| -> String {
        match x {
            None => res.iter().map(|_| "- | ").collect::<String>() + "- | -",
            Some(x) => {
                let paid: String = res.iter().map(|r| format!("{} | ", x.paid.get(*r).copied().unwrap_or(0))).collect();
                format!("{paid}{} | {}/{}{}", x.earned, x.run, x.day, if x.done { " done" } else { "" })
            }
        }
    };
    let head: String = res.iter().map(|r| format!("{r} | ")).collect();
    let sides = if human_series.is_some() { vec!["human", "skilled"] } else { vec!["skilled"] };
    let _ = write!(t, "\n| days |");
    for side in &sides {
        let _ = write!(t, " {side}: {head}earned | run/day |");
    }
    let _ = write!(t, "\n|---|");
    for _ in &sides {
        let _ = write!(t, "{}---|---|", "---|".repeat(res.len()));
    }
    t.push('\n');
    let mut d = 0;
    loop {
        let _ = write!(t, "| {d} |");
        if let Some(h) = &human_series {
            let _ = write!(t, " {} |", cells(at(h, d)));
        }
        let _ = writeln!(t, " {} |", cells(at(&sim, d)));
        if d >= span {
            break;
        }
        d = (d + every).min(span);
    }
    let _ = writeln!(t, "\nPaid: toward the project's next completion, whole units. Earned: credits earned since the checkpoint. Each row is a side's last record snapshot at or before that day (snapshots come about every {} run days).", crate::playrecord::SNAPSHOT_DAYS);
    let filled = |name: &str, sr: &[Sample], t: &mut String| {
        if let Some(x) = sr.last() {
            let parts: Vec<String> = costs
                .iter()
                .map(|(k, c)| {
                    format!("{k} {:.0}%", 100.0 * x.paid.get(k).copied().unwrap_or(0) as f64 / (*c).max(1) as f64)
                })
                .collect();
            let _ = writeln!(t, "{name} after {} days: {}; {} credits earned", x.days, parts.join(", "), x.earned);
        }
    };
    if let Some(h) = &human_series {
        filled("human", h, &mut t);
    }
    filled("skilled", &sim, &mut t);
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A side's series: paid from the snapshots' `funding`, credits earned since the first
    /// snapshot across a retirement, the project's costs once it is done.
    #[test]
    fn a_series_reads_funding_and_earnings_from_the_checkpoint_on() {
        let snap = |tick: u64, run: u32, day: u64, earned: i64, paid: i64| Line::Snapshot {
            tick,
            run,
            day,
            resources: BTreeMap::new(),
            buildings: BTreeMap::new(),
            ranks: BTreeMap::new(),
            boredom: 0,
            earned,
            funding: if paid > 0 {
                BTreeMap::from([("p".to_string(), BTreeMap::from([("credits".to_string(), paid)]))])
            } else {
                BTreeMap::new()
            },
        };
        let hit = |tick: u64, event: &str| Line::Event { tick, run: 3, day: 0, event: event.into() };
        let lines = vec![
            snap(90, 3, 90, 999, 5), // before the checkpoint: not read
            snap(100, 3, 100, 40, 0),
            snap(110, 3, 110, 70, 12),
            Line::RunEnd { tick: 115, run: 3, day: 115, earned: 80, per_day: 0.0, reason: None, summary: None },
            snap(116, 4, 0, 0, 12),
            snap(126, 4, 10, 25, 30),
            hit(130, "project_done:p"),
            snap(136, 4, 20, 50, 0),
        ];
        let costs = BTreeMap::from([("credits".to_string(), 100)]);
        let s = series(&lines, 100, "p", &costs);
        let got: Vec<(u64, i64, i64)> =
            s.iter().map(|x| (x.days, x.paid.get("credits").copied().unwrap_or(0), x.earned)).collect();
        assert_eq!(got, vec![(0, 0, 0), (10, 12, 30), (16, 12, 40), (26, 30, 65), (36, 100, 90)]);
        assert!(s.last().unwrap().done);
    }
}
