//! The loadout library (the career's saved programs): save, load, rename, delete.

use crate::action::Action;
use crate::rules::Rules;
use crate::state::{slot_letter, Entry, GameState, Loadout, Program, Saved, StartupMissed, Verb};

/// A loadout name as kept: trimmed, not empty, at most `loadout_name_max`
/// characters.
fn loadout_name(r: &Rules, name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A loadout needs a name".to_string());
    }
    let max = r.p.programs.loadout_name_max;
    if name.chars().count() > max {
        return Err(format!("A loadout name is at most {max} characters"));
    }
    Ok(name.to_string())
}

fn loadout_mut(g: &mut GameState, loadout: u32) -> Result<&mut Loadout, String> {
    let n = g.career.library.len();
    g.career.library.get_mut(loadout as usize).ok_or_else(|| format!("Loadout {}: there are {n}", loadout + 1))
}

/// Saves a program's lines to the library: a new slot (`slot` `None`; 360: the library has
/// no cap) or over an existing one. A new save under a name the library holds replaces the
/// first loadout of that name in place (389), name included.
pub fn save_loadout(r: &Rules, g: &mut GameState, program: u32, slot: Option<u32>, name: &str) -> Result<(), String> {
    let name = loadout_name(r, name)?;
    let entries = g
        .run
        .programs
        .get(program as usize)
        .map(|p| p.entries.clone())
        .ok_or_else(|| format!("Program {}: there are {}", slot_letter(program), g.run.programs.len()))?;
    if entries.is_empty() {
        return Err(format!("Program {}: nothing to save", slot_letter(program)));
    }
    let slot = slot.or_else(|| g.career.library.iter().position(|l| l.name == name).map(|i| i as u32));
    let wrote = match slot {
        None => {
            g.career.library.push(Loadout::new(name, entries));
            g.career.library.len() as u32 - 1
        }
        Some(i) => {
            let l = loadout_mut(g, i)?;
            l.name = name;
            l.entries = entries;
            i
        }
    };
    // (395) The tab's lines are saved now: a program's `load` may replace them. (402) The
    // slot written is the tab's source.
    let p = &mut g.run.programs[program as usize];
    p.mark_saved();
    p.source = Some(wrote);
    p.inline = false;
    super::variables::refresh(r, g);
    Ok(())
}

/// Replaces a program's lines with a loadout's ([`super::set_program`]: what this run
/// hasn't unlocked yet loads, and is passed over free when run). (524) The variables its `var` lines
/// declare are read with it. This is the Library's Load, which replaces whatever the tab holds; a
/// program's `load` line asks [`super::load_blocked`] first, and a run's start [`load_startup`].
pub fn load_loadout(r: &Rules, g: &mut GameState, loadout: u32, program: u32) -> Result<(), String> {
    let l = loadout_mut(g, loadout)?.clone();
    // (487) A line whose variable has another type here loads as text, red.
    let entries = super::placed(r, g, program, &l.entries, Some(loadout))?;
    super::put_entries(g, program, &entries)?;
    // (395) Loaded lines are saved ones. (402) The loadout is the tab's source.
    g.run.programs[program as usize].mark_loaded(Some(loadout));
    if program == 0 {
        g.run.startup_missed = None;
    }
    super::variables::refresh(r, g);
    Ok(())
}

/// (667, display only) Why the startup program isn't in the first tab though this run's start was to load it:
/// the tab's unsaved edits hold it back still (`Program::startup_held`), or its lines could not go in and
/// nothing was loaded there since. `None` too once the tab holds it, or another program is marked.
pub fn startup_missed(r: &Rules, g: &GameState) -> Option<StartupMissed> {
    let (loadout, p) = (g.career.startup?, g.run.programs.first()?);
    g.run.startup_missed.filter(|why| match why {
        StartupMissed::Unsaved => p.startup_held && startup_blocked(r, g),
        StartupMissed::Refused => !super::holds_loadout(r, g, loadout, 0),
    })
}

