//! A program's lines (`Entry`, `Op` and what an `if` reads) and the program tab that
//! runs them (docs/rules/programs.md). Re-exported from `state`.

use super::*;

/// A program slot's player-facing name: its letter, A for the first (past Z,
/// its 1-based number).
pub fn slot_letter(i: u32) -> String {
    match ('A' as u32).checked_add(i).and_then(char::from_u32) {
        Some(c) if c.is_ascii_uppercase() => c.to_string(),
        _ => (i + 1).to_string(),
    }
}

/// The program tab an `act` line names: a letter's (0-based), or (442) `this`, the tab the
/// line is running in, read when it runs and never rewritten to a letter. JSON: `1` or
/// `"this"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    At(u32),
    This,
}

impl Tab {
    /// The tab meant by a line running in tab `running`.
    pub fn at(self, running: u32) -> u32 {
        match self {
            Tab::At(t) => t,
            Tab::This => running,
        }
    }

    /// As a line writes it: its letter, or `this`.
    pub fn text(self) -> String {
        match self {
            Tab::At(t) => slot_letter(t),
            Tab::This => THIS_TAB.to_string(),
        }
    }
}

/// [`Tab::This`] as text and JSON write it.
pub const THIS_TAB: &str = "this";

impl Serialize for Tab {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Tab::At(t) => s.serialize_u32(*t),
            Tab::This => s.serialize_str(THIS_TAB),
        }
    }
}

impl<'de> Deserialize<'de> for Tab {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Tab, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Stored {
            At(u32),
            Word(String),
        }
        match Stored::deserialize(d)? {
            Stored::At(t) => Ok(Tab::At(t)),
            Stored::Word(w) if w == THIS_TAB => Ok(Tab::This),
            Stored::Word(w) => Err(serde::de::Error::custom(format!("{w:?} is no program tab"))),
        }
    }
}

/// One line of a program: an instruction, and its `depth`: 0 at the top level, one more
/// than its block's line in the body of an `if`, `else` or `while` (311: blocks nest).
/// JSON: `{"op": "command", "command": "idle", "count": 1}`, with `"depth": 2` for a line
/// two blocks deep. A line saved before 311 with `"indented": true` reads as depth 1.
///
/// A saved line this build can't read (293: a removed verb, `pause` or `resume`) loads as
/// an `unparsed` line holding its words, so the rest of its program and the library still
/// load ([`Entry`]'s `Deserialize`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    #[serde(flatten)]
    pub op: Op,
    #[serde(default, skip_serializing_if = "is_default")]
    pub depth: u8,
    /// (328) The program variable standing for the line's own number, read when the line
    /// runs: a command's repeat count, `build`'s `up to`, a verb's amount
    /// (docs/rules/programs-variables.md). Absent for a line with no variable there (a
    /// condition's variables sit in its clauses).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub var: Option<String>,
}

/// The form an `Entry` is stored in; [`Entry`]'s `Deserialize` falls back from it.
#[derive(Deserialize)]
struct StoredEntry {
    #[serde(flatten)]
    op: Op,
    #[serde(default)]
    depth: u8,
    #[serde(default)]
    var: Option<String>,
    /// Before 311: a body line (depth 1).
    #[serde(default)]
    indented: bool,
}

/// A stored line's depth: its `depth`, or 1 for a line saved before 311 as `indented`.
fn stored_depth(depth: u8, indented: bool) -> u8 {
    if indented {
        depth.max(1)
    } else {
        depth
    }
}

/// (393) A pad verb's line as saved before 393 (`{"op":"act","verb":"load_pads"}`, or
/// `launch_pads`, an optional good as its target) reads as its command's line on the same
/// good, count 1. The verbs themselves are gone (398); no content pad command: none.
fn legacy_pad_line(v: &serde_json::Value) -> Option<Entry> {
    let o = v.as_object()?;
    if o.get("op")?.as_str()? != "act" {
        return None;
    }
    let launch = match o.get("verb")?.as_str()? {
        "launch_pads" => true,
        "load_pads" => false,
        _ => return None,
    };
    let command = crate::content::content().pad_command(launch)?.id.clone();
    let text = |k: &str| o.get(k).and_then(|x| x.as_str()).map(str::to_string);
    let depth = o.get("depth").and_then(|x| x.as_u64()).map_or(0, |d| d.min(u8::MAX as u64) as u8);
    let indented = o.get("indented").and_then(|x| x.as_bool()).unwrap_or(false);
    Some(Entry {
        op: Op::command(command, text("target").as_deref(), 1),
        depth: stored_depth(depth, indented),
        var: text("var"),
    })
}

/// (431) A reading removed from the game, as a saved line holds it (`kind`) and as it was
/// written: a line that uses one is kept as a line that doesn't read ([`removed_reading_line`]).
const REMOVED_READINGS: [(&str, &str); 1] = [("days_since_purchase", "days since a purchase")];

