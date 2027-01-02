//! A program's lines (`Entry`, `Op` and what an `if` reads; docs/rules/programs.md). The program
//! tab that runs them: `state/tab.rs`. Re-exported from `state`.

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
/// than its block's line in the body of an `if`, `else if`, `else`, `while` or `until done` (311: blocks nest).
/// JSON: `{"op": "command", "command": "idle", "count": 1}`, with `"depth": 2` for a line
/// two blocks deep. Saved state keeps a line that no longer reads as text ([`stored`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "StoredEntry")]
pub struct Entry {
    #[serde(flatten)]
    pub op: Op,
    #[serde(default, skip_serializing_if = "is_default")]
    pub depth: u8,
    /// (328) The program variable standing for the line's own number, read when the line
    /// runs: a command's repeat count, `build`'s and `buy land`'s `up to`, a verb's amount, the
    /// step of `X = X + STEP` (`-`, `*`, `/` too; docs/rules/programs-variables.md). (616) On a
    /// `load` or `load talents` line, the text variable standing for the name it loads, its `target`
    /// then absent. Absent for a line with no variable there (a condition's variables sit in its clauses).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub var: Option<String>,
    /// (492) The blank lines above it in the text, the player's formatting: no rule reads them, and
    /// they go wherever the line goes. Blank lines at a program's end belong to no line and are
    /// dropped. Two programs that differ only here are the same lines ([`same_lines`]).
    #[serde(default, skip_serializing_if = "is_default")]
    pub gap: u16,
}

/// (492) The same program lines, blank lines aside.
pub fn same_lines(a: &[Entry], b: &[Entry]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.op == y.op && x.depth == y.depth && x.var == y.var)
}

/// The form an `Entry` is stored in.
#[derive(Deserialize)]
struct StoredEntry {
    #[serde(flatten)]
    op: Op,
    #[serde(default)]
    depth: u8,
    #[serde(default)]
    var: Option<String>,
    #[serde(default)]
    gap: u16,
}

impl From<StoredEntry> for Entry {
    fn from(e: StoredEntry) -> Entry {
        let op = match e.op {
            // 420: a `focus` line's tracks in their own order, each once, however a client
            // or a file listed them (one target for one set of tracks).
            Op::Act { verb: Verb::Focus, target: Some(t), resource, tab, amount, up_to } => {
                let target = crate::modules::earth_tech::focus_target(target_names(&t)).unwrap_or(t);
                Op::Act { verb: Verb::Focus, target: Some(target), resource, tab, amount, up_to }
            }
            op => op,
        };
        Entry { op, depth: e.depth, var: e.var, gap: e.gap }
    }
}

