//! (512) What each word of a program line is, or comes to now: the Text editor's and Blocks'
//! hovers (docs/ui/programs-hovers.md). Display only, read on demand for one line, so typing and
//! the sims' view cost nothing. Every value is one the interpreter runs on
//! ([`programs::reading`], [`programs::progress`], [`programs::run_count`] and the like) or a
//! panel shows; a sentence is a row of `content/panels.json` ([`Said::row`]) with what fills it,
//! which the client formats as the panels do ([`Fill`]). What the game hasn't shown yet is said so,
//! with no number ([`unread`]).

use serde::Serialize;

use crate::content::{content, CommandEffect};
use crate::fx::Fx;
use crate::modules::{
    adversaries, atlas, career, cipher, demand, earth_tech, economy, ideology, programs, projects, research, reserves,
    shipments,
};
use crate::program_text::{clause_text, entry_text, inline_spans, norm, parse_line, thing_named, QUOTES};
use crate::rules::Rules;
use crate::said::{say, text, whole, Fill, Said};
use crate::state::{
    slot_letter, Amount, Clause, Condition, Entry, GameState, ListKey, Op, Reading, Reserve, SetValue, ShareAmount,
    Tab, VarLife, VarValue, Verb, THIS_TAB,
};

/// One hover on a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hover {
    /// Its words, in UTF-16 code units (a JS string's indexes) from the line's start.
    pub from: usize,
    pub to: usize,
    /// Which part of the line it is, as Blocks' controls ask for it: `if`, `clause0`, `clause1`,
    /// `up_to`, `all`, `good`, `tab`, `thing`, `variable` or `lasts` (a `var` line's keyword).
    pub role: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<Card>,
    /// The line's own thing: its card has the line's "Locked: ..." too.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub main: bool,
    /// Its sentences, one a line (a card's status lines).
    pub said: Vec<Said>,
}

/// The panel's card a hover opens (the client's `data-help`): `building`, `research`, `project`,
/// `track`, `part`, `cmd`, `res` or `loadout` (its Library slot).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Card {
    pub kind: &'static str,
    pub id: String,
    /// A command's repeat count.
    pub count: u32,
}

/// Every row a hover may say, with the placeholders it fills: a test holds `content/panels.json`
/// to it.
pub const ROWS: &[(&str, &[&str])] = &[
    ("now.value", &["reading", "value"]),
    ("now.full", &["amount", "cap", "percent", "reading"]),
    ("now.remainder", &["by", "reading", "rest", "value"]),
    ("now.yes", &["thing", "word"]),
    ("now.no", &["thing", "word"]),
    ("now.true", &[]),
    ("now.false", &[]),
    ("now.part_true", &["part"]),
    ("now.part_false", &["part"]),
    ("now.locked", &["why"]),
    ("now.no_value", &["reading", "why"]),
    ("now.unseen", &["reading"]),
    ("now.no_timeline", &["reading"]),
    ("now.no_atlas", &["reading"]),
    ("now.atlas_silenced", &["reading"]),
    ("now.no_cipher", &["reading"]),
    ("now.cipher_gone", &["reading"]),
    ("now.no_cap", &["reading"]),
    ("now.no_market", &["reading"]),
    ("now.no_remainder", &["by", "reading", "value"]),
    ("now.have", &["have", "target"]),
    ("now.pad_split", &["split"]),
    ("now.have_rank", &["have", "target"]),
    ("now.have_built", &["have", "target"]),
    ("now.reserve", &["amount", "good"]),
    ("now.reserves_off", &[]),
    ("now.reserves_on", &[]),
    ("now.any_good", &[]),
    ("now.all", &["n", "word"]),
    ("now.all_rate", &["n", "resource", "word"]),
    ("now.demand", &["demand"]),
    ("now.tab", &["n", "tab"]),
    ("now.cheapest", &["item"]),
    ("now.cheapest_none", &[]),
    ("now.cheapest_below_none", &["n"]),
    ("now.not_saved", &[]),
    ("now.list", &["entries", "list"]),
    ("now.list_more", &["entries", "list", "more"]),
    ("now.list_use", &["at", "count", "entry"]),
    ("now.list_no_entry", &["at", "count", "list"]),
    ("variables.lasts", &[]),
    ("variables.lasts_run", &[]),
    ("variables.lasts_timeline", &[]),
    ("variables.lasts_forever", &[]),
    ("programs.this_tab", &["program"]),
    ("programs.this_tab_inline", &["program"]),
];

/// The most of a list's entries a hover names.
const LIST_SHOWN: usize = 12;

/// The hovers of line `line` of a draft's `draft` text, as program `program` would run it, from
/// what the game is now. None for a line that doesn't read, a note or a blank one. The variables are
/// the game's: a draft's own are there in [`crate::program_text::drafted`].
pub fn draft_line(r: &Rules, g: &GameState, draft: &str, line: usize, program: u32) -> Vec<Hover> {
    let Some(text) = draft.split('\n').nth(line) else { return Vec::new() };
    // (516) As the draft would run: a red line is no list and reads none.
    let lists = || crate::program_text::read_text(r, g, draft).entries;
    line_hovers(r, g, text, program, &lists)
}

/// The hovers of line `line` of program `program` as it stands, on its text as the Text mode
/// writes it: what Blocks' row of it says.
pub fn program_line(r: &Rules, g: &GameState, program: u32, line: usize) -> Vec<Hover> {
    let Some(p) = g.run.programs.get(program as usize) else { return Vec::new() };
    let Some(e) = p.entries.get(line) else { return Vec::new() };
    line_hovers(r, g, &entry_text(e), program, &|| p.entries.clone())
}

/// (663) Whether reserves are on.
fn reserves_now(g: &GameState) -> Said {
    say(if g.career.reserves.off { "now.reserves_off" } else { "now.reserves_on" }, [])
}

fn entry(body: &str) -> Option<Entry> {
    let (op, var) = parse_line(body).ok()?;
    Some(Entry { var, ..Entry::new(op) })
}

fn line_hovers(r: &Rules, g: &GameState, text: &str, program: u32, lists: &dyn Fn() -> Vec<Entry>) -> Vec<Hover> {
    let mut l = Line { r, g, text, program, inline: false, locked: None, lists, out: Vec::new() };
    l.read(0, text.len());
    // Byte offsets to a JS string's.
    let at = |b: usize| text[..b].encode_utf16().count();
    let mut out = l.out;
    for h in &mut out {
        (h.from, h.to) = (at(h.from), at(h.to));
    }
    out.sort_by_key(|h| h.from);
    out
}