/// (431) A saved `if`, `else if`, `while` or `SET` line that reads a removed reading (Days since a
/// purchase): kept as an unparsed line holding its words, as any line this build can't read
/// is, so the rest of its program and the library still load. No conversion (Matt).
fn removed_reading_line(v: &serde_json::Value) -> Option<Entry> {
    use serde_json::Value;
    /// Stands in for the removed reading while the rest of the line is read and written.
    const MARK: &str = "REMOVED_READING_431";
    fn swap(v: &mut Value, found: &mut Option<&'static str>) {
        match v {
            Value::Object(o) => {
                let removed = o
                    .get("kind")
                    .and_then(|k| k.as_str())
                    .and_then(|k| REMOVED_READINGS.iter().find(|(id, _)| *id == k));
                if let Some((_, words)) = removed {
                    *found = Some(words);
                    *v = serde_json::json!({"kind": "variable", "name": MARK});
                    return;
                }
                o.values_mut().for_each(|x| swap(x, found));
            }
            Value::Array(a) => a.iter_mut().for_each(|x| swap(x, found)),
            _ => {}
        }
    }
    let op = v.as_object()?.get("op")?.as_str()?;
    if !matches!(op, "if" | "else_if" | "while" | "set") {
        return None;
    }
    let (mut stood, mut found) = (v.clone(), None);
    swap(&mut stood, &mut found);
    let words = found?;
    let e = serde_json::from_value::<StoredEntry>(stood).ok()?;
    let text = crate::program_text::op_text(&e.op).replace(MARK, words);
    Some(Entry { op: Op::Unparsed { text }, depth: stored_depth(e.depth, e.indented), var: None })
}

/// A line kept as text for its removed reading.
fn removed(e: &Entry) -> bool {
    matches!(&e.op, Op::Unparsed { text } if REMOVED_READINGS.iter().any(|(_, words)| text.contains(words)))
}

/// (431) An action's list of lines, read: when one of
/// its lines read a removed reading and is kept as text, the lines that sat in its block are
/// kept as text too (`programs::settle`), so no body runs without its condition. Any other
/// list is read as it is.
pub fn settled<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Entry>, D::Error> {
    let mut entries = Vec::<Entry>::deserialize(d)?;
    if entries.iter().any(removed) {
        crate::modules::programs::settle(&mut entries);
    }
    Ok(entries)
}

/// (463) A list of lines in saved state (a tab's, a cleared one's, a Library program's), read:
/// a line that can't stand where it is (a `break` with no loop around it), or inline lines
/// that don't read, is kept as text with its error, so the program loads whole and can still
/// be edited. So is the block a removed reading lost
/// ([`settled`]). Any other list is read as it is. An action's misplaced lines are not kept:
/// `check_entries` refuses them.
pub fn stored<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Entry>, D::Error> {
    let mut entries = Vec::<Entry>::deserialize(d)?;
    for e in &mut entries {
        let unread = matches!(&e.op, Op::Act { verb: Verb::LoadInline, target: Some(t), .. } if crate::program_text::inline_lines(t).is_err());
        if unread {
            *e = Entry { op: Op::Unparsed { text: crate::program_text::entry_text(e) }, depth: e.depth, var: None };
        }
    }
    if entries.iter().any(removed) || crate::modules::programs::misplaced(&entries) {
        crate::modules::programs::settle(&mut entries);
    }
    Ok(entries)
}

impl<'de> Deserialize<'de> for Entry {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Entry, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        if let Some(e) = legacy_pad_line(&v) {
            return Ok(e);
        }
        if let Some(e) = removed_reading_line(&v) {
            return Ok(e);
        }
        let first = match serde_json::from_value::<StoredEntry>(v.clone()) {
            Ok(e) => {
                let op = e.op.unlegacy();
                // 452: a `fund` line that now reads `research` has no number for a variable.
                let var = e.var.filter(|_| !matches!(op, Op::Act { verb: Verb::Research, .. }));
                return Ok(Entry { op, depth: stored_depth(e.depth, e.indented), var });
            }
            Err(e) => e,
        };
        // Only a verb line whose verb is gone (293: `pause`, `resume`) falls back to its
        // words, kept as text (programs-text.md shows it red with the reason); any other
        // line that doesn't read is refused as before (a misspelled key, no `op`).
        let o = match v.as_object() {
            Some(o)
                if o.get("op").and_then(|x| x.as_str()) == Some("act")
                    && o.get("verb").is_some_and(|x| serde_json::from_value::<Verb>(x.clone()).is_err()) =>
            {
                o
            }
            _ => return Err(serde::de::Error::custom(first)),
        };
        let word = |k: &str| o.get(k).and_then(|x| x.as_str()).map(str::to_string);
        let mut words: Vec<String> = Vec::new();
        for k in ["verb", "target"] {
            if let Some(w) = word(k) {
                words.push(w.replace('_', " "));
            }
        }
        match o.get("amount") {
            Some(serde_json::Value::String(s)) => words.push(s.clone()),
            Some(serde_json::Value::Object(n)) => {
                if let Some(n) = n.get("n") {
                    words.push(n.to_string());
                }
            }
            _ => {}
        }
        // Its own words: a verb, a target and an amount, as short as the line was.
        let text = words.join(" ");
        let indented = o.get("indented").and_then(|x| x.as_bool()).unwrap_or(false);
        let depth = o.get("depth").and_then(|x| x.as_u64()).map_or(0, |d| d.min(u8::MAX as u64) as u8);
        Ok(Entry { op: Op::Unparsed { text }, depth: stored_depth(depth, indented), var: None })
    }
}

impl Entry {
    /// A top-level line.
    pub fn new(op: Op) -> Entry {
        Entry { op, depth: 0, var: None }
    }

    /// A line at `depth` (no variable for its number).
    pub fn at(op: Op, depth: u8) -> Entry {
        Entry { op, depth, var: None }
    }