/// (564, 573) After each player action `a`, on the run's first day (day 0): the run counts as begun
/// on the startup program (`Run::startup_loaded`) once the first tab holds it with no Text draft over
/// it, whatever step left it so (a save over it, its edits undone, a load, a new startup mark),
/// compared as a run's start does ([`load_startup`]). Only a load into the first tab (a "New game
/// from…" start's, which the page sends, too) or a change of the mark takes that back: an edit, or
/// (570) a load into another tab, says nothing of what the run began on.
pub fn settle_start(r: &Rules, g: &mut GameState, a: &Action) {
    if g.run.day != 0 {
        return;
    }
    let holds = super::meta_open(g)
        && g.run.programs.first().is_some_and(|p| !p.draft)
        && g.career.startup.is_some_and(|l| super::holds_loadout(r, g, l, 0));
    if holds {
        g.run.startup_loaded = true;
    } else if matches!(a, Action::LoadLoadout { program: 0, .. } | Action::SetStartup { .. }) {
        g.run.startup_loaded = false;
    }
}

/// (573) On the run's first day, what still lets it count, from where the player stands
/// ([`settle_start`]): with a startup program marked, `save_over` (the first tab's unsaved edits
/// saved over it, or it loaded there) or `load`; with none, `mark` (the first tab holds a saved
/// program), `mark_load` (another one is saved), `save_mark` (the first tab's lines, nothing
/// saved yet) or `write` (no lines there either).
pub fn first_day_step(r: &Rules, g: &GameState) -> &'static str {
    let first = g.run.programs.first();
    if g.career.startup.is_some() {
        return if first.is_some_and(Program::unsaved) { "save_over" } else { "load" };
    }
    let draft = first.is_some_and(|p| p.draft);
    if !draft && (0..g.career.library.len() as u32).any(|l| super::holds_loadout(r, g, l, 0)) {
        "mark"
    } else if !g.career.library.is_empty() {
        "mark_load"
    } else if draft || first.is_some_and(|p| !p.entries.is_empty()) {
        "save_mark"
    } else {
        "write"
    }
}

/// (564) The first tab's unsaved edits would keep the startup program from loading over them at the
/// next run's start ([`load_startup`]).
pub fn startup_blocked(r: &Rules, g: &GameState) -> bool {
    g.run.programs.first().is_some_and(|p| {
        p.unsaved() && (p.draft || !g.career.startup.is_some_and(|l| super::holds_loadout(r, g, l, 0)))
    })
}

/// A run's start (293): the startup program, once one is marked and Metaprogramming owned, loads
/// into the first tab as a program's `load` line would (549): never over unsaved edits
/// ([`Program::unsaved`]), which stay and run, the tab's light saying so (`Program::startup_held`);
/// one whose lines are the startup program's all the same, with no Text draft over them, is not held back. One the
/// tab can't take (a malformed line) loads nothing. Then every tab's variables are read, the kept tabs' too.
pub fn load_startup(r: &Rules, g: &mut GameState) {
    if let Some(loadout) = g.career.startup.filter(|_| super::meta_open(g)) {
        if g.run.programs.first().is_some_and(Program::unsaved) {
            // The tab stays, so its variables are declared before its lines are compared.
            super::variables::refresh(r, g);
            if startup_blocked(r, g) {
                g.run.programs[0].startup_held = true;
                g.run.startup_missed = Some(StartupMissed::Unsaved);
            } else {
                super::interpreter::held_source(r, g, &super::Loading::Library(loadout), 0);
                g.run.startup_loaded = true;
            }
        } else {
            let mut h = g.clone();
            if load_loadout(r, &mut h, loadout, 0).is_ok() {
                h.run.startup_loaded = true;
                *g = h;
            } else {
                g.run.startup_missed = Some(StartupMissed::Refused);
            }
        }
    }
    super::variables::refresh(r, g);
}

/// (410) Replaces a program's lines with inline lines (an inline `load {...} into` line),
/// checked as a Library load's are: saved lines (395), with no source, marked inline.
/// (491) No lines (`load {}`) clear the tab as an edit that empties it does (443, its undo
/// included) and free its processors.
pub fn load_inline(r: &Rules, g: &mut GameState, lines: &[Entry], program: u32) -> Result<(), String> {
    if lines.is_empty() {
        super::set_program(r, g, program, &[])?;
        return super::set_processors(g, program, 0);
    }
    let lines = &*super::placed(r, g, program, lines, None)?;
    super::put_entries(g, program, lines)?;
    g.run.programs[program as usize].mark_loaded(None);
    if program == 0 {
        g.run.startup_missed = None;
    }
    super::variables::refresh(r, g);
    Ok(())
}