/// (464) The words of a saved line this build can't read, in about the order a line writes
/// them: what the player sees to retype it. No removed name is known here.
fn unread_words(v: &serde_json::Value, out: &mut Vec<String>) {
    use serde_json::Value;
    const FIRST: &[&str] = &[
        "op",
        "count",
        "verb",
        "command",
        "variable",
        "list",
        "first",
        "kind",
        "reading",
        "building",
        "target",
        "resource",
        "tab",
        "amount",
        "modulo",
        "modulo_var",
        "cmp",
        "value",
        "join",
        "name",
        "text",
    ];
    match v {
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().filter(|k| *k != "depth" && *k != "gap").collect();
            keys.sort_by_key(|k| FIRST.iter().position(|f| f == k).unwrap_or(FIRST.len()));
            for k in keys {
                match &o[k] {
                    // A command's or a verb's line starts with its name.
                    Value::String(s) if k == "op" && matches!(s.as_str(), "command" | "act") => {}
                    Value::Number(n) if k == "count" => out.extend((n.as_u64() != Some(1)).then(|| format!("{n}x"))),
                    Value::Number(n) if k == "percent" => out.push(format!("{n}%")),
                    // A number of its own (`{"n": 5}`, `{"percent": 5}`) under a word the line says.
                    Value::Object(m)
                        if !FIRST.contains(&k.as_str()) && ["n", "percent"].iter().any(|x| m.contains_key(*x)) =>
                    {
                        out.push(k.replace('_', " "));
                        unread_words(&o[k], out);
                    }
                    x => match (k == "cmp").then(|| Cmp::deserialize(x)) {
                        Some(Ok(c)) => out.push(c.symbol().to_string()),
                        _ => unread_words(x, out),
                    },
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| unread_words(x, out)),
        Value::String(s) => out.push(s.replace('_', " ")),
        Value::Null => {}
        x => out.push(x.to_string()),
    }
}

/// One saved line, and whether it is kept as text because this build can't read it: a kind of
/// line, verb or reading it doesn't have, or (`programs::names_exist`) a name.
fn stored_line(v: &serde_json::Value) -> Result<(Entry, bool), serde_json::Error> {
    let unread = |text: String, depth: u8, gap: u16| (Entry { op: Op::Unparsed { text }, depth, var: None, gap }, true);
    match Entry::deserialize(v) {
        Ok(e) if crate::modules::programs::names_exist(&e.op) => Ok((e, false)),
        Ok(e) => Ok(unread(crate::program_text::entry_text(&e), e.depth, e.gap)),
        Err(_) if v.get("op").is_some_and(|op| op.is_string()) => {
            let mut words = Vec::new();
            unread_words(v, &mut words);
            // One line of text, whatever the words held.
            let text = words.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
            let depth = v.get("depth").and_then(|x| x.as_u64()).map_or(0, |d| d.min(u8::MAX as u64) as u8);
            let gap = v.get("gap").and_then(|x| x.as_u64()).map_or(0, |d| d.min(u16::MAX as u64) as u16);
            Ok(unread(text, depth, gap))
        }
        Err(e) => Err(e),
    }
}

/// (463, 464) A list of lines in saved state (a tab's, a cleared one's, a Library program's),
/// read: a line this build can't read ([`stored_line`]), or one that can't stand where it is
/// (a `break` with no loop around it), is kept as text with its error, so the program loads
/// whole and can still be edited; the lines that lose their block with it are kept as text too
/// (`programs::settle`), so no body runs without its condition. Any other list is read as it
/// is. An action's lines get none of this: one that doesn't read is refused.
pub fn stored<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Entry>, D::Error> {
    let lines = Vec::<serde_json::Value>::deserialize(d)?;
    let mut lost = false;
    let mut entries = Vec::with_capacity(lines.len());
    for v in &lines {
        let (e, unread) = stored_line(v).map_err(serde::de::Error::custom)?;
        lost |= unread;
        entries.push(e);
    }
    if lost || crate::modules::programs::misplaced(&entries) {
        crate::modules::programs::settle(&mut entries);
    }
    Ok(entries)
}

impl Entry {
    /// A top-level line.
    pub fn new(op: Op) -> Entry {
        Entry::at(op, 0)
    }

    /// A line at `depth` (no variable for its number).
    pub fn at(op: Op, depth: u8) -> Entry {
        Entry { op, depth, var: None, gap: 0 }
    }

    /// (328) Every program variable the line itself names ([`Entry::uses`]), not one a line in its
    /// braces does ([`Entry::variables_within`]).
    pub fn variables(&self) -> Vec<&str> {
        self.uses().into_iter().map(|(name, _)| name).collect()
    }

    /// (503) Every program variable the line uses, in the braces of a `load {...}` line too: a `var`
    /// line's name isn't one (it declares it).
    pub fn variables_within(&self) -> Vec<String> {
        let braced = self.braced();
        let inner = braced.iter().flat_map(Entry::variables);
        self.variables().into_iter().chain(inner).map(str::to_string).collect()
    }

    /// (503) The lines in a `load {...}` line's braces, where one may name a variable: none for any
    /// other line, for braces that don't read, or for text with no name in capitals (not read
    /// then, a saving).
    pub fn braced(&self) -> Vec<Entry> {
        let Op::Act { verb: Verb::LoadInline, target: Some(code), .. } = &self.op else {
            return Vec::new();
        };
        let capital = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_';
        if !code.bytes().zip(code.bytes().skip(1)).any(|(a, b)| a.is_ascii_uppercase() && capital(b)) {
            return Vec::new();
        }
        crate::program_text::inline_lines(code).unwrap_or_default()
    }

    /// (328, 487) Every program variable the line names and what goes in its place: its number's (616: a
    /// `load` line's name's), a target's ([`Op::things`]), its clauses' (either side), an `X = value` line's own (496: an
    /// `X = LIST[key]` line's, and its key's) and (466) a `fund` line's `up to`.
    pub fn uses(&self) -> Vec<(&str, Slot)> {
        let own = if self.op.loads_name() { Slot::Text } else { Slot::Number };
        let mut out: Vec<(&str, Slot)> = self.var.iter().map(|v| (v.as_str(), own)).collect();
        match &self.op {
            Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
                for c in when.clauses() {
                    out.extend(c.reading.variable());
                    if let Some(v) = &c.var {
                        // Beside a variable, names compare too.
                        let alone = matches!(c.reading, Reading::Variable { .. });
                        out.push((v, if alone { Slot::Any } else { Slot::Number }));
                    }
                    out.extend(c.modulo_var.iter().map(|v| (v.as_str(), Slot::Number)));
                }
            }
            Op::Set { var, value } => {
                out.push((var, Slot::Any));
                if let SetValue::Reading(w) = value {
                    out.extend(w.variable());
                }
            }
            Op::Assign { shares } => {
                for s in shares {
                    if let ShareAmount::Var(v) = &s.amount {
                        out.push((v, Slot::Number));
                    }
                }
            }
            // 496: the list itself is no variable (`programs::lists`); its key counts, so a
            // variable alone there is a number's.
            Op::Lookup { var, key, .. } => {
                out.push((var, Slot::Any));
                if let ListKey::Reading(w) = key {
                    let alone = matches!(w, Reading::Variable { .. });
                    out.extend(w.variable().map(|(n, slot)| (n, if alone { Slot::Number } else { slot })));
                }
            }
            op => {
                let named = op.things().into_iter().filter(|(t, _)| crate::modules::programs::variables::is_name(t));
                out.extend(named);
                if let Op::Act { up_to: Some(UpTo::Var(v)), .. } = op {
                    out.push((v, Slot::Number));
                }
            }
        }
        out
    }

    /// A top-level command line run `count` times before moving on (a grouped row's id,
    /// `buy_ice`, as its group and target: [`crate::content::line_form`]).
    pub fn command(command: &str, count: u32) -> Entry {
        match crate::content::line_form(command) {
            Some((group, target)) => Entry::targeted(group, target, count),
            None => Entry::new(Op::command(command, None, count)),
        }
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
            Op::Act { verb, target, resource, tab, amount, up_to } => {
                let mut t =
                    serde_json::to_value(verb).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
                for x in [target, resource].into_iter().flatten() {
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
                    Some(Amount::Percent(n)) => t = format!("{t} {n}%"),
                    Some(Amount::All) => t = format!("{t} all"),
                    None => {}
                }
                if let Some(n) = up_to {
                    t = format!("{t} up to {}", n.text());
                }
                t
            }
            Op::Assign { shares } => {
                let one = |s: &Share| match s.tab {
                    Tab::At(_) => format!("program {} {}", s.tab.text(), s.amount.text()),
                    Tab::This => format!("{} {}", s.tab.text(), s.amount.text()),
                };
                format!("assign_processors {}", shares.iter().map(one).collect::<Vec<_>>().join(", "))
            }
            Op::Var { name, value, life } => format!("{}var {name} = {}", life.lead(), value.describe()),
            Op::Set { var, value } => format!("{var} = {}", value.describe(var)),
            Op::List { name, entries } => {
                format!("{name} = [{}]", entries.iter().map(VarValue::describe).collect::<Vec<_>>().join(", "))
            }
            Op::Lookup { var, list, key } => match key {
                ListKey::Number(n) => format!("{var} = {list}[{n}]"),
                ListKey::Reading(r) => format!("{var} = {list}[{}]", r.describe()),
            },
            Op::Note { text } => format!("# {}", crate::program_text::note_parts(text).1),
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
            Reading::TotalProcessors => "total processors".to_string(),
            Reading::CipherProcessors => "cipher processors".to_string(),
            Reading::CipherAsk => "cipher ask".to_string(),
            Reading::FreeLand => "free land".to_string(),
            Reading::Cores => "cores".to_string(),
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
            Reading::Speculators { good } => format!("{good} speculators"),
            Reading::Countdown { adversary } => format!("{adversary} countdown"),
            Reading::AtlasAsk => "atlas ask".to_string(),
            Reading::AtlasNext { action } => format!("atlas next {action}"),
            Reading::WaveTarget { good } => format!("wave target {good}"),
            Reading::Researched { research } => format!("{research} researched"),
            Reading::Complete { project } => format!("{project} complete"),
            Reading::Completed { project } => format!("{project} completed"),
            Reading::Variable { name } => name.clone(),
        }
    }

    /// (487) The ideology, resource or project the reading is of, and which it is: where a
    /// variable of that type may stand. `None` for any other reading.
    pub fn thing(&self) -> Option<(&str, Slot)> {
        Some(match self {
            Reading::Amount { resource } | Reading::Percent { resource } | Reading::PerDay { resource } => {
                (resource, Slot::Resource)
            }
            Reading::Demand { good } | Reading::Speculators { good } | Reading::WaveTarget { good } => {
                (good, Slot::Resource)
            }
            Reading::IdeologyRank { axis } => (axis, Slot::Ideology),
            Reading::Complete { project } | Reading::Completed { project } => (project, Slot::Project),
            _ => return None,
        })
    }

    /// [`Reading::thing`], to put another in its place.
    pub fn thing_mut(&mut self) -> Option<&mut String> {
        Some(match self {
            Reading::Amount { resource } | Reading::Percent { resource } | Reading::PerDay { resource } => resource,
            Reading::Demand { good } | Reading::Speculators { good } | Reading::WaveTarget { good } => good,
            Reading::IdeologyRank { axis } => axis,
            Reading::Complete { project } | Reading::Completed { project } => project,
            _ => return None,
        })
    }

    /// (328, 487) The program variable a reading names: itself, or its thing's.
    pub fn variable(&self) -> Option<(&str, Slot)> {
        match self {
            Reading::Variable { name } => Some((name, Slot::Any)),
            w => w.thing().filter(|(t, _)| crate::modules::programs::variables::is_name(t)),
        }
    }
}