    /// (328) Every program variable the line names: its number's, its clauses' (either
    /// side) and a `SET` line's own.
    pub fn variables(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self.var.iter().map(String::as_str).collect();
        match &self.op {
            Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
                for c in std::iter::once(&when.first).chain(when.rest.as_ref().map(|j| &j.clause)) {
                    if let Reading::Variable { name } = &c.reading {
                        out.push(name);
                    }
                    if let Some(v) = &c.var {
                        out.push(v);
                    }
                    if let Some(v) = &c.modulo_var {
                        out.push(v);
                    }
                }
            }
            Op::Set { var, value } => {
                out.push(var);
                if let SetValue::Reading(Reading::Variable { name }) = value {
                    out.push(name);
                }
            }
            _ => {}
        }
        out
    }

    /// A top-level command line run `count` times before moving on (a grouped row's id,
    /// `buy_ice`, as its group and target: [`crate::content::legacy_command`]).
    pub fn command(command: &str, count: u32) -> Entry {
        Entry::new(Op::command(command, None, count).unlegacy())
    }

    /// (351) A top-level line of a grouped command on a target (`buy` on `ice`).
    pub fn targeted(command: &str, target: &str, count: u32) -> Entry {
        Entry::new(Op::command(command, Some(target), count))
    }

    /// The same instruction one block deeper (in the body of the block line above).
    pub fn indent(mut self) -> Entry {
        self.depth += 1;
        self
    }

    /// In some block's body.
    pub fn indented(&self) -> bool {
        self.depth > 0
    }

    /// The command this line runs, if it is a command line.
    /// (351) For a grouped command (`buy` on `ice`), its target's row (`buy_ice`); a line
    /// naming no row (a removed command) gives the name it holds.
    pub fn command_id(&self) -> Option<&str> {
        match &self.op {
            Op::Command { command, target, .. } => Some(
                crate::content::content()
                    .line_command(command, target.as_deref())
                    .map_or(command.as_str(), |c| c.id.as_str()),
            ),
            _ => None,
        }
    }

    /// How many times a command line runs before moving on (1 for the rest).
    pub fn count(&self) -> u32 {
        match &self.op {
            Op::Command { count, .. } => *count,
            _ => 1,
        }
    }

    /// The line as terse text with content ids (traces and logs, not the UI).
    pub fn describe(&self) -> String {
        let text = match &self.op {
            Op::Command { command, target, count, up_to_rank } => {
                let t = target.as_ref().map(|t| format!(" {t}")).unwrap_or_default();
                let k = up_to_rank.map(|k| format!(" up to rank {k}")).unwrap_or_default();
                format!("{command}{t} x{count}{k}")
            }
            Op::Build { building, up_to: None } => format!("build {building}"),
            Op::Build { building, up_to: Some(n) } => format!("build {building} up to {n}"),
            Op::BuyLand { up_to: None } => "buy land".to_string(),
            Op::BuyLand { up_to: Some(n) } => format!("buy land up to {n}"),
            Op::If { when } => format!("if {}", when.describe()),
            Op::ElseIf { when } => format!("else if {}", when.describe()),
            Op::Else {} => "else".to_string(),
            Op::Continue {} => "continue".to_string(),
            Op::Break {} => "break".to_string(),
            Op::Breakpoint {} => "breakpoint".to_string(),
            Op::While { when } => format!("while {}", when.describe()),
            Op::UntilDone {} => "until done".to_string(),
            Op::Act { verb, target, tab, amount } => {
                let mut t =
                    serde_json::to_value(verb).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
                if let Some(x) = target {
                    t = format!("{t} {x}");
                }
                if let Some(p) = tab {
                    t = match p {
                        Tab::At(_) => format!("{t} program {}", p.text()),
                        Tab::This => format!("{t} {}", p.text()),
                    };
                }
                match amount {
                    Some(Amount::N(n)) => t = format!("{t} {n}"),
                    Some(Amount::All) => t = format!("{t} all"),
                    None => {}
                }
                t
            }
            Op::Set { var, value } => format!("SET {var} = {}", value.describe(var)),
            Op::Note { text } => format!("# {text}"),
            Op::Unparsed { text } => format!("unparsed: {text}"),
        };
        let text = match &self.var {
            Some(v) => format!("{text} [{v}]"),
            None => text,
        };
        format!("{}{text}", "> ".repeat(self.depth as usize))
    }
}

impl Reading {
    /// Terse text with content ids (traces and logs, not the UI).
    pub fn describe(&self) -> String {
        match self {
            Reading::Amount { resource } => resource.clone(),
            Reading::Percent { resource } => format!("{resource} %"),
            Reading::FreeProcessors => "free processors".to_string(),
            Reading::FreeLand => "free land".to_string(),
            Reading::IdlePads => "idle pads".to_string(),
            Reading::ReturningPads => "returning pads".to_string(),
            Reading::PerDay { resource } => format!("{resource} per day"),
            Reading::Owned { building } => format!("{building} owned"),
            Reading::RunDay => "run day".to_string(),
            Reading::RunNumber => "run number".to_string(),
            Reading::Timeline => "timeline".to_string(),
            Reading::Year => "year".to_string(),
            Reading::YearsToArrival => "years to the arrival".to_string(),
            Reading::AlertLevel => "alert level %".to_string(),
            Reading::IdeologyRank { axis } => format!("{axis} rank"),
            Reading::TechLevel { track } => format!("{track} tech level"),
            Reading::Demand { good } => format!("{good} demand"),
            Reading::Speculators => "speculators".to_string(),
            Reading::Countdown { adversary } => format!("{adversary} countdown"),
            Reading::AtlasAsk => "atlas ask".to_string(),
            Reading::AtlasNext { action } => format!("atlas next {action}"),
            Reading::BurstTarget { good } => format!("burst target {good}"),
            Reading::Variable { name } => name.clone(),
        }
    }
}