/// Renames a saved program, (620) and the `load` lines that load it ([`Rename`]). A name another one has is
/// refused.
pub fn rename_loadout(r: &Rules, g: &mut GameState, loadout: u32, name: &str) -> Result<(), String> {
    let name = loadout_name(r, name)?;
    let was = loadout_mut(g, loadout)?.name.clone();
    if name == was {
        return Ok(());
    }
    let rename = Rename::of(g, Verb::LoadProgram, loadout, &name)?;
    loadout_mut(g, loadout)?.name.clone_from(&name);
    rename.lines(g);
    super::variables::renamed(g, &was, &name);
    // 524: other `load` lines may name it now.
    super::variables::refresh(r, g);
    Ok(())
}

/// (620) A saved program's or talent setup's new name, carried into the lines that load it by its old one: a
/// `load "<program>"` or `load talents "<setup>"` line, in a `load {...}` line's braces too. No edit of the
/// player's: every tab's saved lines change with its own, so none becomes unsaved, and no pointer moves.
pub struct Rename {
    verb: Verb,
    /// The library's names before it, in slot order.
    names: Vec<String>,
    at: u32,
    to: String,
}

impl Rename {
    /// Entry `at` of `verb`'s library named `to`, before it is; refused where another entry has that name.
    pub(crate) fn of(g: &GameState, verb: Verb, at: u32, to: &str) -> Result<Rename, String> {
        let (what, names): (_, Vec<String>) = if verb == Verb::LoadTalents {
            ("talent setup", g.career.talents.iter().map(|t| t.name.clone()).collect())
        } else {
            ("program", g.career.library.iter().map(|l| l.name.clone()).collect())
        };
        if names.iter().enumerate().any(|(i, n)| i != at as usize && n == to) {
            return Err(format!("Another saved {what} is already named \"{to}\"."));
        }
        Ok(Rename { verb, names, at, to: to.to_string() })
    }

    /// The new name, for a line of verb `verb` whose name `name` means the entry.
    fn name(&self, verb: Verb, name: &str) -> Option<String> {
        let means = || super::variables::name_among(self.names.iter().map(String::as_str), name.trim());
        (verb == self.verb && means() == Some(self.at)).then(|| self.to.clone())
    }

    /// Every line of the game that loads it: the saved programs', and each tab's, with those it was last
    /// saved with and those a clear took from it.
    pub(crate) fn lines(&self, g: &mut GameState) {
        let to = |verb: Verb, name: &str| self.name(verb, name);
        let put = |lines: &mut Vec<Entry>| crate::program_text::rename_lines(lines, &to);
        let base = |saved: &mut Saved| {
            if let Saved::Was(lines) = saved {
                put(lines);
            }
        };
        g.career.library.iter_mut().for_each(|l| put(&mut l.entries));
        for p in &mut g.run.programs {
            put(&mut p.entries);
            base(&mut p.saved);
            for c in &mut p.cleared {
                put(&mut c.entries);
                base(&mut c.saved);
            }
        }
        // (645) A line that broke is no changed line for it.
        for x in &mut g.run.today.broke.0 {
            crate::program_text::rename_lines(std::slice::from_mut(&mut x.2), &to);
        }
    }

    /// A draft's text, likewise.
    pub fn text(&self, text: &str) -> String {
        let to = |verb: Verb, name: &str| self.name(verb, name);
        let line = |l: &str| crate::program_text::with_names(l, &to).unwrap_or_else(|| l.to_string());
        text.split('\n').map(line).collect::<Vec<_>>().join("\n")
    }
}

