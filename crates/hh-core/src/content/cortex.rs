//! The Cortex's content types (split from `content.rs`): its sectors, nodes, Grand
//! Theorems and the talent effects, from `cortex.json` and `cortex_effects.json`.

use super::*;

/// The Cortex (docs/rules/cortex.md): its sectors, nodes and Grand Theorems, and the
/// one table of what each talent does.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cortex {
    pub sectors: Vec<CortexSector>,
    pub nodes: Vec<CortexNode>,
    pub theorems: Vec<Theorem>,
    /// From `cortex_effects.json`: every talent's effect (a node's, a split part's as
    /// `node#k`, a theorem's).
    pub effects: Vec<TalentEffect>,
    /// Each node's place in `nodes` by id, built at load: the tree's rules look nodes up
    /// often.
    #[serde(skip)]
    node_at: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CortexSector {
    pub id: String,
    pub name: String,
}

/// A node's kind: `node`, `split` (a "Pick one" socket), `end` (grants an Axiom at full
/// rank) or `bridge` (joins two sectors).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Node,
    Split,
    End,
    Bridge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CortexNode {
    pub id: String,
    pub sector: String,
    pub kind: NodeKind,
    /// Matt names talents; most are unnamed for now (266) and go by [`CortexNode::label`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default = "one")]
    pub ranks: u32,
    /// The lines drawn to it from nearer the core; none: it opens from the core. A bridge and
    /// the talent at each of its ends name each other. The rule reads [`CortexNode::near`].
    #[serde(default)]
    pub req: Vec<String>,
    /// Every talent a line joins it to, whichever is farther from the core: any one at full
    /// rank opens it (455). Its `req`, then those whose `req` names it (built at load).
    #[serde(skip)]
    pub near: Vec<String>,
    /// A split socket's parts' names (`null`: unnamed): one is picked.
    #[serde(default)]
    pub parts: Vec<Option<String>>,
    /// A split socket in a few words, as "waiting for you to choose ..." reads it ("a science
    /// talent", 598).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose: Option<String>,
    /// What messages call it: its name, or for an unnamed node its effect's text (built at load).
    #[serde(skip)]
    pub label: String,
    /// Each part's: its name, or its effect's text (built at load).
    #[serde(skip)]
    pub part_labels: Vec<String>,
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theorem {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its sectors: it costs one Axiom of each (270: Axioms are typed by branch).
    pub sectors: Vec<String>,
    /// Its name, or for an unnamed pair its sectors' ("Serenity + Logic"), built at load.
    #[serde(skip)]
    pub label: String,
}

/// One talent's effects (266, Matt's tree): its text, its terms and a start-of-run grant.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TalentEffect {
    pub talent: String,
    /// What it does, as the player reads it.
    pub text: String,
    pub effects: Vec<EffectTerm>,
    /// A start-of-run talent's grant a rank: paid at each run's start and when bought,
    /// at most once a run (224). Absent for most.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub grant: Amounts,
}

/// One term of a talent's effect. A modifier key (`content::MODIFIER_KEYS`) takes the factor
/// 1 + `per_rank` × rank; a talent key (`modules::cortex::TALENT_KEYS`) adds `per_rank` × rank
/// to a sum the rule naming it reads. With `decay_per_year` (a modifier key only), the added
/// part falls to that share of itself each year of a run that follows a retirement, and is
/// nothing in a run that doesn't (Epiphany).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectTerm {
    pub key: String,
    pub per_rank: Fx,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decay_per_year: Option<Fx>,
}

/// One row of `cortex.json`: a sector, a node or a Grand Theorem.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum CortexRow {
    Sector(CortexSector),
    Node(CortexNode),
    Theorem(Theorem),
}

impl Cortex {
    pub(super) fn from_rows(rows: Vec<CortexRow>, effects: Vec<TalentEffect>) -> Cortex {
        let mut c = Cortex { effects, ..Cortex::default() };
        for r in rows {
            match r {
                CortexRow::Sector(s) => c.sectors.push(s),
                CortexRow::Node(n) => c.nodes.push(n),
                CortexRow::Theorem(t) => c.theorems.push(t),
            }
        }
        c.node_at = c.nodes.iter().enumerate().map(|(i, n)| (n.id.clone(), i)).collect();
        for i in 0..c.nodes.len() {
            let n = &c.nodes[i];
            let out = c.nodes.iter().filter(|m| m.req.contains(&n.id) && !n.req.contains(&m.id)).map(|m| m.id.clone());
            let near = n.req.iter().cloned().chain(out).collect();
            c.nodes[i].near = near;
        }
        let text = |c: &Cortex, talent: &str| c.effect(talent).map_or_else(|| talent.to_string(), |e| e.text.clone());
        for i in 0..c.nodes.len() {
            let n = &c.nodes[i];
            let part_labels: Vec<String> = (0..n.parts.len())
                .map(|k| n.parts[k].clone().unwrap_or_else(|| text(&c, &format!("{}#{k}", n.id))))
                .collect();
            let label = match &n.name {
                Some(name) => name.clone(),
                None if n.kind == NodeKind::Split => format!("Pick one: {}", part_labels.join(" or ")),
                None => text(&c, &n.id),
            };
            let n = &mut c.nodes[i];
            n.label = label;
            n.part_labels = part_labels;
        }
        let sector_name = |c: &Cortex, s: &str| {
            c.sectors.iter().find(|x| x.id == s).map_or_else(|| s.to_string(), |x| x.name.clone())
        };
        for i in 0..c.theorems.len() {
            let t = &c.theorems[i];
            let label = match &t.name {
                Some(name) => name.clone(),
                None => t.sectors.iter().map(|s| sector_name(&c, s)).collect::<Vec<_>>().join(" + "),
            };
            c.theorems[i].label = label;
        }
        c
    }

    pub fn node(&self, id: &str) -> Option<&CortexNode> {
        self.node_at.get(id).map(|&i| &self.nodes[i])
    }

    pub fn theorem(&self, id: &str) -> Option<&Theorem> {
        self.theorems.iter().find(|t| t.id == id)
    }

    /// A talent's effect (`node`, `node#k` for a split's part, a theorem's id).
    pub fn effect(&self, talent: &str) -> Option<&TalentEffect> {
        self.effects.iter().find(|e| e.talent == talent)
    }
}