impl SetValue {
    /// The sign and number of a step (`X = X + N`, and `-`, `*`, `/`); none for any other value.
    pub fn step(&self) -> Option<(char, Fx)> {
        match self {
            SetValue::Add(v) => Some(('+', *v)),
            SetValue::Sub(v) => Some(('-', *v)),
            SetValue::Mul(v) => Some(('*', *v)),
            SetValue::Div(v) => Some(('/', *v)),
            SetValue::Number(_) | SetValue::Reading(_) | SetValue::Name(_) | SetValue::Text(_) => None,
        }
    }

    /// A step's number, to put a variable's in its place.
    pub fn step_mut(&mut self) -> Option<&mut Fx> {
        match self {
            SetValue::Add(v) | SetValue::Sub(v) | SetValue::Mul(v) | SetValue::Div(v) => Some(v),
            SetValue::Number(_) | SetValue::Reading(_) | SetValue::Name(_) | SetValue::Text(_) => None,
        }
    }

    /// Terse text of what an `X = value` line gives its variable `var`.
    pub fn describe(&self, var: &str) -> String {
        match self {
            SetValue::Number(v) => v.to_string(),
            SetValue::Reading(r) => r.describe(),
            SetValue::Name(id) => id.clone(),
            SetValue::Text(text) => quoted(text),
            SetValue::Add(v) => format!("{var} + {v}"),
            SetValue::Sub(v) => format!("{var} - {v}"),
            SetValue::Mul(v) => format!("{var} * {v}"),
            SetValue::Div(v) => format!("{var} / {v}"),
        }
    }
}

