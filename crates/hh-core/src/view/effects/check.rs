//! The check that the renderer knows every effect content names.

use super::keys::KEYS;
use super::*;

/// What content names that the renderer doesn't know: a modifier key or talent key with no
/// line, a flag that opens nothing it can name and isn't prose. Empty when every effect
/// renders (a test holds it: an unknown kind fails it rather than showing nothing).
pub fn unknown() -> Vec<String> {
    let c = content();
    let mut out = Vec::new();
    for key in crate::content::MODIFIER_KEYS {
        if key_line(key).is_none() {
            out.push(format!("modifier key {key:?} has no line"));
        }
        if key_line(key).is_some_and(|kl| kl.target.area().is_none_or(|a| !AREAS.contains(&a))) {
            out.push(format!("modifier key {key:?} has no card in Stats' Active modifiers"));
        }
    }
    for key in crate::modules::cortex::TALENT_KEYS {
        if !TALENT_KEYS.iter().any(|t| t.key == *key) {
            out.push(format!("talent key {key:?} has no line"));
        }
    }
    let mut flags: Vec<&str> = Vec::new();
    for u in &c.earth_tech {
        let parts = u.parts.iter().flatten().flat_map(|p| &p.effects);
        let addon = u.addon.iter().flat_map(|a| &a.effects);
        for e in u.effects.iter().chain(parts).chain(addon) {
            if let TechEffect::Flag { flag } = e {
                flags.push(flag);
            }
        }
    }
    for x in &c.research {
        for e in x.effects() {
            if let ResearchEffect::CareerFlag { flag } = e {
                flags.push(flag);
            }
        }
    }
    for p in &c.projects {
        for rw in &p.rewards {
            if let ProjectReward::Flag { flag, .. } = rw {
                flags.push(flag);
            }
        }
    }
    for f in flags {
        if !PROSE_FLAGS.contains(&f) && opened_by_flag(f).is_empty() {
            out.push(format!("flag {f:?} opens nothing the lines can name"));
        }
    }
    for t in &c.cortex.effects {
        for e in &t.effects {
            let known = if crate::content::MODIFIER_KEYS.contains(&e.key.as_str()) {
                key_line(&e.key).is_some()
            } else {
                TALENT_KEYS.iter().any(|x| x.key == e.key)
            };
            if !known {
                out.push(format!("talent {:?}: key {:?} has no line", t.talent, e.key));
            }
        }
    }
    for (b, kl) in KEYS.iter().filter_map(|kl| match kl.target {
        Output => Some((c.buildings.iter().any(|b| b.output_modifiers.iter().any(|x| x == kl.key)), kl)),
        Production => Some((c.resources.iter().any(|r| r.output_modifiers.iter().any(|x| x == kl.key)), kl)),
        _ => None,
    }) {
        // A derived target needs a building or resource listing the key, or it renders empty.
        let used = content_names_key(kl.key);
        if used && !b {
            out.push(format!("modifier key {:?}: no building or resource lists it", kl.key));
        }
    }
    // A command factor's line takes its command and resource from the `factors` row
    // (`Target::Factor`): every factor key's line is one, and each such key has one row.
    for cmd in &c.commands {
        for f in &cmd.factors {
            let line = KEYS.iter().chain(TALENT_KEYS).find(|x| x.key == f.key);
            if !line.is_some_and(|l| matches!(l.target, Factor)) {
                out.push(format!("command {:?}: factor {:?}'s line is not a factor line", cmd.id, f.key));
            }
        }
    }
    for kl in KEYS.iter().chain(TALENT_KEYS).filter(|kl| matches!(kl.target, Factor)) {
        let rows = c.commands.iter().flat_map(|cmd| &cmd.factors).filter(|f| f.key == kl.key).count();
        if rows != 1 {
            out.push(format!("factor line {:?}: {rows} command factors name it, not one", kl.key));
        }
    }
    out
}

/// Some content effect names modifier key `key`.
fn content_names_key(key: &str) -> bool {
    let c = content();
    let tech = c.earth_tech.iter().any(|u| {
        let parts = u.parts.iter().flatten().flat_map(|p| &p.effects);
        let addon = u.addon.iter().flat_map(|a| &a.effects);
        u.effects.iter().chain(parts).chain(addon).any(|e| matches!(e, TechEffect::Modifier { key: k, .. } if k == key))
    });
    let research = c.research.iter().any(|x| {
        x.effects().iter().any(|e| match e {
            ResearchEffect::Modifier { key: k, .. } => k == key,
            ResearchEffect::Modifiers { values } => values.contains_key(key),
            _ => false,
        })
    });
    let projects = c
        .projects
        .iter()
        .any(|p| p.rewards.iter().any(|rw| matches!(rw, ProjectReward::Modifier { key: k, .. } if k == key)));
    let talents = c.cortex.effects.iter().any(|t| t.effects.iter().any(|e| e.key == key));
    tech || research || projects || talents
}