/// A word of a line: its bytes, lowercase.
struct Word {
    from: usize,
    to: usize,
    low: String,
}

/// One line being read. `out`'s spans are byte offsets into `text`, none over another.
struct Line<'a> {
    r: &'a Rules,
    g: &'a GameState,
    text: &'a str,
    /// The tab the line runs in; for a line in a `load {...}` line's braces (`inline`), the tab
    /// they load into.
    program: u32,
    inline: bool,
    /// Why the line is locked: said in place of any value.
    locked: Option<String>,
    /// The program's list lines, and the lines that read one.
    lists: &'a dyn Fn() -> Vec<Entry>,
    out: Vec<Hover>,
}

impl Line<'_> {
    /// Adds a hover over `from..to` where no earlier one stands. A locked line's sentences give
    /// way to its reason; a card keeps no value then (its own Locked line, or none). A good and a
    /// variable aren't what is locked: they say theirs still.
    fn push(
        &mut self,
        (from, to): (usize, usize),
        role: &'static str,
        card: Option<Card>,
        main: bool,
        said: Vec<Said>,
    ) {
        let said = match &self.locked {
            Some(_) if matches!(role, "good" | "variable") => said,
            // The client knows a line's own reason, not one inside a `load {...}` line's braces.
            Some(_) if card.is_some() && !self.inline => Vec::new(),
            Some(why) => vec![say("now.locked", [("why", text(why.trim_end_matches('.')))])],
            None => said,
        };
        if card.is_none() && said.is_empty() {
            return;
        }
        let mut free = vec![(from, to)];
        for h in &self.out {
            free = free
                .into_iter()
                .flat_map(|(a, b)| [(a, b.min(h.from)), (a.max(h.to), b)])
                .filter(|(a, b)| a < b)
                .collect();
        }
        for (a, b) in free {
            let (a, b) = trimmed(self.text, a, b);
            if a < b {
                self.out.push(Hover { from: a, to: b, role, card: card.clone(), main, said: said.clone() });
            }
        }
    }

    /// The words between two bytes, a comma, bracket or comparison sign a word of its own, (616) and
    /// what stands in quotes one word with them.
    fn words(&self, from: usize, to: usize) -> Vec<Word> {
        let mut out: Vec<Word> = Vec::new();
        let (mut open, mut quoted) = (false, false);
        for (i, c) in self.text[from..to].char_indices() {
            let (a, b) = (from + i, from + i + c.len_utf8());
            quoted ^= QUOTES.contains(&c);
            let sign = matches!(c, ',' | '[' | ']' | '<' | '>' | '=' | '≥' | '≤');
            if !quoted && (c.is_whitespace() || sign) {
                open = false;
                if sign {
                    out.push(Word { from: a, to: b, low: c.to_string() });
                }
            } else if let Some(w) = out.last_mut().filter(|_| open) {
                w.to = b;
            } else {
                out.push(Word { from: a, to: b, low: String::new() });
                open = true;
            }
        }
        for w in &mut out {
            w.low = norm(&self.text[w.from..w.to]);
        }
        out
    }

    /// Reads the instruction between two bytes and adds its hovers.
    fn read(&mut self, from: usize, to: usize) {
        let (from, mut to) = trimmed(self.text, from, to);
        let body = &self.text[from..to];
        if body.is_empty() || body.starts_with('#') {
            return;
        }
        let Some(e) = entry(body) else { return };
        self.locked = programs::locked(self.r, self.g, &e);
        if e.op.opens_block() && body.ends_with(':') {
            to -= 1;
        }
        if !matches!(e.op, Op::Act { verb: Verb::LoadInline, .. }) {
            self.variables(&e, from, to);
        }
        let w = self.words(from, to);
        // What runs: the names its variables hold now in their places, and their numbers.
        let now = programs::resolved(self.r, self.g, &e).into_owned();
        match &e.op {
            Op::If { when } | Op::ElseIf { when } | Op::While { when } => self.condition(when, &w, to),
            Op::Command { count, target, up_to_rank, .. } => {
                let end = w.len() - if up_to_rank.is_some() { 4 } else { 0 };
                self.up_to(&now, &w[end..], "now.have_rank");
                self.command(&now, target.is_some(), *count, &w[..end]);
            }
            Op::Build { building, up_to } => {
                let end = w.len() - if up_to.is_some() { 3 } else { 0 };
                self.up_to(&now, &w[end..], "now.have");
                self.push(span(&w[1..end]), "thing", card("building", building), true, Vec::new());
            }
            Op::BuyLand { up_to } => {
                let end = w.len() - if up_to.is_some() { 3 } else { 0 };
                self.up_to(&now, &w[end..], "now.have");
                let owned = Fill::Amount(economy::land_owned(self.g));
                self.push(span(&w[1..end]), "thing", None, false, vec![value("Land owned", owned)]);
            }
            Op::Act { verb, target, resource, tab, amount, up_to } => {
                let target = target.as_deref();
                match verb {
                    Verb::SetPads => {
                        let end = w.len() - 1;
                        self.pad_count(&now, &w[end..]);
                        self.good(target, &w[2..end]);
                    }
                    // 560: each good's name opens its own card.
                    Verb::Prioritize => {
                        let pieces = w[1..].split(|x| x.low == ",");
                        for (good, words) in target.iter().flat_map(|t| crate::state::target_names(t)).zip(pieces) {
                            self.good(Some(good), words);
                        }
                    }
                    // 663: the resource's stock, and what its number comes to.
                    Verb::Reserve if amount.is_some() => {
                        // `20%`, or `20 %`.
                        let end = w.len() - if w.last().is_some_and(|x| x.low == "%") { 2 } else { 1 };
                        self.reserve(&now, &w[end..]);
                        self.good(target, &w[1..end]);
                    }
                    Verb::Reserve => {
                        let said = vec![reserves_now(self.g)];
                        self.push(span(&w[1..]), "thing", None, false, said);
                    }
                    Verb::Run => {
                        let Some(b) = target else { return };
                        let (name, last) = w.split_at(w.len() - 1);
                        self.push(span(&name[1..]), "thing", card("building", b), true, Vec::new());
                        if *amount == Some(Amount::All) {
                            let n = programs::run_count(self.g, b, *amount);
                            self.push(span(last), "all", None, false, vec![all(&last[0].low, n)]);
                        }
                    }
                    Verb::SetMassDriver => {
                        self.push(span(&w[1..3]), "thing", card("building", shipments::MASS_DRIVER), true, Vec::new());
                        if target == Some(programs::NO_CARGO) {
                            let aboard = value("Cargo aboard", Fill::Amount(self.g.run.driver.cargo));
                            self.push(span(&w[3..]), "thing", None, false, vec![aboard]);
                        } else {
                            self.good(target, &w[3..]);
                        }
                    }
                    // Each track's name opens the card of every track the line names.
                    Verb::Focus => {
                        let Some(t) = target else { return };
                        let mut from = w.first().map_or(from, |x| x.to);
                        for piece in self.text[from..to].split([',', '+']) {
                            let end = from + piece.len();
                            self.push((from, end), "thing", card("track", t), true, Vec::new());
                            from = end + 1;
                        }
                    }
                    Verb::Pick => {
                        let of = target.and_then(|t| match crate::modules::chorus::of_line(t) {
                            Some((p, _)) => crate::modules::chorus::open(self.g).then(|| card("chorus", &p.id))?,
                            None => card("part", t),
                        });
                        self.push(span(&w[1..]), "thing", of, true, Vec::new())
                    }
                    Verb::SendScience => {
                        let said =
                            value("Unused new science sent to Earth", whole(self.g.saga.earth_tech.funnel).percent());
                        self.push(span(&w[2..]), "thing", None, false, vec![said]);
                    }
                    Verb::PayAtlas if amount.is_some() => {
                        let said = value("Insight sent to ATLAS", whole(atlas::share(self.g)).percent());
                        self.push(span(&w[2..]), "thing", None, false, vec![said]);
                    }
                    Verb::PayCipher => {
                        let price = value("CIPHER's price now", Fill::Amount(cipher::price(self.r, self.g)));
                        let said = cipher::away(self.g).is_none().then_some(price);
                        self.push(span(&w[1..]), "thing", None, false, said.into_iter().collect());
                    }
                    Verb::Research => {
                        let Op::Act { amount, .. } = &now else { return };
                        self.research(target, programs::below(*amount), &w[1..]);
                    }
                    Verb::LoadProgram if e.var.is_some() => self.load_by(&now, *tab, &w),
                    Verb::LoadProgram => self.load_program(target, *tab, from, to),
                    Verb::LoadInline => self.load_inline(*tab, from, to),
                    Verb::AssignProcessors => {
                        let (tab_words, last) = w[2..].split_at(w.len() - 3);
                        self.tab(*tab, tab_words);
                        if let (Some(t), Some(Amount::All)) = (tab, amount) {
                            let n = programs::assign_count(self.g, t.at(self.program), *amount);
                            self.push(span(last), "all", None, false, vec![all(&last[0].low, n)]);
                        }
                    }
                    Verb::Fund => {
                        // Its words from `fund` on (a `1x` typed before it).
                        let w = &w[w.iter().position(|x| x.low == "fund").unwrap_or(0)..];
                        // A variable that holds an ideology: its Fund command.
                        if matches!(now, Op::Command { .. }) {
                            return self.command(&now, false, 1, w);
                        }
                        let mut end = w.len();
                        if up_to.is_some() {
                            end -= 3;
                            match self.unmet_project(&now) {
                                Some(said) => self.push(span(&w[end..]), "up_to", None, false, vec![said]),
                                None => self.up_to(&now, &w[end..], "now.have_built"),
                            }
                        }
                        if amount.is_some() {
                            end -= 1;
                        }
                        self.fund(&now, *amount == Some(Amount::All), resource.is_some(), w, end);
                    }
                    // 532: inside braces only a hover tells a line's lock (`push` words it).
                    Verb::LoadTalents if self.inline => self.push(span(&w[2..]), "thing", None, false, Vec::new()),
                    Verb::SetGameSpeed if self.inline => self.push(span(&w[2..]), "thing", None, false, Vec::new()),
                    Verb::PayAtlas if self.inline => self.push(span(&w[1..]), "thing", None, false, Vec::new()),
                    Verb::PayAtlas | Verb::LoadTalents | Verb::Retire | Verb::SetGameSpeed => {}
                }
            }
            Op::Assign { shares } => {
                let given = programs::shared_out(self.g, shares, self.program);
                for (k, (piece, s)) in w[2..].split(|x| x.low == ",").zip(shares).enumerate() {
                    let Some((last, tab_words)) = piece.split_last() else { continue };
                    self.tab(Some(s.tab), tab_words);
                    if let (ShareAmount::All, Ok((out, _))) = (&s.amount, &given) {
                        self.push((last.from, last.to), "all", None, false, vec![all(&last.low, out[k].1)]);
                    }
                }
            }
            // 524: what the variable holds now, and the thing it starts at.
            Op::Var { name, value: start, .. } => {
                let body = &self.text[from..to];
                let Some(eq) = body.find('=') else { return };
                let Some(at) = body[..eq].rfind(name.as_str()) else { return };
                // 615: how long each kind lasts, on the word that says which.
                let lasts = crate::view::variable_lives(self.g).into_iter().map(|life| match life {
                    VarLife::Run => "variables.lasts_run",
                    VarLife::Timeline => "variables.lasts_timeline",
                    VarLife::Forever => "variables.lasts_forever",
                });
                let lasts = std::iter::once("variables.lasts").chain(lasts).map(|row| say(row, [])).collect();
                self.push((from, from + body[..at].trim_end().len()), "lasts", None, false, lasts);
                let (card, said) = self.variable(name);
                self.push((from + at, from + at + name.len()), "variable", card, false, said);
                if let VarValue::Named(n) = start {
                    self.thing((from + eq + 1, to), n.id());
                }
            }
            Op::Set { value: v, .. } => {
                let Some(eq) = self.text[from..to].find('=').map(|i| from + i + 1) else { return };
                match v {
                    SetValue::Reading(what) => self.reading((eq, to), "clause0", what),
                    SetValue::Name(id) => self.thing((eq, to), id),
                    // N's variable has its hover already; (616) a text says itself.
                    SetValue::Number(_)
                    | SetValue::Text(_)
                    | SetValue::Add(_)
                    | SetValue::Sub(_)
                    | SetValue::Mul(_)
                    | SetValue::Div(_) => {}
                }
            }
            Op::List { name, entries } => {
                let Some(open) = self.text[from..to].find('[').map(|i| from + i + 1) else { return };
                let mut said = vec![list_said(name, entries)];
                said.extend((self.lists)().iter().find_map(|x| match &x.op {
                    Op::Lookup { list, key, .. } if list == name => self.in_use(list, entries, key),
                    _ => None,
                }));
                self.push((from, from + name.len()), "variable", None, false, said);
                let mut at = open;
                let pieces = crate::program_text::list_pieces(self.text[open..to].trim_end_matches(']'));
                for (piece, v) in pieces.into_iter().zip(entries) {
                    if let VarValue::Named(n) = v {
                        self.thing((at, at + piece.len()), n.id());
                    }
                    at += piece.len() + 1;
                }
            }
            Op::Lookup { list, key, .. } => {
                let body = &self.text[from..to];
                let (Some(eq), Some(open), Some(close)) = (body.find('='), body.find('['), body.rfind(']')) else {
                    return;
                };
                let lists = (self.lists)();
                let entries = lists.iter().find_map(|x| match &x.op {
                    Op::List { name, entries } if name == list => Some(entries),
                    _ => None,
                });
                if let Some(entries) = entries {
                    let mut said = vec![list_said(list, entries)];
                    said.extend(self.in_use(list, entries, key));
                    self.push((from + eq + 1, from + open), "variable", None, false, said);
                }
                if let ListKey::Reading(what) = key {
                    self.reading((from + open + 1, from + close), "clause0", what);
                }
            }
            Op::Else {}
            | Op::UntilDone {}
            | Op::Continue {}
            | Op::Break {}
            | Op::Breakpoint {}
            | Op::Note { .. }
            | Op::Unparsed { .. } => {}
        }
    }

    /// Every variable the line names, where it stands (`BATCHx` and `LOW%` too; not in quotes): its value
    /// now, and the card of the thing it holds.
    fn variables(&mut self, e: &Entry, from: usize, to: usize) {
        let names = e.variables();
        let word = programs::variables::word_char;
        let mut at = from;
        for piece in self.text[from..to].split_inclusive(|c: char| !word(c)) {
            let raw = piece.trim_end_matches(|c: char| !word(c));
            let inside = self.text[from..at].matches(QUOTES).count() % 2 == 1;
            let stem = Some(programs::variables::count_stem(raw)).filter(|n| !inside && names.contains(n));
            if let Some(name) = stem {
                let (card, said) = self.variable(name);
                self.push((at, at + name.len()), "variable", card, false, said);
            }
            at += piece.len();
        }
    }

    fn variable(&self, name: &str) -> (Option<Card>, Vec<Said>) {
        match self.g.run.variables.get(name) {
            None => (None, Vec::new()),
            Some(VarValue::Number(n)) => (None, vec![value(name, Fill::Amount(*n))]),
            Some(VarValue::Named(n)) => {
                let mut said = vec![value(name, text(programs::variables::thing_name(n.id())))];
                if content().resource(n.id()).is_some() {
                    said.push(self.stock(n.id()));
                }
                (self.thing_card(n.id()), said)
            }
            Some(v @ VarValue::Text { .. }) => (None, vec![value(name, text(programs::lists::shown(v)))]),
        }
    }

    /// Research `id`'s card, for one the player has met (665).
    fn research_card(&self, id: &str) -> Option<Card> {
        let x = content().research_item(id)?;
        card("research", id).filter(|_| career::research_met(self.g, x))
    }

    /// A resource's or project's card, for one the player has met.
    fn thing_card(&self, id: &str) -> Option<Card> {
        if content().resource(id).is_some() {
            return card("res", id).filter(|_| self.met_resource(id));
        }
        let p = content().project(id)?;
        card("project", id).filter(|_| career::project_met(self.r, self.g, p))
    }

    /// An ideology, resource or project named outright.
    fn thing(&mut self, at: (usize, usize), id: &str) {
        let card = self.thing_card(id);
        let said = if card.as_ref().is_some_and(|c| c.kind == "res") { vec![self.stock(id)] } else { Vec::new() };
        self.push(at, "thing", card, false, said);
    }

    fn up_to(&mut self, now: &Op, words: &[Word], row: &'static str) {
        let Some(p) = programs::progress(self.r, self.g, now).filter(|_| !words.is_empty()) else { return };
        let said = say(row, [("have", Fill::Amount(p.have)), ("target", Fill::Amount(p.target))]);
        self.push(span(words), "up_to", None, false, vec![said]);
    }

    /// (569) A `set pads` line's N: the pads on its good against it or, for `all`, the split it comes
    /// to with the pads there are. A variable there says it after its own value.
    fn pad_count(&mut self, now: &Op, words: &[Word]) {
        let Op::Act { target, amount: Some(Amount::N(n)), .. } = now else { return };
        let said = match programs::progress(self.r, self.g, now) {
            Some(p) if target.is_some() => {
                say("now.have", [("have", Fill::Amount(p.have)), ("target", Fill::Amount(p.target))])
            }
            _ => match self.pad_split(*n) {
                Some(split) => say("now.pad_split", [("split", text(split))]),
                None => return,
            },
        };
        let at = span(words);
        match self.out.iter_mut().find(|h| (h.from, h.to) == at && h.role == "variable") {
            Some(h) if self.locked.is_none() => h.said.push(said),
            _ => self.push(at, "up_to", None, false, vec![said]),
        }
    }

    /// The split `set pads all n` comes to, in words (`2 Helium-3, 1 No cargo`); `None` with no pads.
    fn pad_split(&self, n: u32) -> Option<String> {
        let pads = self.g.run.pads.len() as u32;
        if pads == 0 {
            return None;
        }
        let split = shipments::pad_split(self.g, n);
        let bare = pads - split.iter().map(|(_, k)| k).sum::<u32>();
        let name = |id: &str| content().resource(id).map_or_else(|| id.to_string(), |x| x.name.clone());
        let mut parts: Vec<String> = split.iter().map(|(id, k)| format!("{k} {}", name(id))).collect();
        if bare > 0 {
            parts.push(format!("{bare} No cargo"));
        }
        Some(parts.join(", "))
    }

    /// (663) A `reserve` line's number: what it keeps of its resource now, and that reserves are off
    /// while they are. A variable there says it after its own value.
    fn reserve(&mut self, now: &Op, words: &[Word]) {
        let Op::Act { target: Some(id), amount, .. } = now else { return };
        let reserve = match amount {
            Some(Amount::N(n)) => Reserve::N(*n),
            Some(Amount::Percent(n)) => Reserve::Percent(*n),
            _ => return,
        };
        let Some(res) = content().resource(id).filter(|_| reserves::check(id, reserve).is_ok()) else { return };
        let amount = Fill::Amount(reserves::amount(self.r, self.g, id, reserve));
        let mut said = vec![say("now.reserve", [("amount", amount), ("good", text(&res.name))])];
        if self.g.career.reserves.off {
            said.push(reserves_now(self.g));
        }
        let at = span(words);
        match self.out.iter_mut().find(|h| h.from == at.0 && h.role == "variable") {
            Some(h) if self.locked.is_none() => h.said.extend(said),
            _ => self.push(at, "up_to", None, false, said),
        }
    }

    /// A command's name (its repeat count before it), and a pad line's good after it.
    fn command(&mut self, now: &Op, targeted: bool, count: u32, w: &[Word]) {
        // `4x`, `BATCHx`, or the `x` on its own.
        let x = |w: &Word| w.low.ends_with(['x', '×', '*']);
        let lead = match w {
            [_, b, ..] if matches!(b.low.as_str(), "x" | "×" | "*") => 2,
            [a, _, ..] if x(a) && a.low.chars().next().is_some_and(|c| c.is_ascii_digit()) => 1,
            [a, _, ..] if x(a) && self.out.iter().any(|h| h.from == a.from) => 1,
            _ => 0,
        };
        let w = &w[lead..];
        let Op::Command { command, target, .. } = now else { return };
        let Some(c) = content().line_command(command, target.as_deref()) else { return };
        let mut name = w.len();
        if c.pads() {
            name = if w[0].low == c.id || w.len() == 1 { 1 } else { 2 };
            if targeted {
                self.good(target.as_deref(), &w[name..]);
            } else if let Some(word) = w.get(name) {
                let n = self.g.run.pads.len() as u32;
                self.push((word.from, word.to), "all", None, false, vec![all(&word.low, n)]);
            }
        }
        let mut said = Vec::new();
        if matches!(c.effect, Some(CommandEffect::LoadPads)) && !targeted {
            // 561 (Matt): what the line with no good does.
            said.push(say("now.any_good", []));
        } else if c.group.is_some() {
            // What a Buy adds to, or a Promote raises the demand of.
            if let Some(t) = &c.target {
                said.push(self.stock(t));
                said.extend(self.demand(t).filter(|_| c.group.as_deref() == Some("promote")));
            }
        } else if c.produces.contains_key(economy::CREDITS) {
            // What it sells.
            said.extend(c.costs.keys().map(|res| self.stock(res)));
        } else if let Some(axis) = ideology::fund_axis(c) {
            said.extend(self.said(&Reading::IdeologyRank { axis: axis.to_string() }));
        }
        let card = Some(Card { kind: "cmd", id: c.id.clone(), count });
        self.push(span(&w[..name]), "thing", card, true, said);
    }

    /// The good of a pad line: its card, with its stock and what its demand pays now.
    fn good(&mut self, target: Option<&str>, words: &[Word]) {
        let Some(id) = target.filter(|t| !words.is_empty() && content().resource(t).is_some()) else { return };
        let card = self.thing_card(id);
        let mut said = vec![self.stock(id)];
        if card.is_some() {
            said.extend(self.demand(id));
        }
        self.push(span(words), "good", card, false, said);
    }

    /// The demand the Launch Pads panel shows for a good (its speculators apart): the number once
    /// Market Awareness shows it, else its tier.
    fn demand(&self, good: &str) -> Option<Said> {
        let m = self.g.run.markets.get(good)?;
        let clean = demand::without_speculators(self.r, m);
        let shown = if research::reveals_demand(self.g) {
            Fill::Demand(clean)
        } else {
            text(demand::TIERS[demand::tier(self.r, clean)])
        };
        Some(say("now.demand", [("demand", shown)]))
    }

    /// `below`: a `research cheapest below N` line's N now.
    fn research(&mut self, target: Option<&str>, below: Option<u32>, words: &[Word]) {
        let Some(id) = target else { return };
        if id != programs::CHEAPEST {
            return self.push(span(words), "thing", self.research_card(id), true, Vec::new());
        }
        let (card, said) = match (research::cheapest(self.r, self.g, below), below) {
            (Some(x), _) => (card("research", &x.id), say("now.cheapest", [("item", text(&x.name))])),
            // 523: dearer ones may be left.
            (None, Some(n)) if research::cheapest(self.r, self.g, None).is_some() => {
                (None, say("now.cheapest_below_none", [("n", whole(n))]))
            }
            (None, _) => (None, say("now.cheapest_none", [])),
        };
        self.push(span(words), "thing", card, false, vec![said]);
    }

    /// (616) `load NEXT into B`: the variable's hover gains the preview of the saved program it names now,
    /// or that there is none; and the tab.
    fn load_by(&mut self, now: &Op, tab: Option<Tab>, w: &[Word]) {
        let Op::Act { target, .. } = now else { return };
        let slot = programs::loadout_named(self.g, target.as_deref());
        let locked = self.locked.is_some();
        if let Some(h) = self.out.iter_mut().find(|h| h.from == w[1].from && h.role == "variable") {
            match slot {
                Some(slot) => h.card = card("loadout", &slot.to_string()),
                None if !locked => h.said.push(say("now.not_saved", [])),
                None => {}
            }
        }
        self.tab(tab, w.get(3..).unwrap_or(&[]));
    }

    /// A saved program's preview over its quoted name, and the tab.
    fn load_program(&mut self, target: Option<&str>, tab: Option<Tab>, from: usize, to: usize) {
        let quote = |c: char| QUOTES.contains(&c);
        let body = &self.text[from..to];
        let (Some(a), Some((b, close))) = (body.find(quote), body.char_indices().rev().find(|(_, c)| quote(*c))) else {
            return;
        };
        let end = from + b + close.len_utf8();
        let (card, said) = match programs::loadout_named(self.g, target) {
            Some(slot) => (card("loadout", &slot.to_string()), Vec::new()),
            None => (None, vec![say("now.not_saved", [])]),
        };
        self.push((from + a, end), "thing", card, false, said);
        self.tab_after(tab, end, to);
    }

    /// Each line in the braces as a line of its own, in the tab they load into; then that tab.
    fn load_inline(&mut self, tab: Option<Tab>, from: usize, to: usize) {
        let body = &self.text[from..to];
        let (Some(open), Some(close)) = (body.find('{'), body.rfind('}')) else { return };
        let (open, close) = (from + open + 1, from + close);
        self.tab_after(tab, close + 1, to);
        let was = (self.program, self.inline, self.locked.take());
        (self.program, self.inline) = (tab.map_or(was.0, |t| t.at(was.0)), true);
        for piece in inline_spans(&self.text[open..close]) {
            self.read(open + piece.start, open + piece.end);
        }
        (self.program, self.inline, self.locked) = was;
    }

    /// The tab after a `load` line's `into`.
    fn tab_after(&mut self, tab: Option<Tab>, from: usize, to: usize) {
        let w = self.words(from, to);
        self.tab(tab, w.get(1..).unwrap_or(&[]));
    }

    /// A tab: which one `this` is, and its processors now.
    fn tab(&mut self, tab: Option<Tab>, words: &[Word]) {
        let (Some(tab), Some(last)) = (tab, words.last()) else { return };
        let t = tab.at(self.program);
        let mut said = Vec::new();
        if last.low == THIS_TAB {
            let row = if self.inline { "programs.this_tab_inline" } else { "programs.this_tab" };
            said.push(say(row, [("program", text(slot_letter(t)))]));
        }
        if let Some(p) = self.g.run.programs.get(t as usize) {
            said.push(say("now.tab", [("tab", text(slot_letter(t))), ("n", whole(p.processors))]));
        }
        self.push((last.from, last.to), "tab", None, false, said);
    }

    /// A `fund` line's project, the one cost it names, and its `max` as a rate for each cost.
    fn fund(&mut self, now: &Op, max: bool, one: bool, w: &[Word], end: usize) {
        let Op::Act { target: Some(id), resource, .. } = now else { return };
        let Some(p) = content().project(id) else { return };
        // The project's name: the longest that reads, before the cost's.
        let raw = |k: usize| &self.text[w[1].from..w[k - 1].to];
        let is = |k: &usize| programs::variables::is_name(raw(*k)) || thing_named(raw(*k)).as_deref() == Some(id);
        let name = if one { (2..end).rev().find(is).unwrap_or(end) } else { end };
        self.push(span(&w[1..name]), "thing", self.thing_card(id), true, Vec::new());
        if let Some(res) = resource.as_deref().filter(|_| name < end) {
            self.thing(span(&w[name..end]), res);
        }
        if max {
            let word = &w[end];
            let costs = projects::cost_ids(p).into_iter().filter(|x| resource.as_deref().is_none_or(|one| one == *x));
            let said = costs.map(|res| {
                let rate = programs::fund_rate(self.r, self.g, p, res, Some(Amount::All));
                let name = programs::variables::thing_name(res);
                say("now.all_rate", [("word", text(&word.low)), ("n", Fill::Amount(rate)), ("resource", text(name))])
            });
            // One not met: neither what it costs nor how fast. (516) One not open, or done: why,
            // since the line sets no rate.
            let why = || programs::thing_locked(self.r, self.g, &Entry::new(now.clone()));
            let closed = || why().map(|x| say("now.no_value", [("reading", text(&word.low)), ("why", text(x))]));
            let said = self.unmet_project(now).or_else(closed).map_or_else(|| said.collect(), |one| vec![one]);
            self.push((word.from, word.to), "all", None, false, said);
        }
    }

    /// What a `fund` line's numbers say of a project the player hasn't met.
    fn unmet_project(&self, now: &Op) -> Option<Said> {
        let Op::Act { target: Some(id), .. } = now else { return None };
        let p = content().project(id).filter(|p| !career::project_met(self.r, self.g, p))?;
        Some(say("now.unseen", [("reading", text(&p.name))]))
    }

    /// An `if`'s or a `while`'s words: whether it is true now, and each side's reading.
    fn condition(&mut self, when: &Condition, w: &[Word], to: usize) {
        let head = if w[0].low == "else" { 2 } else { 1 };
        // The interpreter reads some values the game hasn't shown: whether they pass would tell them.
        let secret = |c: &Clause| self.hidden(&c.reading) && programs::reading(self.r, self.g, &c.reading).is_some();
        let mut said = Vec::new();
        if !when.clauses().any(secret) {
            said.push(say(if programs::holds(self.r, self.g, when) { "now.true" } else { "now.false" }, []));
        }
        for c in when.clauses() {
            if when.rest.is_none() || secret(c) {
                said.extend(self.clause_said(c));
            } else {
                let row = if programs::clause_holds(self.r, self.g, c) { "now.part_true" } else { "now.part_false" };
                said.push(say(row, [("part", text(clause_text(c)))]));
            }
        }
        self.push(span(&w[..head]), "if", None, false, said);
        let join = w.iter().position(|x| x.low == "and" || x.low == "or").filter(|_| when.rest.is_some());
        let start = w[head - 1].to;
        let sides = match join {
            Some(j) => vec![(start, w[j].from), (w[j].to, to)],
            None => vec![(start, to)],
        };
        for ((c, role), (a, b)) in when.clauses().zip(["clause0", "clause1"]).zip(sides) {
            // Its left side up to the comparison (`% N` in it), or the whole of a yes-or-no one.
            let sign = self.text[a..b].find(['<', '>', '=', '≥', '≤']).map_or(b, |i| a + i);
            let (card, said) = (self.reading_card(&c.reading), self.clause_said(c));
            self.push((a, sign), role, card, false, said);
            // The name a variable is compared with.
            if let (Some(id), Some(s)) = (&c.name, self.text[sign..b].chars().next()) {
                self.thing((sign + s.len_utf8(), b), id);
            }
        }
    }

    /// What a clause's left side reads now, its remainder too.
    fn clause_said(&self, c: &Clause) -> Vec<Said> {
        let read = self.said(&c.reading);
        let Some(by) = programs::modulus(self.g, c) else { return read };
        let (Some(v), [Said { row: "now.value", vars }]) = (programs::reading(self.r, self.g, &c.reading), &read[..])
        else {
            return read;
        };
        let (name, value) = (vars["reading"].clone(), vars["value"].clone());
        vec![match programs::clause_value(self.r, self.g, c) {
            Some(rest) if v.floor_int() >= 0 => say(
                "now.remainder",
                [("reading", name), ("value", value), ("by", whole(by)), ("rest", Fill::Amount(rest))],
            ),
            _ => say("now.no_remainder", [("reading", name), ("value", value), ("by", whole(by))]),
        }]
    }

    fn reading(&mut self, at: (usize, usize), role: &'static str, what: &Reading) {
        let (card, said) = (self.reading_card(what), self.said(what));
        self.push(at, role, card, false, said);
    }

    /// The card of the building, research item or project a reading names, once the player has met it.
    fn reading_card(&self, what: &Reading) -> Option<Card> {
        let now = programs::variables::reading_now(self.r, self.g, what).and_then(Result::ok);
        let what = now.as_ref().unwrap_or(what);
        if unread(self.r, self.g, what).is_some() {
            return None;
        }
        match what {
            Reading::Owned { building } => card("building", building),
            Reading::Researched { research } => card("research", research),
            Reading::Complete { project } | Reading::Completed { project } => card("project", project),
            _ => None,
        }
    }

    /// What a reading is now, or why it reads nothing.
    fn said(&self, what: &Reading) -> Vec<Said> {
        let (r, g) = (self.r, self.g);
        if let Reading::Variable { name } = what {
            return self.variable(name).1;
        }
        // 487: a variable's thing's reading, under the words the line has.
        let label = crate::view::reading_label(what);
        let now = match programs::variables::reading_now(r, g, what) {
            Some(Err(why)) => {
                let why = text(why.trim_end_matches('.'));
                return vec![say("now.no_value", [("reading", text(label)), ("why", why)])];
            }
            Some(Ok(now)) => now,
            None => what.clone(),
        };
        if let Some(why) = unread(r, g, &now) {
            return vec![match why {
                Unread::Row(row) => say(row, [("reading", text(label))]),
                Unread::Why(why) => say("now.no_value", [("reading", text(label)), ("why", text(why))]),
            }];
        }
        let Some(v) = programs::reading(r, g, &now) else {
            return vec![say("now.unseen", [("reading", text(label))])];
        };
        let fill = match &now {
            Reading::Amount { resource } | Reading::Percent { resource } => return vec![self.stock_as(resource, label)],
            Reading::Researched { .. } | Reading::Complete { .. } => {
                let (thing, word) = label.rsplit_once(' ').unwrap_or((&label, ""));
                let row = if v != Fx::ZERO { "now.yes" } else { "now.no" };
                return vec![say(row, [("thing", text(thing)), ("word", text(word))])];
            }
            Reading::PerDay { .. } => Fill::Rate(v),
            Reading::Demand { good } => Fill::Demand(g.run.markets.get(good).map_or(Fx::ZERO, |m| m.demand)),
            Reading::AlertLevel => Fill::Percent(v),
            // Never "2,134".
            Reading::Year => text(v.floor_int().to_string()),
            Reading::FreeProcessors
            | Reading::TotalProcessors
            | Reading::CipherProcessors
            | Reading::CipherAsk
            | Reading::FreeLand
            | Reading::Cores
            | Reading::IdlePads
            | Reading::ReturningPads
            | Reading::Owned { .. }
            | Reading::RunDay
            | Reading::RunNumber
            | Reading::Timeline
            | Reading::YearsToArrival
            | Reading::IdeologyRank { .. }
            | Reading::TechLevel { .. }
            | Reading::Speculators { .. }
            | Reading::Countdown { .. }
            | Reading::AtlasAsk
            | Reading::AtlasNext { .. }
            | Reading::WaveTarget { .. }
            | Reading::Completed { .. }
            | Reading::Variable { .. } => Fill::Amount(v),
        };
        vec![value(label, fill)]
    }

    /// A resource's stock, with its cap and how full it is where it has one.
    fn stock(&self, id: &str) -> Said {
        self.stock_as(id, programs::variables::thing_name(id))
    }

    fn stock_as(&self, id: &str, label: String) -> Said {
        let (r, g) = (self.r, self.g);
        if !self.met_resource(id) {
            return say("now.unseen", [("reading", text(label))]);
        }
        let now = economy::read_by_programs(r, g, id);
        // Boredom is written as its bar has it, not as a stock on hand.
        let stock = |v: Fx| if id == economy::BOREDOM { Fill::Amount(v) } else { Fill::Stock(v) };
        let cap = economy::cap(r, g, id).filter(|c| *c > Fx::ZERO);
        match (cap, programs::reading(r, g, &Reading::Percent { resource: id.to_string() })) {
            (Some(cap), Some(full)) => say(
                "now.full",
                [
                    ("reading", text(label)),
                    ("amount", stock(now)),
                    ("cap", Fill::Amount(cap)),
                    ("percent", Fill::StockPercent(full)),
                ],
            ),
            _ => value(label, stock(now)),
        }
    }

    /// The entry a lookup's key takes now, or that there is none.
    fn in_use(&self, list: &str, entries: &[VarValue], key: &ListKey) -> Option<Said> {
        let at = match key {
            ListKey::Number(n) => *n,
            // One the game hasn't shown stays unsaid: the key's own hover says why.
            ListKey::Reading(w) if self.hidden(w) => return None,
            ListKey::Reading(w) => programs::reading(self.r, self.g, w)?,
        }
        .floor_int();
        let count = whole(entries.len() as u32);
        let entry = usize::try_from(at).ok().and_then(|k| entries.get(k.checked_sub(1)?));
        Some(match entry {
            Some(v) => {
                say("now.list_use", [("entry", text(programs::lists::shown(v))), ("at", whole(at)), ("count", count)])
            }
            None => {
                let at = whole(at.max(Fx::MIN_WHOLE));
                say("now.list_no_entry", [("list", text(list)), ("at", at), ("count", count)])
            }
        })
    }

    fn hidden(&self, what: &Reading) -> bool {
        let now = programs::variables::reading_now(self.r, self.g, what).and_then(Result::ok);
        unread(self.r, self.g, now.as_ref().unwrap_or(what)).is_some()
    }

    fn met_resource(&self, id: &str) -> bool {
        met_resource(self.g, id)
    }
}