impl Condition {
    /// Its one or two clauses, in order.
    pub fn clauses(&self) -> impl Iterator<Item = &Clause> {
        std::iter::once(&self.first).chain(self.rest.as_ref().map(|j| &j.clause))
    }

    pub fn describe(&self) -> String {
        let clause = |c: &Clause| {
            if let Some(text) = c.yes_no_text(c.reading.describe()) {
                return text;
            }
            let name = c.name.clone().or_else(|| c.text.as_deref().map(quoted));
            let v = name.or_else(|| c.var.clone()).unwrap_or_else(|| c.value.to_string());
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

/// A program instruction. The set grows: a new kind touches every place docs/extending-programs.md,
/// *A new program line kind*, lists (a variant here and its arm in the interpreter's `run_line` or `pass_free` first).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Op {
    /// Run `command` on `count` days before moving on (430: once per running processor each
    /// day). (351) For a parameterized command (Buy, Promote) `command` is its group and `target` the resource,
    /// which picks the row that runs (`content::line_command`); (393) for a pad command
    /// (Load Pads, Launch Pads) `target` is the one good whose pads it works on, absent for
    /// every pad; absent for the rest. (487) `fund` ([`FUND`]) on an ideology variable is one too.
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
    /// passes and ends after a pass in which every line was done (run, none of its runs
    /// failed or skipped, and its goal, if it has one, met: `goal_met`), the goals an `if`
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
        /// (470) `fund <project> <resource> <N | max>`: the one cost of the project whose rate the
        /// line sets, the others left as they are; done once that cost is paid or the project is
        /// complete, or with `up_to` as any line with one. Its amount is required. Absent: every cost.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resource: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tab: Option<Tab>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        amount: Option<Amount>,
        /// (466) `fund <project> [resource] [amount] up to N`, a repeatable project's line only: done once
        /// the project has completed N times this timeline, its rates, which the line takes over,
        /// ending with the N-th (`Run::project_until`). Absent for a line with no count.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        up_to: Option<UpTo>,
    },
    /// (509) `assign processors <tab> <N | all>, <tab> <N | all>...` (the day), two tabs or more:
    /// pools the listed tabs' processors with the free ones and gives each its share
    /// (`programs::shared_out`). One tab alone is [`Verb::AssignProcessors`].
    Assign { shares: Vec<Share> },
    /// (524) `var <NAME> = <value>`: free, as a note is: declares a program variable, its start value
    /// and so its type, (527) and how long its value lasts (`timeline var`, `forever var`). It stands at a program's top, above every other instruction
    /// (`programs::Block`), where the pointer never comes ([`Program::top`]).
    Var {
        name: String,
        value: VarValue,
        #[serde(default, skip_serializing_if = "is_default")]
        life: VarLife,
    },
    /// (328, 487) `<VAR> = ...` (the day, once per running processor): gives a program variable a number, a
    /// reading's value, itself plus, minus, times or over a number, or a name, as its type takes
    /// (docs/rules/programs-variables.md). JSON `variable`: a line's own `var` (its
    /// number's variable) shares the object.
    Set {
        #[serde(rename = "variable")]
        var: String,
        value: SetValue,
    },
    /// (496) `<NAME> = [<entry>, <entry>, ...]`: free, as a note is (no step, no outcome): a list,
    /// numbers or names all of one type, at least one, that belongs to the program it is written
    /// in, wherever it stands there. Only [`Op::Lookup`] reads it (`programs::lists`).
    List { name: String, entries: Vec<VarValue> },
    /// (496) `<VAR> = <LIST>[<key>]` (the day, once per running processor): gives a program
    /// variable the entry of its own program's list that the key counts to, from 1. No such entry
    /// leaves the variable as it was: failed.
    Lookup {
        #[serde(rename = "variable")]
        var: String,
        list: String,
        key: ListKey,
    },
    /// (463) `continue`: free, no outcome. Sends the pointer round the innermost `while` or
    /// `until done` around it (a `while` by its condition, an `until done` always on a fresh
    /// pass), or with none to the program's top ([`Program::top`]). A struct variant, so a stray key is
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
    /// A command line, `count` days, on `target` where the command takes one.
    pub fn command(command: impl Into<String>, target: Option<&str>, count: u32) -> Op {
        Op::fund_to(command, target, count, None)
    }

    /// A Fund command's line with its `up to rank`, if any. With [`Op::command`], the one place a
    /// command line is spelled out, so a new optional field is one edit here.
    pub fn fund_to(command: impl Into<String>, target: Option<&str>, count: u32, up_to_rank: Option<i32>) -> Op {
        Op::Command { command: command.into(), target: target.map(str::to_string), count, up_to_rank }
    }

    /// An `act` line with no `up to` and no resource: the one place a plain one is spelled out.
    pub fn act(verb: Verb, target: Option<&str>, tab: Option<Tab>, amount: Option<Amount>) -> Op {
        Op::Act { verb, target: target.map(str::to_string), resource: None, tab, amount, up_to: None }
    }

    /// (616) A line that loads a saved program or talent setup by its name, which a text variable may
    /// stand for ([`Entry::var`]).
    pub fn loads_name(&self) -> bool {
        matches!(self, Op::Act { verb: Verb::LoadProgram | Verb::LoadTalents, .. })
    }

    /// (487) The ideologies, resources and projects a line's target names, and which each is:
    /// where a variable of that type may stand.
    pub fn things(&self) -> Vec<(&str, Slot)> {
        match self {
            Op::Command { command, target: Some(t), .. } if command == FUND => vec![(t, Slot::Ideology)],
            Op::Command { target: Some(t), .. } => vec![(t, Slot::Resource)],
            Op::Act { verb: Verb::SetPads | Verb::SetMassDriver, target: Some(t), .. } => vec![(t, Slot::Resource)],
            // 663: not `reserve on`, whose word is no resource.
            Op::Act { verb: Verb::Reserve, target: Some(t), amount: Some(_), .. } => vec![(t, Slot::Resource)],
            // 560: each of its goods.
            Op::Act { verb: Verb::Prioritize, target: Some(t), .. } => {
                target_names(t).map(|x| (x, Slot::Resource)).collect()
            }
            // Alone, either: what it funds is the name's.
            Op::Act { verb: Verb::Fund, target: Some(t), resource: None, amount: None, up_to: None, .. } => {
                vec![(t, Slot::Fund)]
            }
            Op::Act { verb: Verb::Fund, target: Some(t), resource, .. } => {
                let mut out = vec![(t.as_str(), Slot::Project)];
                out.extend(resource.iter().map(|x| (x.as_str(), Slot::Resource)));
                out
            }
            _ => Vec::new(),
        }
    }

    /// Puts what `to` gives for each of [`Op::things`] in its place; `None` leaves it.
    pub fn map_things(&mut self, to: impl Fn(&str) -> Option<String>) {
        let put = |t: &mut String| {
            if let Some(x) = to(t) {
                *t = x;
            }
        };
        match self {
            Op::Command { target: Some(t), .. } => put(t),
            Op::Act { verb: Verb::SetPads | Verb::SetMassDriver, target: Some(t), .. } => put(t),
            Op::Act { verb: Verb::Reserve, target: Some(t), amount: Some(_), .. } => put(t),
            Op::Act { verb: Verb::Prioritize, target: Some(t), .. } => {
                *t = join_target(target_names(t).map(|x| to(x).unwrap_or_else(|| x.to_string())));
            }
            Op::Act { verb: Verb::Fund, target: Some(t), resource, .. } => {
                put(t);
                resource.iter_mut().for_each(put);
            }
            _ => {}
        }
    }

    /// A note or unparsed line: free, never runs, no outcome.
    pub fn is_text(&self) -> bool {
        matches!(self, Op::Note { .. } | Op::Unparsed { .. })
    }

    /// `continue`, `break`, `breakpoint`, (496) a list or (524) a `var` line: a free line with nothing
    /// to run, no goal and no outcome of its own.
    pub fn is_free_control(&self) -> bool {
        matches!(self, Op::Continue {} | Op::Break {} | Op::Breakpoint {} | Op::List { .. } | Op::Var { .. })
    }

    /// A block line: the lines one deeper under it are its body.
    pub fn opens_block(&self) -> bool {
        matches!(self, Op::If { .. } | Op::ElseIf { .. } | Op::Else {} | Op::While { .. } | Op::UntilDone {})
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
    /// `set pads <good> N` (569): exactly N pads carry the good, the extras on No cargo; with no
    /// target, `set pads all N`: the pads split over the goods, at most N each.
    SetPads,
    /// `prioritize <good>[, <good>...]` (560): those goods first in the loading priority, in the
    /// order written (the target their ids with `,` between).
    Prioritize,
    /// `run <building> <N | all>` (293): exactly N of it
    /// running, or all owned when N is more; 0 stops them.
    Run,
    /// `set mass driver <good>` (293): the good the Mass Driver carries (513: or `no cargo`).
    SetMassDriver,
    /// (663) `reserve <resource> <N | N%>`: what is kept of the resource from projects, Load Pads,
    /// the Mass Driver and CIPHER's Autopay (`modules::reserves`); `reserve on` and `reserve off`, the target that word and
    /// no amount: the switch for every reserve.
    Reserve,
    /// `focus <track>[, <track>...]` (293; 420: several, the target their ids
    /// with `,` between): ticks exactly those Earth Tech tracks, unticks the rest.
    Focus,
    /// `pick <part>` (293): takes that part of a "Pick one" row.
    Pick,
    /// `send science <N>%` (293): the Earth Tech funnel.
    SendScience,
    /// `load talents "<setup>"` (360): loads a saved talent setup, as the Cortex's Load button
    /// does.
    LoadTalents,
    /// `research <item>`.
    Research,
    /// `load "<program>" into <tab>`.
    LoadProgram,
    /// (410) `load {<line>; <line>} into <tab>`: inline lines, plain ones only (no block
    /// lines); `target` their text, `; ` between (`program_text::inline_lines` reads it). (491)
    /// Empty: clears the tab and sets its processors to 0.
    LoadInline,
    /// `assign processors <tab> N` (360: up to N, with spare processors only).
    AssignProcessors,
    /// `retire`: a voluntary retirement at the day's end.
    Retire,
    /// `fund <project> [N | max] [up to N]` (`max` is `Amount::All`): sets
    /// the project's daily rate on each of its costs, as the Projects panel does; done once
    /// the project is completed (466: a repeatable one, once this timeline, or N times). (470)
    /// `fund <project> <resource> <N | max>` sets that one cost's rate.
    Fund,
    /// (477) `pay atlas [N%]`: N% of new Insight goes to ATLAS until his price is met (at most
    /// 100); with no amount, all of it (the default).
    PayAtlas,
    /// (666) `pay cipher`: pays CIPHER's ransom, the whole price at once; done while one runs.
    PayCipher,
    /// (359) `set speed <speed | pause>`: the amount is the speed (1, 3, 10, 50, 200;
    /// 0 is `pause`). The clock is the client's: the engine only records that the line ran
    /// (`programs::speed_asked`); it changes no state of its own.
    SetGameSpeed,
}

/// (487) A [`Op::Command`] line's `command` for `fund <VARIABLE>` with a repeat count or `up to
/// rank`: its target is an ideology variable, and the row that runs is its ideology's Fund command
/// (`variables::named`). Without either, the line is [`Verb::Fund`]'s until it runs: the variable
/// may be a project's.
pub const FUND: &str = "fund";

/// Between the names of a line's target that holds several (420 `focus`, 560 `prioritize`).
const TARGET_SEP: char = ',';

/// The names a line's target holds, as written: the one place a several-name target is split.
pub fn target_names(target: &str) -> impl Iterator<Item = &str> {
    target.split(TARGET_SEP)
}

/// A line's target from the names it holds, in their order: [`target_names`] reads it back.
pub fn join_target<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> String {
    let mut out = String::new();
    for (i, name) in names.into_iter().enumerate() {
        if i > 0 {
            out.push(TARGET_SEP);
        }
        out.push_str(name.as_ref());
    }
    out
}

/// The first name a target holds twice.
pub fn repeated_name(target: &str) -> Option<&str> {
    let named: Vec<&str> = target_names(target).collect();
    named.iter().enumerate().find(|(i, x)| named[..*i].contains(x)).map(|(_, x)| *x)
}

/// (487) A program variable's type (docs/rules/programs-variables.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VarType {
    Number,
    Ideology,
    Resource,
    /// Ships are projects.
    Project,
    /// (616) The player's own words, or a saved program's or talent setup's name.
    Text,
}

impl VarType {
    /// Every type, in the panel's order.
    pub const ALL: &'static [VarType] =
        &[VarType::Number, VarType::Ideology, VarType::Resource, VarType::Project, VarType::Text];