impl SetValue {
    /// Terse text of what a `SET` line gives its variable `var`.
    pub fn describe(&self, var: &str) -> String {
        match self {
            SetValue::Number(v) => v.to_string(),
            SetValue::Reading(r) => r.describe(),
            SetValue::Add(v) => format!("{var} + {v}"),
            SetValue::Sub(v) => format!("{var} - {v}"),
        }
    }
}

impl Condition {
    pub fn describe(&self) -> String {
        let clause = |c: &Clause| {
            let v = c.var.clone().unwrap_or_else(|| c.value.to_string());
            let m = c.modulo_var.clone().or_else(|| c.modulo.map(|m| m.to_string()));
            match m {
                Some(m) => format!("{} % {m} {} {v}", c.reading.describe(), c.cmp.symbol()),
                None => format!("{} {} {v}", c.reading.describe(), c.cmp.symbol()),
            }
        };
        match &self.rest {
            None => clause(&self.first),
            Some(j) => {
                let join = if j.join == Join::And { "and" } else { "or" };
                format!("{} {join} {}", clause(&self.first), clause(&j.clause))
            }
        }
    }
}

/// A program instruction. The set grows: a new kind touches every place docs/extending.md,
/// *A new program line kind*, lists (a variant here and its arm in `programs::step` first).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Op {
    /// Run `command` on `count` days before moving on (430: once per running processor each
    /// day). (351) For a parameterized command (Buy, Promote) `command` is its group and `target` the resource,
    /// which picks the row that runs (`content::line_command`); (393) for a pad command
    /// (Load Pads, Launch Pads) `target` is the one good whose pads it works on, absent for
    /// every pad; absent for the rest.
    Command {
        command: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
        count: u32,
        /// (431) `fund <axis> up to rank K`, a Fund command's line only: it funds while the
        /// axis's rank is below K and is done (the day only; mid-day the runs stop) at K or
        /// above, as `build <building> up to N` is. Absent for a line with no target.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        up_to_rank: Option<i32>,
    },
    /// Buy one `building` (the day; one per run, once per running processor). With `up_to`,
    /// done (the day only; mid-day the runs stop) once that many are owned.
    Build { building: String, up_to: Option<u32> },
    /// Buy land (the day, once per running processor). (388) With `up_to`, done (the day only) once that much
    /// land is owned in all (`economy::land_owned`: free plus built on). A struct variant,
    /// so a stray key is refused.
    BuyLand {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        up_to: Option<u32>,
    },
    /// The day, checked once whatever the processors. True: the indented lines below run (and an `else`'s
    /// body after them is jumped). False: the pointer jumps past them, into
    /// the `else`'s body when one follows.
    If { when: Condition },
    /// (438) `else if <condition>`: at its `if`'s depth, after the body of that `if` or of
    /// an earlier `else if` in the chain; it means an `if` indented under an `else`. Sent
    /// here by the branch before it turning out false ([`Program::else_if`]), it is checked
    /// as an `if` is (the day; false: on to the chain's next branch). Reached any other way
    /// (a branch above ran), it is free and the pointer jumps past its body, as a passed
    /// `else`'s.
    ElseIf { when: Condition },
    /// Free, never runs, no outcome: follows an `if` or `else if`, or its body; the indented
    /// lines below run when every branch before it was false. Reached from a branch's body,
    /// the pointer jumps past its own body. A struct variant, so a stray key is refused.
    Else {},
    /// (311) The day when the pointer reaches it, checked once. False: the pointer jumps past
    /// its body. True: into its body, which loops: after each day's line in it the
    /// condition is checked again once (false: past the body), and from the body's end the
    /// pointer goes back to its first line. An empty body waits on the `while` line.
    While { when: Condition },
    /// (374) `until done:` The day when the pointer reaches it; its body runs in
    /// passes and ends after a pass in which every line was done (an `up to N` line with N
    /// owned, any other line run, none of its runs failed or skipped), the goals an `if`
    /// skipped (456) met too. A pass with a line not done goes
    /// back to the body's first line. An empty body is done at once. A struct variant, so
    /// a stray key is refused.
    UntilDone {},
    /// `<verb> <target> [amount]` (the day, once per running processor;
    /// docs/rules/programs-verbs.md). The target slot is typed by the verb: `target` a building,
    /// good, research item or saved program's name, `tab` a program (0-based, or 442 `this`).
    Act {
        verb: Verb,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tab: Option<Tab>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        amount: Option<Amount>,
    },
    /// (328) `SET <VAR> = ...` (the day, once per running processor): gives a program variable a number, a
    /// reading's value, or itself plus or minus a number
    /// (docs/rules/programs-variables.md). JSON `variable`: a line's own `var` (its
    /// number's variable) shares the object.
    Set {
        #[serde(rename = "variable")]
        var: String,
        value: SetValue,
    },
    /// (463) `continue`: free, no outcome. Sends the pointer round the innermost `while` or
    /// `until done` around it (a `while` by its condition, an `until done` always on a fresh
    /// pass), or with none to the program's first line. A struct variant, so a stray key is
    /// refused.
    Continue {},
    /// (463) `break`: free, no outcome. Ends the innermost `while` or `until done` around it:
    /// the pointer goes to the line after its body. It stands only inside one.
    Break {},
    /// (416; named by 463) `breakpoint`: free, as a note is (no step, no outcome); the pointer passing it is
    /// noted (`Today.breakpoints`) and the page pauses there. Nothing else: play is as without
    /// it. A struct variant, so a stray key is refused.
    Breakpoint {},
    /// Free, never runs: a `#` comment kept with the program (the text
    /// editor's, `program_text`), without its `#`.
    Note { text: String },
    /// Free, never runs: a text-editor line that doesn't parse, kept as its
    /// text until fixed.
    Unparsed { text: String },
}

