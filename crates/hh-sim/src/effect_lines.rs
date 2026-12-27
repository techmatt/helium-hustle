//! `hh-sim effect-lines`: the effect lines the engine prints on each card, beside the
//! card's description, read from the content in one place (426: a prose pass checks "no
//! description repeats a printed effect line", docs/rulings/ui-cards.md, against this table
//! instead of reading `view::effects`). Projects, research, Earth Tech rows with their
//! parts and add-ons, Cortex talents and wave achievements; a building's lines depend on
//! the game (its count and bonuses) and are left out. A line is the engine's sentence when
//! it writes one (project rewards but daily production), else "Target: items" without the page's number
//! formatting. Display only.

use std::fmt::Write as _;

use hh_core::content::content;
use hh_core::view::effects::{self, EffectGroup, Form};

/// A number with its trailing zeros dropped ("1.25", "3").
pub(crate) fn num(x: hh_core::fx::Fx) -> String {
    let s = x.to_string();
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

/// A group as its card prints it: the engine's sentence, else "Target: items" (the items alone
/// with no target).
pub(crate) fn line(g: &EffectGroup) -> String {
    if let Some(s) = &g.sentence {
        return s.clone();
    }
    let t = num;
    // 495: no target, a production line ("+2 Science/day").
    if g.target.is_empty() {
        let signed = |x: hh_core::fx::Fx| if x.is_negative() { t(x) } else { format!("+{}", t(x)) };
        return g.items.iter().map(|i| format!("{} {}", signed(i.value), i.label)).collect::<Vec<_>>().join(", ");
    }
    let items: Vec<String> = g
        .items
        .iter()
        .map(|i| match i.form {
            Form::Name => i.label.clone(),
            Form::Pct => format!("{}% {}", t(i.value.mul_int(100)), i.label).trim_end().to_string(),
            Form::Add | Form::Num => format!("{} {}", t(i.value), i.label),
        })
        .collect();
    let when = g.when.as_ref().map_or(String::new(), |w| format!(" ({w})"));
    format!("{}: {}{when}", g.target, items.join(", "))
}

fn card(out: &mut String, id: &str, description: &str, groups: &[EffectGroup]) {
    let _ = writeln!(out, "{id}");
    if !description.is_empty() {
        let _ = writeln!(out, "  text: {description}");
    }
    for g in groups {
        let _ = writeln!(out, "  line: {}", line(g));
    }
}

pub fn run(r: &hh_core::Rules) -> String {
    let c = content();
    let mut out = String::new();
    out.push_str("# projects\n");
    for p in &c.projects {
        card(&mut out, &format!("projects:{}", p.id), &p.description, &effects::project(r, p));
    }
    out.push_str("# research\n");
    for x in &c.research {
        card(&mut out, &format!("research:{}", x.id), &x.description, &effects::research(x));
    }
    out.push_str("# earth tech\n");
    for t in &c.earth_tech {
        card(&mut out, &format!("earth_tech:{}", t.id), &t.description, &effects::tech(&t.effects, Some(&t.id)));
        for part in t.parts.iter().flatten() {
            let id = format!("earth_tech:{}.parts.{}", t.id, part.id);
            card(&mut out, &id, &part.description, &effects::tech(&part.effects, Some(&part.id)));
        }
        if let Some(a) = &t.addon {
            card(&mut out, &format!("earth_tech:{}.addon", t.id), &a.description, &effects::tech(&a.effects, None));
        }
    }
    out.push_str("# cortex talents (a rank's change)\n");
    for e in &c.cortex.effects {
        card(&mut out, &format!("cortex_effects:{}", e.talent), &e.text, &effects::talent(e));
    }
    out.push_str("# wave achievements\n");
    for w in &c.wave_achievements {
        card(&mut out, &format!("wave_achievements:{}", w.id), "", &effects::wave(w));
    }
    out
}