    /// As the game writes it.
    pub fn word(self) -> &'static str {
        match self {
            VarType::Number => "number",
            VarType::Ideology => "ideology",
            VarType::Resource => "resource",
            VarType::Project => "project",
            VarType::Text => "text",
        }
    }

    /// With its article: `an ideology`.
    pub fn a(self) -> &'static str {
        match self {
            VarType::Number => "a number",
            VarType::Ideology => "an ideology",
            VarType::Resource => "a resource",
            VarType::Project => "a project",
            VarType::Text => "a text",
        }
    }
}

/// (524) Which program: a tab's, or one in the Library that no tab holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgramAt {
    Tab(u32),
    Library(u32),
}

/// (524) A program variable as a `var` line declares it: its start value and the program whose
/// line gives it (`programs::variables::walk`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    pub start: VarValue,
    pub by: ProgramAt,
    /// (527) How long its value lasts, from the same line.
    #[serde(default, skip_serializing_if = "is_default")]
    pub life: VarLife,
}

/// (527) How long a program variable's value lasts: to the run's end (`var`), the timeline's
/// (`timeline var`) or for good (`forever var`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VarLife {
    #[default]
    Run,
    Timeline,
    Forever,
}

impl VarLife {
    pub const ALL: &'static [VarLife] = &[VarLife::Run, VarLife::Timeline, VarLife::Forever];