impl Op {
    /// A command line, `count` days, on `target` where the command takes one, with no `up to
    /// rank`: the one place a plain one is spelled out, so a new field is one edit.
    pub fn command(command: impl Into<String>, target: Option<&str>, count: u32) -> Op {
        Op::Command { command: command.into(), target: target.map(str::to_string), count, up_to_rank: None }
    }

    /// A note or unparsed line: free, never runs, no outcome.
    pub fn is_text(&self) -> bool {
        matches!(self, Op::Note { .. } | Op::Unparsed { .. })
    }

    /// `continue`, `break` or `breakpoint`: a free line with nothing to run, no goal and no
    /// outcome of its own.
    pub fn is_free_control(&self) -> bool {
        matches!(self, Op::Continue {} | Op::Break {} | Op::Breakpoint {})
    }

    /// A block line: the lines one deeper under it are its body.
    pub fn opens_block(&self) -> bool {
        matches!(self, Op::If { .. } | Op::ElseIf { .. } | Op::Else {} | Op::While { .. } | Op::UntilDone {})
    }

    /// (351) A command line naming a grouped row's id (`promote_titanium`, as saved before
    /// 351) as its group and target (`promote` on `titanium`); any other line as it was.
    /// (A pad verb's line saved before 393 is read as its command's by `legacy_pad_line`.)
    /// (420) A `focus` line's target is put in the tracks' own order. (461) Inline lines naming
    /// a thing by an old name take its name now.
    pub fn unlegacy(self) -> Op {
        match self {
            Op::Command { command, target: None, count, up_to_rank } => {
                match crate::content::legacy_command(&command) {
                    Some((c, t)) => {
                        Op::Command { command: c.to_string(), target: Some(t.to_string()), count, up_to_rank }
                    }
                    None => Op::Command { command, target: None, count, up_to_rank },
                }
            }
            // 420: a `focus` line's tracks in their own order, each once, however a client
            // or a file listed them (one target for one set of tracks).
            Op::Act { verb: Verb::Focus, target: Some(t), tab, amount } => {
                use crate::modules::earth_tech::{focus_target, focus_tracks};
                let target = focus_target(focus_tracks(&t)).unwrap_or(t);
                Op::Act { verb: Verb::Focus, target: Some(target), tab, amount }
            }
            // 452: a line paying for an unlock now research buys that research.
            Op::Act { verb: verb @ (Verb::Fund | Verb::Research), target: Some(t), tab, amount } => {
                match crate::modules::research::replaced_unlock(&t) {
                    Some(id) => Op::Act { verb: Verb::Research, target: Some(id.to_string()), tab: None, amount: None },
                    None => Op::Act { verb, target: Some(t), tab, amount },
                }
            }
            // 461: inline lines are kept as text: an old name in them becomes the name now.
            Op::Act { verb: Verb::LoadInline, target: Some(t), tab, amount } => {
                let target = crate::program_text::renamed_inline(&t).unwrap_or(t);
                Op::Act { verb: Verb::LoadInline, target: Some(target), tab, amount }
            }
            op => op,
        }
    }
}

impl Verb {
    /// Metaprogramming's verbs (452): programs that run other programs and plan across runs.
    pub fn meta(self) -> bool {
        matches!(
            self,
            Verb::LoadProgram
                | Verb::LoadInline
                | Verb::LoadTalents
                | Verb::AssignProcessors
                | Verb::SetGameSpeed
                | Verb::Retire
                | Verb::Focus
                | Verb::Pick
                | Verb::SendScience
        )
    }
}

/// The verbs of an `act` line (docs/rules/programs-verbs.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verb {
    /// `set pads <good> up to N`: points idle pads at the good.
    SetPads,
    /// `run <building> <N | all>` (293, replacing `pause` and `resume`): exactly N of it
    /// running, or all owned when N is more; 0 stops them.
    Run,
    /// `set mass driver <good>` (293): the good the Mass Driver carries.
    SetMassDriver,
    /// `focus <track>[, <track>...]` (293; 420: several, the target their ids
    /// with `,` between): ticks exactly those Earth Tech tracks, unticks the rest.
    Focus,
    /// `pick <part>` (293): takes that part of a "Pick one" row.
    Pick,
    /// `send science <N>%` (293): the Earth Tech funnel.
    SendScience,
    /// `load talents "<setup>"` (360; was 293's `load cortex`,
    /// still read): loads a saved talent setup, as the Cortex's Load button does.
    #[serde(alias = "load_cortex")]
    LoadTalents,
    /// `research <item>`.
    Research,
    /// `load "<program>" into <tab>`.
    LoadProgram,
    /// (410) `load {<line>; <line>} into <tab>`: inline lines, plain ones only (no block
    /// lines); `target` their text, `; ` between (`program_text::inline_lines` reads it).
    LoadInline,
    /// `assign processors <tab> N` (360: up to N, with spare processors only).
    AssignProcessors,
    /// `retire`: a voluntary retirement at the day's end.
    Retire,
    /// `fund <project> [N | max]` (`max` is `Amount::All`; 405: written `all` before): sets
    /// the project's daily rate on each of its costs, as the Projects panel does; done once
    /// the project is completed.
    Fund,
    /// (306) `pay atlas [N%]`: ATLAS's daily Insight rate at N% of today's ask (at most the
    /// most allowed); with no amount, matching the ask (the default).
    PayAtlas,
    /// (359; 393: written `set speed`) `set speed <speed | pause>`: the amount is the speed (1, 3, 10, 50, 200;
    /// 0 is `pause`). The clock is the client's: the engine only records that the line ran
    /// (`programs::speed_asked`); it changes no state of its own.
    SetGameSpeed,
}

