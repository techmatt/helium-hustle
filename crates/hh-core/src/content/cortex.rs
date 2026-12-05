//! The Cortex's content types (split from `content.rs`): its sectors, nodes, Grand
//! Theorems and the placeholder talent effects, from `cortex.json` and
//! `cortex_effects.json`.

use super::*;

/// The Cortex (docs/rules/cortex.md): its sectors, nodes and Grand Theorems, and the
/// one placeholder table of what each talent does.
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
/// rank), `gate` (a story gate) or `bridge` (joins two sectors).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Node,
    Split,
    End,
    Gate,
    Bridge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CortexNode {
    pub id: String,
    pub sector: String,
    pub kind: NodeKind,
    pub name: String,
    #[serde(default = "one")]
    pub ranks: u32,
    /// Prerequisites at full rank: any one opens it, or all when `all`; none, the core.
    #[serde(default)]
    pub req: Vec<String>,
    #[serde(default)]
    pub all: bool,
    /// A split socket's parts' names: one is picked.
    #[serde(default)]
    pub parts: Vec<String>,
    /// A gate's story beat.
    #[serde(default)]
    pub beat: Option<String>,
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theorem {
    pub id: String,
    pub name: String,
    pub sectors: Vec<String>,
    /// Axioms it costs.
    pub axioms: u32,
}

/// One talent's placeholder effect: the modifier `key` × (1 + `per_rank` × rank). Every
/// row says `"placeholder": true` (the content check holds it): real talents replace the table.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TalentEffect {
    pub talent: String,
    pub key: String,
    pub per_rank: Fx,
    /// A start-of-run talent's grant a rank: paid at each run's start and when bought,
    /// at most once a run (224). Absent for most.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub grant: Amounts,
    pub placeholder: bool,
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