    pub fn word(self) -> &'static str {
        match self {
            VarLife::Run => "run",
            VarLife::Timeline => "timeline",
            VarLife::Forever => "forever",
        }
    }

    /// What stands before a line's `var`, its space with it: nothing for a run's.
    pub fn lead(self) -> &'static str {
        match self {
            VarLife::Run => "",
            VarLife::Timeline => "timeline ",
            VarLife::Forever => "forever ",
        }
    }
}

/// (527) The last `var` line that declared a variable whose value the game holds (`Run.kept`): what
/// lasts with the value once no program declares it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    pub start: VarValue,
    #[serde(default, skip_serializing_if = "is_default")]
    pub life: VarLife,
    /// The program it stood in, by its name in the Library (a tab's letter for one never saved).
    pub by: String,
}

/// (487) A program variable's value, and so its type. JSON: a number as its decimal string
/// (`"3000.000000"`), a name under its type (`{"resource": "titanium"}`), (616) a text as it was typed
/// (`{"text": "Max ideology"}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum VarValue {
    Number(Fx),
    Named(Named),
    Text { text: String },
}

/// (616) A text as a line writes it: in straight quotes.
pub(crate) fn quoted(text: &str) -> String {
    format!("\"{text}\"")
}

/// (487) What a variable that isn't a number holds: a thing's id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Named {
    Ideology(String),
    Resource(String),
    Project(String),
}