/// (328) What a `SET` line gives its variable (no general expressions: Matt, Dec 10).
/// JSON: `{"number": "3000"}`, `{"reading": {"kind": "amount", "resource": "credits"}}`,
/// `{"add": "1"}` (`SET X = X + 1`), `{"sub": "1"}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SetValue {
    Number(Fx),
    /// A reading's value now (another variable's too); one that reads nothing leaves the
    /// variable as it was, and the line fails.
    Reading(Reading),
    Add(Fx),
    Sub(Fx),
}

/// An `act` line's amount: `N` (`{"n": 3}`; `up to N` for `set pads`) or `all`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Amount {
    N(u32),
    All,
}

/// One clause, or two joined by `and` / `or`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub first: Clause,
    pub rest: Option<Joined>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Joined {
    pub join: Join,
    pub clause: Clause,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Join {
    And,
    Or,
}

/// `<reading> <cmp> <value>`: the right side is always a number, in the
/// reading's unit (a percent for `percent`, else an amount).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clause {
    pub reading: Reading,
    pub cmp: Cmp,
    pub value: Fx,
    /// `% N` on the reading (293, Metaprogramming's): the reading's remainder by N, read before
    /// the comparison (`timeline % 4 = 1`). Only on run day, run number and timeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modulo: Option<u32>,
    /// (328) A program variable standing for `value` (then 0): its value when the
    /// condition is read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub var: Option<String>,
    /// (328) A program variable standing for `modulo` (then 1): `run day % CYCLE`, its value
    /// when the condition is read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modulo_var: Option<String>,
}

impl Clause {
    /// `<reading> <cmp> <value>`, no `%`.
    pub fn new(reading: Reading, cmp: Cmp, value: Fx) -> Clause {
        Clause { reading, cmp, value, modulo: None, var: None, modulo_var: None }
    }
}

/// The five comparators, written `<`, `>`, `<=`, `>=` and `=` (293).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cmp {
    Lt,
    Gt,
    Le,
    Ge,
    Eq,
}

impl Cmp {
    /// The symbol a condition is written with.
    pub fn symbol(self) -> &'static str {
        match self {
            Cmp::Lt => "<",
            Cmp::Gt => ">",
            Cmp::Le => "<=",
            Cmp::Ge => ">=",
            Cmp::Eq => "=",
        }
    }

    /// Whether a reading of `v` passes the comparison against `value` (`v < value`, ...).
    pub fn test(self, v: Fx, value: Fx) -> bool {
        match self {
            Cmp::Lt => v < value,
            Cmp::Gt => v > value,
            Cmp::Le => v <= value,
            Cmp::Ge => v >= value,
            Cmp::Eq => v == value,
        }
    }
}

/// What a condition reads (docs/rules/programs-readings.md): one
/// reading per thing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Reading {
    /// A resource's amount (credits, science; a capped one or boredom too, as the day's
    /// clamp would leave it, `economy::kept`): not land or processors, which have readings
    /// of their own.
    Amount { resource: String },
    /// A capped resource's fill, or boredom's: its amount as a percent of
    /// its cap.
    Percent { resource: String },
    /// Processors the active buildings grant that no program holds: what
    /// `assign processors <tab> all` would add.
    FreeProcessors,
    /// Land not built on.
    FreeLand,
    /// Pads with no cargo aboard that are not returning (a No-cargo pad counts; 403).
    IdlePads,
    /// Pads returning after a launch (403: `shipments::returning`), which neither load nor launch.
    ReturningPads,
    /// A resource's last full day's rate (`Run.day_net`): production less demand,
    /// a brownout's unmet demand counted (Energy per day is one, 290).
    PerDay { resource: String },
    /// The number owned of a building (290).
    Owned { building: String },
    /// The run's day (0 on its first).
    RunDay,
    /// The run's number in its timeline (1 for its first; 293, Metaprogramming's).
    RunNumber,
    /// The timeline's number (1 for the first; nothing before the calendar; 293,
    /// Metaprogramming's).
    Timeline,
    /// The calendar year (nothing before Act 2's calendar).
    Year,
    /// Calendar years to the swarm's arrival, a fraction, 0 once it has come (nothing
    /// before Act 2's calendar).
    YearsToArrival,
    /// The alert level as a percent of its bar (nothing before Act 2's calendar).
    AlertLevel,
    /// An ideology axis's rank. (431) Open with `if` once the Ideologies panel is
    /// ([`Reading::panel`]).
    IdeologyRank { axis: String },
    /// (431) An Earth Tech track's Tech level (`earth_tech::tech_level`): the nodes reached
    /// on it this timeline by position, 0 before the first. Open with `if` once the Earth
    /// Tech panel is.
    TechLevel { track: String },
    /// A traded good's demand (nothing unless Market Awareness shows it).
    Demand { good: String },
    /// The speculators present.
    Speculators,
    /// (306) Days until an adversary's next action (`speculators`: the burst; `atlas`, once
    /// met), at today's countdown speed.
    Countdown { adversary: String },
    /// (306) ATLAS's Insight ask today (nothing before he is met).
    AtlasAsk,
    /// (306) 1 when ATLAS's next action is `action` (`land_rush`, `grid_disruption`,
    /// `lunar_fracking`), else 0; nothing without Threat Forecasting this run.
    AtlasNext { action: String },
    /// (306) 1 when `good` leads the next speculator burst's draw so far, else 0; nothing
    /// without Threat Forecasting this run.
    BurstTarget { good: String },
    /// (328) A program variable's current value (`Run.variables`), opened with variables.
    Variable { name: String },
}