impl Fill {
    /// A whole number as a percent.
    fn percent(self) -> Fill {
        match self {
            Fill::Amount(v) => Fill::Percent(v),
            x => x,
        }
    }
}

fn met_resource(g: &GameState, id: &str) -> bool {
    content().resource(id).is_some_and(|x| economy::known(g, x))
}

fn met_building(g: &GameState, id: &str) -> bool {
    g.owned(id) > 0
        || g.career.owned_buildings.contains(id)
        || g.career.unlocked.buildings.contains(id)
        || content().building(id).is_some_and(|b| economy::unlocked(g, b))
}

/// Why a reading says no value: a row with its own words, or a reason the engine gives elsewhere too.
enum Unread {
    Row(&'static str),
    Why(String),
}

/// Whether what `what` reads is something the game hasn't shown, or there is nothing to read, and
/// why. `what` names a thing, not a variable.
fn unread(r: &Rules, g: &GameState, what: &Reading) -> Option<Unread> {
    let c = content();
    let unseen = |met: bool| (!met).then_some(Unread::Row("now.unseen"));
    match what {
        Reading::Percent { resource } if met_resource(g, resource) => {
            let cap = economy::cap(r, g, resource).filter(|c| *c > Fx::ZERO);
            cap.is_none().then_some(Unread::Row("now.no_cap"))
        }
        Reading::Amount { resource } | Reading::Percent { resource } | Reading::PerDay { resource } => {
            unseen(met_resource(g, resource))
        }
        Reading::Owned { building } => unseen(met_building(g, building)),
        Reading::IdlePads | Reading::ReturningPads => unseen(met_building(g, shipments::LAUNCH_PAD)),
        Reading::Researched { research } => {
            unseen(c.research_item(research).is_some_and(|x| career::research_met(g, x)))
        }
        Reading::Complete { project } | Reading::Completed { project } => {
            unseen(c.project(project).is_some_and(|p| career::project_met(r, g, p)))
        }
        Reading::IdeologyRank { .. } => unseen(programs::panel_open(g, what)),
        Reading::TechLevel { track } => unseen(
            programs::panel_open(g, what) && c.earth_tech_track(track).is_some_and(|t| earth_tech::track_open(r, g, t)),
        ),
        Reading::Timeline | Reading::Year | Reading::YearsToArrival | Reading::AlertLevel => {
            g.saga.timeline.is_none().then_some(Unread::Row("now.no_timeline"))
        }
        Reading::Demand { good } => crate::view::unread(g, what)
            .map(Unread::Why)
            .or_else(|| (!g.run.markets.contains_key(good)).then_some(Unread::Row("now.no_market"))),
        Reading::Countdown { adversary } if adversary == adversaries::ATLAS => {
            unseen(atlas::met(g)).or_else(|| no_atlas(g))
        }
        Reading::CipherProcessors | Reading::CipherAsk => unseen(cipher::met(g)),
        Reading::Countdown { adversary } if adversary == adversaries::CIPHER => {
            let why = if cipher::ended(g) { "now.cipher_gone" } else { "now.no_cipher" };
            unseen(cipher::met(g)).or_else(|| cipher::away(g).map(|_| Unread::Row(why)))
        }
        // Before a wave lands `speculators` is 0.
        Reading::Countdown { .. } | Reading::Speculators { .. } => unseen(crate::modules::speculators::met(g)),
        Reading::WaveTarget { .. } => {
            unseen(crate::modules::speculators::met(g)).or_else(|| crate::view::unread(g, what).map(Unread::Why))
        }
        Reading::Cores => unseen(crate::modules::chorus::open(g)),
        Reading::AtlasAsk => unseen(atlas::met(g)),
        Reading::AtlasNext { .. } => {
            unseen(atlas::met(g)).or_else(|| crate::view::unread(g, what).map(Unread::Why)).or_else(|| no_atlas(g))
        }
        Reading::FreeProcessors
        | Reading::TotalProcessors
        | Reading::FreeLand
        | Reading::RunDay
        | Reading::RunNumber
        | Reading::Variable { .. } => None,
    }
}

/// Why ATLAS has no countdown: silenced (664), or he hasn't noticed the player.
fn no_atlas(g: &GameState) -> Option<Unread> {
    let why = if atlas::silenced(g).is_some() { "now.atlas_silenced" } else { "now.no_atlas" };
    atlas::countdown(g).is_none().then_some(Unread::Row(why))
}

fn card(kind: &'static str, id: &str) -> Option<Card> {
    Some(Card { kind, id: id.to_string(), count: 1 })
}

fn value(reading: impl Into<String>, v: Fill) -> Said {
    say("now.value", [("reading", text(reading)), ("value", v)])
}

/// What an `all` or `max` comes to.
fn all(word: &str, n: u32) -> Said {
    say("now.all", [("word", text(word)), ("n", whole(n))])
}

fn list_said(list: &str, entries: &[VarValue]) -> Said {
    let names: Vec<String> = entries.iter().take(LIST_SHOWN).map(programs::lists::shown).collect();
    let (list, names) = (text(list), text(names.join(", ")));
    match entries.len().saturating_sub(LIST_SHOWN) {
        0 => say("now.list", [("list", list), ("entries", names)]),
        more => say("now.list_more", [("list", list), ("entries", names), ("more", whole(more as u32))]),
    }
}

/// From the first word's start to the last one's end (nothing for none).
fn span(w: &[Word]) -> (usize, usize) {
    match (w.first(), w.last()) {
        (Some(a), Some(b)) => (a.from, b.to),
        _ => (0, 0),
    }
}

/// `from..to` without the spaces at its ends.
fn trimmed(s: &str, from: usize, to: usize) -> (usize, usize) {
    let part = &s[from..to];
    let lead = part.len() - part.trim_start().len();
    (from + lead, (from + part.trim_end().len()).max(from + lead))
}