impl Named {
    pub fn id(&self) -> &str {
        match self {
            Named::Ideology(id) | Named::Resource(id) | Named::Project(id) => id,
        }
    }
}

impl VarValue {
    pub fn kind(&self) -> VarType {
        match self {
            VarValue::Number(_) => VarType::Number,
            VarValue::Named(Named::Ideology(_)) => VarType::Ideology,
            VarValue::Named(Named::Resource(_)) => VarType::Resource,
            VarValue::Named(Named::Project(_)) => VarType::Project,
            VarValue::Text { .. } => VarType::Text,
        }
    }

    /// (616) A text.
    pub fn text(text: &str) -> VarValue {
        VarValue::Text { text: text.to_string() }
    }

    /// Its number, its thing's id or its text in quotes ([`Entry::describe`]).
    fn describe(&self) -> String {
        match self {
            VarValue::Number(n) => n.to_string(),
            VarValue::Named(n) => n.id().to_string(),
            VarValue::Text { text } => quoted(text),
        }
    }

    /// A value of type `kind` holding `id` (616: a text, those words); `None` for a number.
    pub fn named(kind: VarType, id: &str) -> Option<VarValue> {
        let id = id.to_string();
        Some(VarValue::Named(match kind {
            VarType::Number => return None,
            VarType::Ideology => Named::Ideology(id),
            VarType::Resource => Named::Resource(id),
            VarType::Project => Named::Project(id),
            VarType::Text => return Some(VarValue::Text { text: id }),
        }))
    }
}

/// (487) What goes where a line names a variable ([`Entry::uses`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Number,
    Ideology,
    Resource,
    Project,
    /// (616) A `load` or `load talents` line's name.
    Text,
    /// `fund X`, with nothing after it: an ideology or a project.
    Fund,
    /// Either side of a comparison of names or of an `=`: the line's own check decides.
    Any,
}

impl Slot {
    pub fn takes(self, kind: VarType) -> bool {
        match self {
            Slot::Number => kind == VarType::Number,
            Slot::Ideology => kind == VarType::Ideology,
            Slot::Resource => kind == VarType::Resource,
            Slot::Project => kind == VarType::Project,
            Slot::Text => kind == VarType::Text,
            Slot::Fund => matches!(kind, VarType::Ideology | VarType::Project),
            Slot::Any => true,
        }
    }

    /// With its article, as an error words it.
    pub fn words(self) -> &'static str {
        match self {
            Slot::Number => VarType::Number.a(),
            Slot::Ideology => VarType::Ideology.a(),
            Slot::Resource => VarType::Resource.a(),
            Slot::Project => VarType::Project.a(),
            Slot::Text => VarType::Text.a(),
            Slot::Fund => "an ideology or a project",
            Slot::Any => "a variable",
        }
    }
}

/// (328) What an `X = value` line gives its variable (no general expressions: Matt, Dec 10).
/// JSON: `{"number": "3000"}`, `{"reading": {"kind": "amount", "resource": "credits"}}`,
/// `{"add": "1"}` (`X = X + 1`), `{"sub": "1"}`, (607) `{"mul": "2"}`, `{"div": "3"}`, `{"name": "humanist"}`,
/// (616) `{"text": "build ships"}`. (487) The variable's type
/// decides what a resource's reading alone means: its amount, or the resource itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SetValue {
    Number(Fx),
    /// A reading's value now (another variable's too); one that reads nothing leaves the
    /// variable as it was, and the line fails.
    Reading(Reading),
    Add(Fx),
    Sub(Fx),
    Mul(Fx),
    /// By 0 a typed number is red (`check_line`); a variable at 0 fails the line as it runs.
    Div(Fx),
    /// (487) An ideology's or project's id.
    Name(String),
    /// (616) A text, as typed between its quotes.
    Text(String),
}

/// (496) Which entry an `X = LIST[key]` line takes, counted from 1: a whole number, or a reading's
/// value now (a number variable's too), rounded down. JSON as [`SetValue`]'s: `{"number": "2"}`,
/// `{"reading": {"kind": "run_number"}}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ListKey {
    Number(Fx),
    Reading(Reading),
}

/// (509) One tab's share on an [`Op::Assign`] line. JSON: `{"tab": 4, "amount": {"n": 1}}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Share {
    pub tab: Tab,
    pub amount: ShareAmount,
}

/// (509) How many processors a [`Share`] gives: a number (`{"n": 1}`), the number variable standing
/// for it (`{"var": "CREW"}`), or everything the line's numbers leave (`"all"`, one share at most).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareAmount {
    N(u32),
    Var(String),
    All,
}

impl ShareAmount {
    /// As a line writes it.
    pub fn text(&self) -> String {
        match self {
            ShareAmount::N(n) => crate::program_text::written_count(*n),
            ShareAmount::Var(v) => v.clone(),
            ShareAmount::All => "all".to_string(),
        }
    }
}