impl Reading {
    /// (431, Matt) The panel whose opening opens the reading, once `if` is open: an ideology
    /// rank with Ideologies, a Tech level with Earth Tech.
    pub fn panel(&self) -> Option<&'static str> {
        match self {
            Reading::IdeologyRank { .. } => Some(crate::modules::ideology::PANEL),
            Reading::TechLevel { .. } => Some(crate::modules::earth_tech::PANEL),
            _ => None,
        }
    }

    /// Metaprogramming's (452): the numbers a program plans across runs by. Every other
    /// reading opens with Conditional Logic.
    pub fn meta(&self) -> bool {
        matches!(self, Reading::RunNumber | Reading::Timeline)
    }

    /// May take `% N` (293): the three counts a program keeps time by.
    pub fn takes_modulo(&self) -> bool {
        matches!(self, Reading::RunDay | Reading::RunNumber | Reading::Timeline)
    }
}

/// A program tab: a command queue, the processors assigned to it and its
/// instruction pointer (`entry`, and `step` days done on that entry, a repeated command
/// line's): it moves at most one costed line a day, which runs once per processor (430).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    #[serde(deserialize_with = "stored")]
    pub entries: Vec<Entry>,
    pub processors: u32,
    pub entry: u32,
    pub step: u32,
    /// Display only: per repeated command line (count over 1), its current or
    /// last pass, so the gutter shows each day of it. Cleared when the lines are set or
    /// loaded; an edit keeps the pass of a line the pointer stays on.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub repeats: BTreeMap<u32, Repeat>,
    /// (374) The `until done` lines whose current pass has had a line not done (failed,
    /// skipped, or its goal still unmet, one skipped by an `if` too: 456): at the body's end
    /// they go round again. Set
    /// afresh when the pointer reaches the block line and each time it goes round.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub unfinished: BTreeSet<u32>,
    /// (438) The `else if` line a false branch just sent the pointer to: reached with this
    /// naming it, the line is checked (its day); reached any other way it is passed free
    /// with its body. Every line the pointer visits takes it, so it never outlives the
    /// move that set it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub else_if: Option<u32>,
    /// (395) How the lines stand against the Library: a program's `load ... into` this tab
    /// never replaces unsaved lines ([`Program::unsaved`]).
    #[serde(default, skip_serializing_if = "is_default")]
    pub saved: Saved,
    /// (398) The page holds a Text draft of this tab not applied yet (`SetProgramDraft`):
    /// the engine never sees its lines, but the tab counts as unsaved while it stands.
    #[serde(default, skip_serializing_if = "is_default")]
    pub draft: bool,
    /// (402) The Library program the tab's lines came from or were last saved to: set by a
    /// Load (manual, startup or a program's `load`), Save and Save-as; cleared with its slot.
    /// The view labels the tab with it and Ctrl+S saves over it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<u32>,
    /// (410) The tab's lines came from an inline `load {...} into` line: no Library source
    /// (the label reads "Program B (inline)"); a Library load, Save or Save-as clears it.
    #[serde(default, skip_serializing_if = "is_default")]
    pub inline: bool,
    /// (443) The tab's clears that can still be undone (`UndoClear`), oldest first; a load
    /// into the tab drops them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cleared: Vec<Cleared>,
    /// (413) Display only, never saved and never compared: each line's last result this
    /// pass ([`LineResults`]).
    #[serde(skip)]
    pub results: LineResults,
}

/// (443) What an edit that emptied a tab took from it, for `UndoClear` to put back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cleared {
    #[serde(deserialize_with = "stored")]
    pub entries: Vec<Entry>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub saved: Saved,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<u32>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub inline: bool,
    /// The initial values of the variables the lines name (one may be removed meanwhile).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variables: BTreeMap<String, Fx>,
}

/// (413) A line's result this pass, in the editor's grip tint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultKind {
    /// It did its job (an `up to` line at its target included; a `pick` or `fund` waiting).
    Success,
    /// Some of its runs this pass did something and some failed or were skipped (a repeated
    /// command line's days, or 430 one day's runs on several processors).
    Partial,
    /// Neither done nor failed, as the tab's light counts it: an output would pass its cap,
    /// a pad line with no pad ready, a `load` held back by unsaved edits.
    Skipped,
    /// Failed: unaffordable, locked, refused.
    Failed,
}

/// (413) One line's last result this pass: its kind, the outcome it came from, what it was
/// short of (a failure that noted one) and why it is locked (a locked line passed over).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineResult {
    pub kind: ResultKind,
    pub outcome: LineOutcome,
    pub short: Option<Short>,
    pub locked: Option<String>,
    /// (430) Its runs this pass ([`Runs`]): a line runs once per processor each day it is lit.
    pub runs: Runs,
}

/// (430) A line's runs this pass, over every day the pointer stood on it (a line runs once
/// per processor running on its program that day): how many it had and how each went.
/// Display only, as [`LineResults`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Runs {
    /// Runs it had (a line done at its target stops the day's runs there).
    pub runs: u32,
    /// Of those, the ones in full: ran, or done (`full` included).
    pub ok: u32,
    pub failed: u32,
    /// Neither: an output past its cap, no pad ready, a `load` held back.
    pub skipped: u32,
    /// (417) Of `ok`, a `buy`'s with its resource already full: done, nothing bought.
    pub full: u32,
    /// The runs of its last day (the processors that ran it).
    pub per_day: u32,
}

impl Runs {
    /// Runs that did something: in full, and not a `buy` found full.
    pub fn did(&self) -> u32 {
        self.ok - self.full
    }