/// (620) What the rename `a`, not applied yet, makes of a draft's text the page holds; `None` where it changes
/// nothing, is refused, or `a` is no rename.
pub fn renamed_draft(r: &Rules, g: &GameState, a: &Action, text: &str) -> Option<String> {
    r.apply(&mut g.clone(), a).ok()?;
    let (verb, at, name) = match a {
        Action::RenameLoadout { loadout, name } => (Verb::LoadProgram, *loadout, name),
        Action::RenameTalents { setup, name } => (Verb::LoadTalents, *setup, name),
        _ => return None,
    };
    let new = Rename::of(g, verb, at, name.trim()).ok()?.text(text);
    (new != text).then_some(new)
}

/// (620) The saved programs' slots in the order the Library and the `load` pickers list them: the startup
/// program, then by name, capitals aside, a number in it by its size. Display only: the slots stay as they are.
pub fn library_order(g: &GameState) -> Vec<u32> {
    let mut slots: Vec<u32> = (0..g.career.library.len() as u32).collect();
    slots.sort_by_cached_key(|&i| (g.career.startup != Some(i), name_key(&g.career.library[i as usize].name)));
    slots
}

/// A piece of a name, as [`library_order`] compares it: a number (its digits' count, then the digits, leading
/// zeros aside) or the text between two.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum NamePiece {
    Number(usize, String),
    Text(String),
}

fn name_key(name: &str) -> Vec<NamePiece> {
    let low = name.to_lowercase();
    let mut out = Vec::new();
    let mut rest = low.as_str();
    while let Some(first) = rest.chars().next() {
        let digit = first.is_ascii_digit();
        let end = rest.find(|c: char| c.is_ascii_digit() != digit).unwrap_or(rest.len());
        let (piece, after) = rest.split_at(end);
        out.push(if digit {
            let n = piece.trim_start_matches('0');
            NamePiece::Number(n.len(), n.to_string())
        } else {
            NamePiece::Text(piece.to_string())
        });
        rest = after;
    }
    out
}

/// Removes a loadout; later ones move up a slot.
pub fn delete_loadout(r: &Rules, g: &mut GameState, loadout: u32) -> Result<(), String> {
    loadout_mut(g, loadout)?;
    g.career.library.remove(loadout as usize);
    // The startup program (293): cleared with its slot, moved up with a later one.
    g.career.startup = match g.career.startup {
        Some(s) if s == loadout => None,
        Some(s) if s > loadout => Some(s - 1),
        s => s,
    };
    // (402) Each tab's source likewise, (443) its undoable clears' too.
    for source in g.run.programs.iter_mut().flat_map(Program::sources) {
        *source = match *source {
            Some(s) if s == loadout => None,
            Some(s) if s > loadout => Some(s - 1),
            s => s,
        };
    }
    super::variables::refresh(r, g);
    Ok(())
}

/// Replaces the whole library with `library` (344: the web client's copy kept outside the
/// save, so it carries across games). Each name is checked as a save's. The startup mark
/// stays on its slot while that slot is still held.
pub fn import_library(r: &Rules, g: &mut GameState, library: &[Loadout]) -> Result<(), String> {
    let mut kept = Vec::with_capacity(library.len());
    for l in library {
        kept.push(Loadout { name: loadout_name(r, &l.name)?, ..l.clone() });
    }
    g.career.startup = g.career.startup.filter(|&s| (s as usize) < kept.len());
    // (402) A tab's source follows its program by name into the new list, else is cleared.
    for source in g.run.programs.iter_mut().flat_map(Program::sources) {
        let name = source.and_then(|s| g.career.library.get(s as usize)).map(|l| l.name.clone());
        *source = name.and_then(|n| kept.iter().position(|l| l.name == n)).map(|i| i as u32);
    }
    g.career.library = kept;
    super::variables::refresh(r, g);
    Ok(())
}

/// Marks a saved program as the startup program (`None`: none), which loads into the first
/// tab at every run's start (293), unless the tab has unsaved edits (549). Needs Metaprogramming.
pub fn set_startup(g: &mut GameState, loadout: Option<u32>) -> Result<(), String> {
    if !super::meta_open(g) {
        return Err(format!("startup program: {}", super::META_LOCKED));
    }
    if let Some(l) = loadout {
        loadout_mut(g, l)?;
    }
    if g.career.startup != loadout {
        // (667) No run was to start with this one yet.
        g.run.startup_missed = None;
    }
    g.career.startup = loadout;
    Ok(())
}