/// An `act` line's amount: `N` (`{"n": 3}`; for `set pads`, exactly N), (663) `N%` on a `reserve`
/// line that is a percent of storage (`{"percent": 20}`; `send science` and `pay atlas`, always a
/// percent, hold `N`), or `all`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Amount {
    N(u32),
    Percent(u32),
    All,
}

/// (466) A `fund` line's `up to`: a whole number (JSON `3`), or the program variable standing for it
/// (JSON `"SHIPS"`; the line's own `var` is its amount's), read when the line runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpTo {
    N(u32),
    Var(String),
}

impl UpTo {
    /// As a line writes it.
    pub fn text(&self) -> String {
        match self {
            UpTo::N(n) => crate::program_text::written_count(*n),
            UpTo::Var(v) => v.clone(),
        }
    }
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
    /// (487) The ideology, resource or project (its id) a variable alone on the left is compared
    /// with (`GOOD = titanium`; `value` is then 0), by `=` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// (616) The text a variable alone on the left is compared with (`GOAL = "build ships"`; `value`
    /// is then 0), by `=` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl Clause {
    /// `<reading> <cmp> <value>`, no `%`.
    pub fn new(reading: Reading, cmp: Cmp, value: Fx) -> Clause {
        Clause { reading, cmp, value, modulo: None, var: None, modulo_var: None, name: None, text: None }
    }

    /// (472) A yes-or-no reading ([`Reading::yes_no`]) that must be so (`= 1`) or not (`= 0`):
    /// the only two clauses one stands in.
    pub fn yes_no(reading: Reading, is: bool) -> Clause {
        Clause::new(reading, Cmp::Eq, if is { Fx::ONE } else { Fx::ZERO })
    }

    /// (472) A yes-or-no reading's clause as text, `reading` its reading's: the word alone, or
    /// `not` before it. `None` for any other reading.
    pub fn yes_no_text(&self, reading: String) -> Option<String> {
        if !self.reading.yes_no() {
            return None;
        }
        Some(match reading.rsplit_once(' ') {
            Some((name, word)) if self.value == Fx::ZERO => format!("{name} not {word}"),
            _ => reading,
        })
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
    /// clamp would leave it, `economy::read_by_programs`): not land or processors, which have readings
    /// of their own.
    Amount { resource: String },
    /// A capped resource's fill, or boredom's: its amount as a percent of
    /// its cap.
    Percent { resource: String },
    /// Processors the active buildings grant that no program holds: what
    /// `assign processors <tab> all` would add.
    FreeProcessors,
    /// (615) Processors the active buildings grant, on a program or free, less those CIPHER has
    /// hacked: the Resources panel's total (`programs::capacity`).
    TotalProcessors,
    /// (666) Processors CIPHER holds now (nothing before he is met).
    CipherProcessors,
    /// (666) Credits CIPHER's next ransom costs (0 once he is gone, or before he has noticed the player
    /// this timeline; nothing before he is met).
    CipherAsk,
    /// Land not built on.
    FreeLand,
    /// (664) Chorus Tech's cores left to spend (nothing until it is open).
    Cores,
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
    /// (483) The speculators on a traded good's market.
    Speculators { good: String },
    /// (306) Days until an adversary's next action (`speculators`, once the career has met them: their next wave; `atlas`, once he has noticed the player this timeline), or (666) the days left of CIPHER's ransom (0: none runs; nothing once he is gone).
    Countdown { adversary: String },
    /// (477) The Insight ATLAS still wants before his next action (nothing before he is met).
    AtlasAsk,
    /// (306) 1 when ATLAS's next action is `action` (`land_tax`, `grid_disruption`,
    /// `lunar_fracking`), else 0; nothing without Threat Forecasting this run.
    AtlasNext { action: String },
    /// (306, 483) 1 when `good` would get the most of the next speculator wave as it stands,
    /// else 0 (a wave too small to land: 0 for every good); nothing without Threat
    /// Forecasting this run.
    WaveTarget { good: String },
    /// (472, Matt) 1 when a research item is held this run or kept for good
    /// (`research::owned`), else 0, one not shown yet included. Yes or no ([`Reading::yes_no`]).
    Researched { research: String },
    /// (472) 1 when a project has been completed in its scope (`projects::completed`: this
    /// timeline, or ever for a `forever` one), else 0. Yes or no.
    Complete { project: String },
    /// (472) A repeatable project's completions in its scope: the count `fund ... up to N` reads.
    Completed { project: String },
    /// (328) A program variable's current value (`Run.variables`), opened with variables.
    Variable { name: String },
}

impl Reading {
    /// (666) One of CIPHER's, unsaid until he is met.
    pub fn is_ciphers(&self) -> bool {
        match self {
            Reading::CipherProcessors | Reading::CipherAsk => true,
            Reading::Countdown { adversary } => adversary == crate::modules::adversaries::CIPHER,
            _ => false,
        }
    }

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

    /// (472) Yes or no: its clause is the word alone (`foundation grant complete`) or with `not`,
    /// never a comparison ([`Clause::yes_no`]), and an `X = value` line can't take it.
    pub fn yes_no(&self) -> bool {
        matches!(self, Reading::Researched { .. } | Reading::Complete { .. })
    }

    /// May take `% N` (293): the three counts a program keeps time by.
    pub fn takes_modulo(&self) -> bool {
        matches!(self, Reading::RunDay | Reading::RunNumber | Reading::Timeline)
    }
}