    /// The line's result from its runs: all in full, success (417: a `buy` that bought some
    /// and then found its resource full is partial, one that bought none a success); some
    /// that did something and some that failed or were skipped, partial; none that did,
    /// failed with any failure, else skipped.
    pub fn kind(&self) -> ResultKind {
        if self.failed == 0 && self.skipped == 0 {
            if self.full > 0 && self.did() > 0 {
                ResultKind::Partial
            } else {
                ResultKind::Success
            }
        } else if self.did() > 0 {
            ResultKind::Partial
        } else if self.failed > 0 {
            ResultKind::Failed
        } else {
            ResultKind::Skipped
        }
    }
}

/// (413) Display only: per line, its last result since the pointer last wrapped to the top
/// (`None`: not run this pass; block lines never have one). The wrap marks them `stale` and
/// the next pass's first day clears them, so a finished pass shows whole while the pointer
/// waits at the top; setting, loading or restarting the lines clears them at once. Never
/// saved (`Program`'s `serde(skip)`) and equal to any other, so play, saves and
/// fingerprints never see it.
#[derive(Debug, Clone, Default)]
pub struct LineResults {
    pub lines: Vec<Option<LineResult>>,
    pub stale: bool,
}

impl PartialEq for LineResults {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for LineResults {}

impl LineResults {
    /// Line `line`'s result now.
    pub fn get(&self, line: usize) -> Option<&LineResult> {
        self.lines.get(line).and_then(Option::as_ref)
    }

    pub fn set(&mut self, line: usize, result: LineResult) {
        if self.lines.len() <= line {
            self.lines.resize(line + 1, None);
        }
        self.lines[line] = Some(result);
    }
}

/// (416) Program lines a pointer passed today, (program, line), in the order passed (a line
/// passed again, again): `Today.breakpoints`, `held_loads` and (446) `failed_loads`,
/// `speeds` and `replaced`, which the page stops on (wasm `advance_run`). Display only, as [`LineResults`]: never saved (`Today`'s
/// `serde(skip)`) and equal to any other.
#[derive(Debug, Clone, Default)]
pub struct LinesPassed<T = (u32, u32)>(pub Vec<T>);

impl<T> PartialEq for LinesPassed<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> Eq for LinesPassed<T> {}

/// (395) A tab's lines against what was last loaded into it or saved from it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Saved {
    /// Nothing was ever loaded into the tab or saved from it: any lines are unsaved.
    #[default]
    Never,
    /// The lines are the ones last loaded or saved.
    Same,
    /// The lines were edited since; these are the ones last loaded or saved.
    Was(#[serde(deserialize_with = "stored")] Vec<Entry>),
}

impl Program {
    /// (395) The tab holds unsaved edits: lines, and not the ones last loaded into it or
    /// saved from it (an empty tab never does; lines written from scratch and never saved do).
    /// (398) A Text draft not applied yet counts too, an empty tab's included, until the page
    /// says it was applied or discarded.
    pub fn unsaved(&self) -> bool {
        self.draft
            || !self.entries.is_empty()
                && match &self.saved {
                    Saved::Never => true,
                    Saved::Same => false,
                    Saved::Was(base) => *base != self.entries,
                }
    }

    /// (395) The lines are about to be edited (not loaded): keeps the ones last loaded or
    /// saved to compare with. (443) An empty tab has nothing loaded (a game saved before 443
    /// may hold an emptied one's source).
    pub fn editing(&mut self) {
        if self.entries.is_empty() {
            self.unload();
        } else if self.saved == Saved::Same {
            self.saved = Saved::Was(self.entries.clone());
        }
    }

    /// (443) Nothing was ever loaded into the tab or saved from it.
    fn unload(&mut self) {
        self.saved = Saved::Never;
        self.source = None;
        self.inline = false;
    }

    /// (443) An edit took the tab's last lines (`cleared`: what it took, if it did): the tab
    /// is as if nothing was ever loaded, and the clear can be undone.
    pub fn clear(&mut self, cleared: Option<Cleared>) {
        if let Some(c) = cleared {
            self.unload();
            self.cleared.push(c);
        }
    }

    /// The tab's source and its undoable clears' (443), to follow the Library's slots.
    pub fn sources(&mut self) -> impl Iterator<Item = &mut Option<u32>> {
        std::iter::once(&mut self.source).chain(self.cleared.iter_mut().map(|c| &mut c.source))
    }

    /// (395) The lines now are the ones last loaded or saved.
    pub fn mark_saved(&mut self) {
        self.saved = Saved::Same;
    }
}

/// A repeated line's pass, by day (430: its count is days on the line, each day one run
/// per processor): days done of it, how many failed (no run did anything and one failed), and which of
/// the first eight (bit k: day k) failed; likewise the days skipped at their cap
/// (left out of a pass's state when none, so a pass without one reads as before).
/// (417) `full`: of the days skipped at their cap, those whose every run was a `buy` found
/// full (done, nothing bought: Titanium full); they count in `skipped` and `first_skips` too, which the gutter draws.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repeat {
    pub done: u32,
    pub failed: u32,
    pub first_fails: u8,
    #[serde(default, skip_serializing_if = "is_default")]
    pub skipped: u32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub first_skips: u8,
    #[serde(default, skip_serializing_if = "is_default")]
    pub full: u32,
    /// (430) Days on which some of the line's runs did something and some failed or were
    /// skipped (several processors), and bit k: day k (of the first 8) was one.
    #[serde(default, skip_serializing_if = "is_default")]
    pub partial: u32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub first_partials: u8,
}
