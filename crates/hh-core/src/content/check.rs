//! The content check (`Content::check`): every id a row names is real, and each row
//! carries only what its kind may (docs/rules/README.md, *Content*).

use super::*;

impl Content {
    /// Whether every id an event condition names (sub-objectives included) is real.
    pub(super) fn condition_ok(&self, c: &Condition) -> bool {
        match c {
            Condition::BuildingOwned { building, .. } => self.building(building).is_some(),
            Condition::ResearchCompleted { research } => self.research_item(research).is_some(),
            Condition::SceneCome { scene } => {
                use SceneTrigger as T;
                let known = |t: &T| matches!(t, T::Year { .. } | T::Scouts { .. } | T::AtlasMet);
                self.scenes.iter().any(|s| s.id == *scene && s.trigger.as_ref().map_or(s.act.is_some(), known))
            }
            Condition::AllOf { sub_objectives } => sub_objectives.iter().all(|s| self.condition_ok(&s.condition)),
            Condition::ShipmentCompleted { .. }
            | Condition::Immediate
            | Condition::IdeologyRankAny { .. }
            | Condition::FlagSet { .. }
            | Condition::Retirements { .. }
            | Condition::LaunchDemand { .. }
            | Condition::TradeCredits { .. }
            | Condition::ResearchCount { .. }
            | Condition::IdeologyRankEach { .. }
            | Condition::IdeologyRanksNow { .. }
            | Condition::LandOwned { .. }
            | Condition::CalendarYear { .. }
            | Condition::BattleWon
            | Condition::FleetShare { .. }
            | Condition::BoredomNearCap => true,
            Condition::RetirementNear { boredom_share } => *boredom_share > Fx::ZERO && *boredom_share <= Fx::ONE,
            Condition::EarthTech { tech } => self.earth_tech_any(tech).is_some(),
            Condition::ResourceHeld { resource, .. }
            | Condition::LaunchCargo { resource, .. }
            | Condition::LaunchFull { resource } => self.resource(resource).is_some(),
            Condition::ProjectCompleted { project } | Condition::ProjectEnabled { project } => {
                self.project(project).is_some()
            }
            Condition::IdeologyRank { axis, .. } => AXES.contains(&axis.as_str()),
            Condition::AdversaryPresent { adversary } => {
                crate::modules::adversaries::ADVERSARIES.contains(&adversary.as_str())
            }
            Condition::AdversaryHere { adversary, after } => {
                crate::modules::adversaries::ADVERSARIES.contains(&adversary.as_str())
                    && after.as_deref().is_none_or(|p| self.project(p).is_some())
            }
            Condition::QuestActive { quest } => self.is_chain_quest(quest),
            Condition::WaveWon { wave } => {
                (1..=crate::battle::shipped().cfg.waves.list.len()).contains(&(*wave as usize))
            }
            Condition::EarthBuilds { ship } => crate::battle::shipped().cfg.ship(ship).is_some(),
            Condition::QuestLaunches { .. }
            | Condition::TalentsSpent { .. }
            | Condition::ShipBuilt
            | Condition::ShipsOpen
            | Condition::BoredomRelieved { .. }
            | Condition::ProgramsSameDay { .. }
            | Condition::CreditsMade { .. }
            | Condition::BuildingsTotal { .. }
            | Condition::FullPads { .. }
            | Condition::ResearchDone { .. } => true,
            Condition::HandsFreeRun { parts } => {
                let nested = |c: &Condition| matches!(c, Condition::AllOf { .. } | Condition::HandsFreeRun { .. });
                !parts.is_empty() && parts.iter().all(|s| !nested(&s.condition) && self.condition_ok(&s.condition))
            }
        }
    }

    /// Ids unique across all content; every reference names something real.
    pub fn check(&self) -> Result<(), String> {
        let mut ids = BTreeSet::new();
        let all = self
            .resources
            .iter()
            .map(|r| &r.id)
            .chain(self.buildings.iter().map(|b| &b.id))
            .chain(self.commands.iter().map(|b| &b.id))
            .chain(self.command_groups.iter().map(|b| &b.id))
            .chain(self.research.iter().map(|b| &b.id))
            .chain(self.events.iter().map(|b| &b.id))
            .chain(self.projects.iter().map(|b| &b.id))
            .chain(self.achievements.iter().map(|b| &b.id))
            .chain(self.achievement_rows.iter().map(|b| &b.id))
            .chain(self.wave_achievements.iter().map(|b| &b.id))
            .chain(self.earth_tech.iter().map(|b| &b.id))
            .chain(self.earth_tech.iter().flat_map(|b| b.parts.iter().flatten().map(|p| &p.id)))
            .chain(self.earth_tech_tracks.iter().map(|b| &b.id))
            .chain(self.cortex.nodes.iter().map(|b| &b.id))
            .chain(self.cortex.theorems.iter().map(|b| &b.id))
            .chain(self.chorus_tech.iter().map(|b| &b.id));
        for id in all {
            if !ids.insert(id.as_str()) {
                return Err(format!("content: duplicate id {id:?}"));
            }
        }
        let mut errors = Vec::new();
        let mut need = |ok: bool, what: String| {
            if !ok {
                errors.push(what);
            }
        };
        self.check_buildings(&mut need);
        self.check_upkeep_order(&mut need);
        self.check_commands(&mut need);
        self.check_research(&mut need);
        self.check_events(&mut need);
        self.check_projects(&mut need);
        self.check_achievements(&mut need);
        self.check_flags(&mut need);
        self.check_nav(&mut need);
        self.check_acts(&mut need);
        self.check_engine_ids(&mut need);
        self.check_earth_tech(&mut need);
        self.check_scenes(&mut need);
        self.check_cortex(&mut need);
        self.check_chorus(&mut need);
        let r = crate::modules::earth_tech::EARTH_TECH_POINTS;
        need(self.resource(r).is_some(), format!("engine resource {r:?} missing from content"));
        if errors.is_empty() {
            Ok(())
        } else {
            Err(format!("content: {}", errors.join("; ")))
        }
    }

    /// (604) The pay order: rows numbered from 1, each building with upkeep in it once, no other.
    fn check_upkeep_order(&self, need: &mut impl FnMut(bool, String)) {
        let numbered = self.upkeep_order.iter().zip(1..).all(|(x, n)| x.row == n);
        need(numbered, "upkeep_order: rows are not numbered 1, 2, ...".into());
        let mut listed: Vec<&str> = self.upkeep_order.iter().flat_map(|x| &x.buildings).map(String::as_str).collect();
        let mut paid: Vec<&str> =
            self.buildings.iter().filter(|b| !b.upkeep.is_empty()).map(|b| b.id.as_str()).collect();
        listed.sort_unstable();
        paid.sort_unstable();
        let what = format!("upkeep_order: lists {listed:?}, the buildings with upkeep are {paid:?}");
        need(listed == paid, what);
    }

    /// Resources and buildings.
    fn check_buildings(&self, need: &mut impl FnMut(bool, String)) {
        let res = |r: &str| self.resource(r).is_some();
        let modifier = |k: &str| MODIFIER_KEYS.contains(&k);
        let axis = |a: &str| AXES.contains(&a);
        let req = |r: &Requirement| r.ids_ok(self);
        for x in &self.resources {
            need(
                x.output_modifiers.iter().all(|k| modifier(k)),
                format!("resource {:?}: unknown output modifier", x.id),
            );
            need(x.ideology.as_deref().is_none_or(axis), format!("resource {:?}: unknown ideology", x.id));
        }
        for b in &self.buildings {
            let w = format!("building {:?}", b.id);
            for r in b.cost.keys().chain(b.produces.keys()).chain(b.upkeep.keys()) {
                need(res(r), format!("{w} names unknown resource {r:?}"));
            }
            for (r, _) in b.produces.iter().filter(|(r, _)| b.upkeep.contains_key(*r)) {
                need(false, format!("{w} both makes and uses {r:?}"));
            }
            need(req(&b.requires), format!("{w}: bad requires"));
            need(b.ideology.as_deref().is_none_or(axis), format!("{w}: unknown ideology"));
            need(b.output_modifiers.iter().all(|k| modifier(k)), format!("{w}: unknown modifier"));
            need(b.cost_modifiers.iter().all(|k| modifier(k)), format!("{w}: unknown cost modifier"));
            need(b.cost_scaling >= Fx::ONE, format!("{w}: cost_scaling below 1"));
            for t in &b.talent_rates {
                let key = crate::modules::cortex::TALENT_KEYS.contains(&t.key.as_str());
                need(key, format!("{w}: talent rate {:?} is no talent key", t.key));
                let fits = match t.on {
                    RateOn::Output => res(&t.resource) && !b.upkeep.contains_key(&t.resource),
                    RateOn::Upkeep => b.upkeep.contains_key(&t.resource),
                };
                need(fits, format!("{w}: talent rate {:?} names a resource it can't act on", t.key));
            }
            for e in &b.effects {
                if let BuildingEffect::Grant { resource: r, .. } | BuildingEffect::Store { resource: r, .. } = e {
                    need(res(r), format!("{w} effect names unknown resource {r:?}"));
                }
            }
        }
    }

    /// Commands and their groups.
    fn check_commands(&self, need: &mut impl FnMut(bool, String)) {
        let res = |r: &str| self.resource(r).is_some();
        let modifier = |k: &str| MODIFIER_KEYS.contains(&k);
        let axis = |a: &str| AXES.contains(&a);
        let req = |r: &Requirement| r.ids_ok(self);
        for c in &self.commands {
            let w = format!("command {:?}", c.id);
            need(c.ideology.as_deref().is_none_or(axis), format!("{w}: unknown ideology"));
            for r in c.costs.keys().chain(c.produces.keys()) {
                need(res(r), format!("{w} names unknown resource {r:?}"));
            }
            need(req(&c.requires), format!("{w}: bad requires"));
            // 398: each factor names a key its kind reads (a talent's sum for `extra` and
            // `cut`, a modifier otherwise), a resource unless it is on boredom, and one kind and
            // resource once (each is applied once, so their order never matters).
            for (i, f) in c.factors.iter().enumerate() {
                let key_ok = match f.on {
                    FactorOn::Extra | FactorOn::Cut => crate::modules::cortex::TALENT_KEYS.contains(&f.key.as_str()),
                    _ => modifier(&f.key),
                };
                need(key_ok, format!("{w}: factor key {:?} is unknown for {:?}", f.key, f.on));
                need(
                    (f.on == FactorOn::Boredom) == f.resource.is_none() && f.resource.as_deref().is_none_or(res),
                    format!("{w}: factor {:?} names a bad resource", f.key),
                );
                let twice = c.factors[..i].iter().any(|x| x.on == f.on && x.resource == f.resource);
                need(!twice, format!("{w}: two {:?} factors on {:?}", f.on, f.resource));
            }
            // 351: a grouped row names a group, and a resource as its target, once in it.
            match (&c.group, &c.target) {
                (None, None) => {}
                (Some(g), Some(t)) => {
                    need(self.command_group(g).is_some(), format!("{w}: unknown command group {g:?}"));
                    need(res(t), format!("{w}: target {t:?} is no resource"));
                    let rows = self.commands.iter().filter(|x| x.group == c.group && x.target == c.target).count();
                    need(rows == 1, format!("{w}: target {t:?} twice in group {g:?}"));
                    // The target is what the row acts on: a Promote's good, else what it produces.
                    let acts_on = match &c.effect {
                        Some(CommandEffect::Promote { good }) => good == t,
                        _ => c.produces.contains_key(t),
                    };
                    need(acts_on, format!("{w}: target {t:?} is not what the row promotes or produces"));
                }
                _ => need(false, format!("{w}: a group and a target go together")),
            }
            match &c.effect {
                Some(CommandEffect::Promote { good }) => need(res(good), format!("{w}: unknown good")),
                Some(CommandEffect::Fund { axis: a }) => need(axis(a), format!("{w}: unknown axis")),
                Some(CommandEffect::Overclock { target, .. }) => need(
                    self.buildings.iter().any(|b| b.category == *target),
                    format!("{w}: overclock target {target:?} is no building category"),
                ),
                Some(CommandEffect::WarnEarth { alert }) => {
                    need(*alert > Fx::ZERO, format!("{w}: its alert must be above 0"))
                }
                _ => {}
            }
        }
        for g in &self.command_groups {
            let rows = self.commands.iter().filter(|x| x.group.as_deref() == Some(g.id.as_str())).count();
            need(rows > 0, format!("command group {:?} has no row", g.id));
        }
    }

    /// Research.
    fn check_research(&self, need: &mut impl FnMut(bool, String)) {
        let res = |r: &str| self.resource(r).is_some();
        let research = |r: &str| self.research_item(r).is_some();
        let modifier = |k: &str| MODIFIER_KEYS.contains(&k);
        for r in &self.research {
            let w = format!("research {:?}", r.id);
            need(r.requires.as_deref().is_none_or(research), format!("{w}: bad requires"));
            need(r.visible_when.ids_ok(self), format!("{w}: bad visible_when"));
            need(r.reveal_when.ids_ok(self), format!("{w}: bad reveal_when"));
            if let Some(ResearchEffect::All { effects }) = &r.effect {
                // No career flag inside: buying, Kept and the flag lookups read a flag only
                // as a row's whole effect (`modules::research`).
                need(
                    !effects.is_empty()
                        && !effects
                            .iter()
                            .any(|e| matches!(e, ResearchEffect::All { .. } | ResearchEffect::CareerFlag { .. })),
                    format!("{w}: an `all` holds plain effects, at least one, no career flag"),
                );
            }
            for e in r.effects() {
                match e {
                    ResearchEffect::CommandCostOverride { command, resource, .. } => {
                        need(self.command(command).is_some() && res(resource), format!("{w}: bad override"))
                    }
                    ResearchEffect::Modifiers { values } => need(
                        !values.is_empty() && values.keys().all(|k| modifier(k)),
                        format!("research {:?}: unknown modifier", r.id),
                    ),
                    ResearchEffect::Modifier { key, .. } => {
                        need(modifier(key), format!("{w}: unknown modifier {key:?}"))
                    }
                    ResearchEffect::BuildingOutputAdd { building, resource, .. } => {
                        let makes = self.building(building).is_some_and(|b| b.produces.contains_key(resource));
                        need(makes, format!("{w}: {building:?} doesn't make {resource:?}"));
                    }
                    ResearchEffect::BuildingScale { building, value } => need(
                        self.building(building).is_some() && *value > Fx::ZERO,
                        format!("{w}: building_scale needs a known building and a positive value"),
                    ),
                    ResearchEffect::BuildingCostAdd { buildings, resource, value } => need(
                        !buildings.is_empty()
                            && buildings.iter().all(|b| self.building(b).is_some())
                            && res(resource)
                            && *value > Fx::ZERO,
                        format!("{w}: building_cost_add: known buildings, a resource, a positive value"),
                    ),
                    ResearchEffect::Cores { amount } => {
                        need(*amount > 0 && r.lasts_timeline, format!("{w}: cores need an amount and lasts_timeline"))
                    }
                    _ => {}
                }
            }
        }
    }

    /// Quests and events.
    fn check_events(&self, need: &mut impl FnMut(bool, String)) {
        let res = |r: &str| self.resource(r).is_some();
        let quest = |q: &str| self.is_chain_quest(q);
        for e in &self.events {
            let w = format!("event {:?}", e.id);
            match &e.trigger {
                Trigger::QuestComplete { quest: q } => {
                    need(quest(q), format!("{w}: trigger names unknown quest {q:?}"))
                }
                Trigger::Flag { beside: q, .. } => need(quest(q), format!("{w}: trigger beside unknown quest {q:?}")),
                Trigger::Fell { after: q } => need(quest(q), format!("{w}: trigger after unknown quest {q:?}")),
                _ => {}
            }
            need(
                e.category == "story" || e.category == "side" || e.category == "ongoing",
                format!("{w}: bad category {:?}", e.category),
            );
            // Sub-objectives latch only on the chain's active quest.
            need(
                !(e.is_side() && matches!(e.condition, Condition::AllOf { .. })),
                format!("{w}: a side quest can't be all_of"),
            );
            need(self.condition_ok(&e.condition), format!("{w}: condition names something unknown"));
            for u in &e.unlocks {
                need(u.ids_ok(self), format!("{w}: bad unlock"));
            }
            // A quest's reward line lists only what completing it grants, so it may have none.
            let mechanics_ok = if !e.is_one_off() {
                !e.goal.is_empty() && e.reward != "None." && e.summary.is_empty() && e.effect.is_empty()
            } else {
                e.goal.is_empty() && e.reward.is_empty()
            };
            need(
                mechanics_ok,
                format!("{w}: a quest has a goal and maybe a reward, never \"None.\" (no summary or effect)"),
            );
            // One text per purpose (Matt, 141): every quest tells a story (and has no `body`),
            // and may have a payoff; a shown one-off has a `body` or, only when `once`, a
            // `story` (its popup reads it), never both; a silent one has neither. No panel is empty.
            let story_ok = if e.is_one_off() {
                let texts = usize::from(!e.body.is_empty()) + usize::from(!e.story.is_empty());
                e.payoff.is_empty() && (e.story.is_empty() || e.once) && texts == usize::from(!e.silent)
            } else {
                e.body.is_empty() && !e.story.trim().is_empty()
            };
            need(
                story_ok,
                format!(
                    "{w}: a quest has a story and no body; a shown one-off a body or (when once) a story, not both"
                ),
            );
            let panels_ok = [&e.story, &e.payoff].iter().all(|t| {
                t.is_empty() || crate::content::panels(t).len() == t.lines().filter(|l| l.trim() == "--").count() + 1
            });
            need(panels_ok, format!("{w}: an empty story or payoff panel"));
            need(!e.once || e.is_one_off(), format!("{w}: once is for one-off events"));
            let modifier_ok = !e.is_one_off()
                || !e.unlocks.iter().any(|u| {
                    matches!(
                        u,
                        Unlock::Modifier { .. }
                            | Unlock::TalentPoints { .. }
                            | Unlock::BoredomCap { .. }
                            | Unlock::FirstFullLaunch { .. }
                            | Unlock::KeepResearch { .. }
                            | Unlock::StartWith { .. }
                    )
                });
            need(
                modifier_ok,
                format!(
                    "{w}: modifier, talent_points, boredom_cap, first_full_launch, keep_research and start_with unlocks are a quest's (read while completed)"
                ),
            );
            need(
                !e.unlocks.iter().any(|u| matches!(u, Unlock::RelieveBoredom { .. })),
                format!("{w}: relieve_boredom is an on_complete (once)"),
            );
            need(
                e.after_quest.as_ref().is_none_or(|q| self.event(q).is_some_and(Event::is_chain)),
                format!("{w}: after_quest names no chain quest"),
            );
            need(
                !e.is_card() || (e.is_one_off() && e.once && !e.silent),
                format!("{w}: a new system's card is a shown one-off, once a career"),
            );
            need(!e.is_card() || e.shows.is_some(), format!("{w}: a card has a picture (shows)"));
            if let Some(s) = &e.shows {
                need(e.is_one_off(), format!("{w}: shows is for one-off events"));
                need(self.nav.iter().any(|t| t.id == s.panel), format!("{w}: shows no nav tile"));
                let named = |id: &str| panel_texts().iter().any(|p| p.id == format!("adversaries.name_{id}"));
                need(
                    (s.panel == "adversaries") == s.adversary.is_some()
                        && s.adversary
                            .as_deref()
                            .is_none_or(|a| crate::modules::adversaries::ADVERSARIES.contains(&a) && named(a)),
                    format!("{w}: shows an adversary, named in panels.json, on the adversaries panel only"),
                );
                need(
                    (s.panel == "earth_lab") != s.tracks.is_empty()
                        && s.tracks.iter().all(|t| self.earth_tech_tracks.iter().any(|x| x.id == *t)),
                    format!("{w}: shows Earth Tech tracks on the earth_lab panel only"),
                );
                need(!s.ships || s.panel == "projects", format!("{w}: shows ships on the projects panel only"));
            }
            need(!e.skips_earlier || e.is_chain(), format!("{w}: skips_earlier is a chain quest's"));
            if let Some(p) = &e.picture {
                let slug =
                    !p.is_empty() && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
                need(!e.is_one_off() && slug, format!("{w}: picture is a file stem, on quests"));
            }
            let grants = |us: &[Unlock]| {
                us.iter()
                    .all(|u| matches!(u, Unlock::Grant { resource, amount } if res(resource) && *amount > Fx::ZERO))
            };
            let completes = e.on_complete.iter().all(|u| match u {
                Unlock::RelieveBoredom { amount } => *amount > Fx::ZERO,
                _ => grants(std::slice::from_ref(u)),
            });
            need(
                completes && (e.on_complete.is_empty() || !e.is_one_off()),
                format!("{w}: on_complete takes grants and relieve_boredom, on quests"),
            );
            if let Some(goods) = &e.pad_goods {
                need(e.is_chain() && !goods.is_empty() && goods.iter().all(|g| res(g)), format!("{w}: bad pad_goods"));
            }
        }
    }

    /// Projects.
    fn check_projects(&self, need: &mut impl FnMut(bool, String)) {
        let res = |r: &str| self.resource(r).is_some();
        let bld = |b: &str| self.building(b).is_some();
        let modifier = |k: &str| MODIFIER_KEYS.contains(&k);
        for p in &self.projects {
            let w = format!("project {:?}", p.id);
            need(p.costs.keys().all(|r| res(r)), format!("{w}: unknown cost resource"));
            need(p.repeat.as_ref().is_none_or(|x| x.cost_growth >= Fx::ONE), format!("{w}: cost_growth below 1"));
            need(
                p.fund_days.is_none_or(|d| d > 0 && p.costs.contains_key("credits")),
                format!("{w}: fund_days needs a day or more and a cost in credits"),
            );
            need(
                self.condition_ok(&p.unlock) && !matches!(p.unlock, Condition::AllOf { .. }),
                format!("{w}: bad unlock"),
            );
            // A Ships-group row (299): one warship reward, repeatable at a flat price, or the
            // one-off AEGIS.
            need(
                p.group.as_deref().is_none_or(|g| g == SHIPS_GROUP)
                    && (!p.is_ship()
                        || (p.rewards.len() == 1
                            && matches!(p.rewards[0], ProjectReward::Ship { .. })
                            && p.scope == Scope::Timeline
                            && p.repeat.as_ref().is_none_or(|x| x.cost_growth == Fx::ONE))),
                format!("{w}: group is `ships`: one ship reward, timeline scope, no cost growth"),
            );
            need(
                p.story.as_ref().is_some_and(|s| !s.is_empty()) == p.is_ship(),
                format!("{w}: a ship has its `story`, and no other project does"),
            );
            for reward in &p.rewards {
                match reward {
                    ProjectReward::Modifier { key, .. } => need(modifier(key), format!("{w}: unknown modifier")),
                    ProjectReward::StartingBuildings { buildings } => {
                        need(buildings.keys().all(|b| bld(b)), format!("{w}: unknown building"))
                    }
                    ProjectReward::BoredomModifiers { command_boredom, .. } => {
                        need(command_boredom.keys().all(|c| self.command(c).is_some()), format!("{w}: unknown command"))
                    }
                    ProjectReward::StartingResearch { research } => need(
                        !research.is_empty() && research.iter().all(|x| self.research_item(x).is_some()),
                        format!("{w}: unknown research"),
                    ),
                    ProjectReward::ResearchDiscount { mult, category } => need(
                        *mult > Fx::ZERO
                            && *mult <= Fx::ONE
                            && category.as_ref().is_none_or(|c| self.research.iter().any(|x| x.category == *c)),
                        format!("{w}: research_discount mult outside (0, 1] or unknown category"),
                    ),
                    ProjectReward::LandOwnedAdd { share } => {
                        need(*share > Fx::ZERO, format!("{w}: land_owned_add needs a positive share"))
                    }
                    ProjectReward::ProducePerDay { resource, amount } => {
                        // `economy::as_produced` reads the first maker's modifiers, so all
                        // makers must share them.
                        let mut makers = self.buildings.iter().filter(|b| b.produces.contains_key(resource));
                        let first = makers.next();
                        let alike = first.is_some_and(|a| {
                            makers.all(|b| b.category == a.category && b.output_modifiers == a.output_modifiers)
                        });
                        need(
                            alike && *amount > Fx::ZERO,
                            format!(
                                "{w}: produce_per_day needs a positive amount of a resource buildings make, all with the same category and output_modifiers"
                            ),
                        )
                    }
                    // 666: and one that says nothing of them before Chorus Tech (`projects::unsaid`), or
                    // an adversary's, whose card doesn't name them (`effects::project_now`).
                    ProjectReward::Cores { amount } => need(
                        *amount > 0
                            && p.scope == Scope::Timeline
                            && p.repeat.is_none()
                            && (p.act3 || matches!(p.unlock, Condition::AdversaryHere { .. })),
                        format!(
                            "{w}: cores need an amount and an act3 or adversary's project of the timeline's, done once"
                        ),
                    ),
                    // 666: a fixed amount is given once: a project that doesn't repeat.
                    ProjectReward::GiveOnce { resource, amount } => need(
                        res(resource) && *amount > Fx::ZERO && p.repeat.is_none(),
                        format!("{w}: give_once needs a known resource, a positive amount and a project done once"),
                    ),
                    ProjectReward::EarthTechOnce { amount, .. } => need(
                        *amount > Fx::ZERO && p.repeat.is_none(),
                        format!("{w}: earth_tech_once needs a positive amount and a project done once"),
                    ),
                    ProjectReward::FixedCreditsPerDay { amount } => need(
                        *amount > Fx::ZERO && p.repeat.is_none(),
                        format!("{w}: fixed_credits_per_day needs a positive amount and a project done once"),
                    ),
                    ProjectReward::WeakenCipher { part, of } => need(
                        *part > 0 && part <= of && p.scope == Scope::Timeline,
                        format!("{w}: weaken_cipher needs a part of its `of`, and a project of the timeline's"),
                    ),
                    ProjectReward::EarthTechPerDay { track, amount } => need(
                        self.earth_tech_track(track).is_some() && *amount > Fx::ZERO,
                        format!("{w}: earth_tech_per_day needs a known track and a positive amount"),
                    ),
                    ProjectReward::EarthResearchPerDay { amount } => {
                        need(*amount > Fx::ZERO, format!("{w}: earth_research_per_day needs a positive amount"))
                    }
                    ProjectReward::FocusAdd { amount } => need(
                        *amount > Fx::ZERO && *amount <= Fx::ONE,
                        format!("{w}: focus_add needs an amount above 0, at most 1"),
                    ),
                    ProjectReward::Ship { ship } => need(
                        crate::battle::shipped().cfg.ship(ship).is_some(),
                        format!("{w}: ship {ship:?} is not a battle config ship type"),
                    ),
                    ProjectReward::DemandMult { good, value } => need(
                        res(good) && *value > Fx::ZERO,
                        format!("{w}: demand_mult needs a known good and a positive value"),
                    ),
                    ProjectReward::DemandNudge { amount } => {
                        need(*amount > Fx::ZERO, format!("{w}: demand_nudge needs a positive amount"))
                    }
                    ProjectReward::StartingResources { resources } => need(
                        !resources.is_empty() && resources.iter().all(|(r, v)| res(r) && *v > Fx::ZERO),
                        format!("{w}: starting_resources needs known resources and positive amounts"),
                    ),
                    ProjectReward::CommandCosts { command, costs } => need(
                        self.command(command).is_some()
                            && !costs.is_empty()
                            && costs.iter().all(|(r, v)| res(r) && *v > Fx::ZERO),
                        format!("{w}: command_costs needs a known command, known resources and positive amounts"),
                    ),
                    ProjectReward::ReplaceCommand { command, costs, produces } => need(
                        self.command(command)
                            .is_some_and(|c| costs.keys().eq(c.costs.keys()) && produces.keys().eq(c.produces.keys()))
                            && costs.values().chain(produces.values()).all(|v| *v > Fx::ZERO),
                        format!("{w}: replace_command needs a known command, its own resources and positive amounts"),
                    ),
                    ProjectReward::SellExcess { resource, credits } => need(
                        res(resource) && *credits > Fx::ZERO,
                        format!("{w}: sell_excess needs a known resource and a positive price"),
                    ),
                    _ => {}
                }
            }
        }
    }

    /// The achievements grid (282): every entry in a known row, every row's entries
    /// together in file order, every resource known, every reward sound.
    fn check_achievements(&self, need: &mut impl FnMut(bool, String)) {
        let res = |r: &str| self.resource(r).is_some();
        let modifier = |k: &str| MODIFIER_KEYS.contains(&k);
        for a in &self.achievements {
            let w = format!("achievement {:?}", a.id);
            need(self.achievement_row(&a.row).is_some(), format!("{w}: unknown row {:?}", a.row));
            let mut names: Vec<&String> = Vec::new();
            match &a.condition {
                AchievementCondition::ProducedInRun { resource, .. } => names.push(resource),
                AchievementCondition::ShippedInADay { good, .. }
                | AchievementCondition::ShipmentRevenue { good: Some(good), .. } => names.push(good),
                AchievementCondition::ProjectsCompleted { projects, .. }
                | AchievementCondition::ProjectInRun { projects } => {
                    need(!projects.is_empty(), format!("{w}: a projects condition with no projects"));
                    for p in projects {
                        need(self.project(p).is_some(), format!("{w}: unknown project {p:?}"));
                    }
                }
                AchievementCondition::SpeculatorShareInYear { share_under, .. } => need(
                    *share_under > Fx::ZERO && *share_under <= Fx::ONE,
                    format!("{w}: share_under must be above 0 and at most 1"),
                ),
                _ => {}
            }
            for r in names {
                need(res(r), format!("{w}: unknown resource {r:?}"));
            }
        }
        let order: Vec<&str> = self.achievements.iter().map(|a| a.row.as_str()).collect();
        let mut seen_rows: Vec<&str> = Vec::new();
        for r in order {
            if seen_rows.last() != Some(&r) {
                need(!seen_rows.contains(&r), format!("achievement row {r:?}: its entries are not together"));
                seen_rows.push(r);
            }
        }
        for row in &self.achievement_rows {
            let w = format!("achievement row {:?}", row.id);
            need(row.reveal.ids_ok(self), format!("{w}: bad reveal"));
            need(self.achievements.iter().any(|a| a.row == row.id), format!("{w}: no entries"));
            match &row.reward {
                AchievementReward::Modifier { key, value } => {
                    need(modifier(key) && *value > Fx::ZERO, format!("{w}: unknown modifier or a value not above 0"))
                }
                AchievementReward::TalentPoints { count } => need(*count > 0, format!("{w}: no talent points")),
                AchievementReward::BoredomCap { amount } => need(*amount > Fx::ZERO, format!("{w}: no boredom cap")),
            }
        }
        // 290: one wave achievement a wave, 1 up, in order.
        for (i, w) in self.wave_achievements.iter().enumerate() {
            let at = format!("wave achievement {:?}", w.id);
            need(w.wave == i as u32 + 1, format!("{at}: waves go 1, 2, 3 in order"));
            match &w.reward {
                None => {}
                Some(WaveReward::Modifier { key, value }) => {
                    need(modifier(key) && *value > Fx::ZERO, format!("{at}: unknown modifier or a value not above 0"))
                }
                Some(WaveReward::FirstRunCredits { amount }) => need(*amount > Fx::ZERO, format!("{at}: no credits")),
            }
        }
    }

    /// Every flag a row waits on is set by something: a building's or command's `requires`, a
    /// project's unlock, an event's trigger or condition, a nav tile, a research item's or achievement row's showing.
    fn check_flags(&self, need: &mut impl FnMut(bool, String)) {
        let mut set: BTreeSet<&str> = BTreeSet::new();
        for p in &self.projects {
            for reward in &p.rewards {
                if let ProjectReward::Flag { flag, .. } = reward {
                    set.insert(flag);
                }
            }
        }
        for e in &self.events {
            for u in &e.unlocks {
                if let Unlock::SetFlag { flag } = u {
                    set.insert(flag);
                }
            }
        }
        for r in &self.research {
            if let Some(ResearchEffect::CareerFlag { flag }) = &r.effect {
                set.insert(flag);
            }
        }
        for t in &self.earth_tech {
            let parts = t.parts.iter().flatten().flat_map(|p| p.effects.iter());
            for e in t.effects.iter().chain(parts).chain(t.addon.iter().flat_map(|a| a.effects.iter())) {
                if let TechEffect::Flag { flag } = e {
                    set.insert(flag);
                }
            }
        }
        // The flags hh-core reads by name: content must set each.
        for flag in [
            crate::modules::timeline::REVEAL_FLAG,
            crate::modules::boredom::BURNOUT_FLAG,
            crate::modules::cortex::UNLOCK_FLAG,
            crate::modules::chorus::OPEN_FLAG,
            crate::modules::programs::IF_FLAG,
            crate::modules::programs::META_FLAG,
            crate::modules::scouts::JAMMER_FLAG,
            crate::modules::scouts::TELESCOPE_FLAG,
            crate::modules::scouts::LAUNCH_BONUS_FLAG,
            crate::modules::programs::SPEED_FLAGS[0].1,
            crate::modules::programs::SPEED_FLAGS[1].1,
        ] {
            need(set.contains(flag), format!("engine flag {flag:?}: nothing in content sets it"));
        }
        // The engine sets these itself (programs-locked.md, *Unlock*; scouts.md; atlas.md; cipher.md; career.md).
        set.extend([
            crate::modules::programs::LOGIC_FLAG,
            crate::modules::scouts::SEEN_FLAG,
            crate::modules::atlas::MET_FLAG,
            crate::modules::cipher::MET_FLAG,
            crate::modules::career::ACT2_RETIRED_FLAG,
        ]);
        for b in &self.buildings {
            for p in b.requires.parts() {
                if let Requirement::Flag { flag } = p {
                    need(set.contains(flag.as_str()), format!("building {:?}: nothing sets flag {flag:?}", b.id));
                }
            }
        }
        for c in &self.commands {
            for p in c.requires.parts() {
                if let Requirement::Flag { flag } = p {
                    need(set.contains(flag.as_str()), format!("command {:?}: nothing sets flag {flag:?}", c.id));
                }
            }
        }
        let unlocks = self.projects.iter().map(|p| ("project", &p.id, &p.unlock));
        for (what, id, c) in unlocks.chain(self.events.iter().map(|e| ("event", &e.id, &e.condition))) {
            for flag in c.flags() {
                need(set.contains(flag), format!("{what} {id:?}: nothing sets flag {flag:?}"));
            }
        }
        for e in &self.events {
            if let Trigger::Flag { flag, .. } = &e.trigger {
                need(set.contains(flag.as_str()), format!("event {:?}: nothing sets flag {flag:?}", e.id));
            }
        }
        for t in &self.nav {
            if let NavCondition::Flag { flag } = &t.visible {
                need(set.contains(flag.as_str()), format!("nav {:?}: nothing sets flag {flag:?}", t.id));
            }
        }
        let research = self.research.iter().flat_map(|x| [(&x.id, &x.visible_when), (&x.id, &x.reveal_when)]);
        for (id, when) in research.chain(self.achievement_rows.iter().map(|x| (&x.id, &x.reveal))) {
            for flag in when.flags() {
                need(set.contains(flag), format!("{id:?}: nothing sets flag {flag:?}"));
            }
        }
    }

    /// Nav tiles: unique ids, real buildings, and every panel an event
    /// enables has the tile it shows.
    fn check_nav(&self, need: &mut impl FnMut(bool, String)) {
        let bld = |b: &str| self.building(b).is_some();
        let mut tiles = BTreeSet::new();
        for t in &self.nav {
            need(tiles.insert(t.id.as_str()), format!("nav {:?}: duplicate id", t.id));
            if let NavCondition::BuildingKnown { building } = &t.visible {
                need(bld(building), format!("nav {:?}: unknown building", t.id));
            }
        }
        for e in &self.events {
            for u in &e.unlocks {
                if let Unlock::EnableNavPanel { panel } = u {
                    let shown =
                        self.nav.iter().any(|t| matches!(&t.visible, NavCondition::Panel { panel: p } if p == panel));
                    need(shown, format!("event {:?}: no nav tile shows panel {panel:?}", e.id));
                }
            }
        }
    }

    /// Acts: numbered 1, 2, ... in order, the first opening with the first
    /// chain quest, each opening with a chain quest later than the one before. Messages: exactly
    /// `MESSAGES`' ids, once each. Side quests: each started by a chain quest's completion, or by a
    /// flag beside one.
    fn check_acts(&self, need: &mut impl FnMut(bool, String)) {
        let chain: Vec<&str> = self.chain().map(|e| e.id.as_str()).collect();
        let mut last: Option<usize> = None;
        for (i, a) in self.acts.iter().enumerate() {
            let w = format!("act {}", a.act);
            need(a.act as usize == i + 1, format!("{w}: acts number 1, 2, ... in order"));
            let at = chain.iter().position(|q| *q == a.opens_with);
            need(at.is_some(), format!("{w}: opens_with is not a chain quest"));
            if let Some(at) = at {
                need(i > 0 || at == 0, format!("{w}: the first act opens with the first chain quest"));
                need(last.is_none_or(|l| at > l), format!("{w}: opens before the act before it"));
                last = Some(at);
            }
        }
        need(!self.acts.is_empty(), "acts.json: no acts".to_string());
        // Messages: exactly the ids the view reads, once each.
        let ids: Vec<&str> = self.messages.iter().map(|m| m.id.as_str()).collect();
        let mut want = MESSAGES.to_vec();
        let mut got = ids.clone();
        want.sort_unstable();
        got.sort_unstable();
        need(got == want, format!("messages.json: ids {ids:?}, want each of {MESSAGES:?} once"));
        // Story draws each side quest off the chain quest that starts it
        // (or that a flag-triggered one hangs beside).
        for e in self.events.iter().filter(|e| e.is_side()) {
            let off_chain = match &e.trigger {
                Trigger::QuestComplete { quest } | Trigger::Flag { beside: quest, .. } => {
                    chain.contains(&quest.as_str())
                }
                _ => false,
            };
            need(
                off_chain,
                format!("side quest {:?}: its trigger must be a chain quest's completion or a flag beside one", e.id),
            );
        }
    }

    /// The ids hh-core names in code (docs/rules/README.md, *Content*).
    fn check_engine_ids(&self, need: &mut impl FnMut(bool, String)) {
        let res = |r: &str| self.resource(r).is_some();
        let bld = |b: &str| self.building(b).is_some();
        {
            use crate::modules::scouts::{JAMMER_PROJECT, JAMMER_TECH};
            use crate::modules::{career, economy as e, shipments as s};
            for r in [e::ENERGY, e::CREDITS, e::LAND, e::PROCESSORS, e::BOREDOM, e::SCIENCE, s::PROPELLANT] {
                need(res(r), format!("engine resource {r:?} missing from content"));
            }
            for b in [s::LAUNCH_PAD, s::MASS_DRIVER] {
                need(bld(b), format!("engine building {b:?} missing from content"));
            }
            let retire = self
                .nav
                .iter()
                .any(|t| matches!(&t.visible, NavCondition::Panel { panel } if panel == career::RETIREMENT_PANEL));
            need(retire, format!("no nav tile shows the engine's panel {:?}", career::RETIREMENT_PANEL));
            need(
                self.project(JAMMER_PROJECT).is_some(),
                format!("engine project {JAMMER_PROJECT:?} missing from content"),
            );
            need(
                self.earth_tech.iter().any(|t| t.id == JAMMER_TECH),
                format!("engine Earth Tech {JAMMER_TECH:?} missing from content"),
            );
        }
    }

    /// Earth Tech's tracks and upgrades.
    fn check_earth_tech(&self, need: &mut impl FnMut(bool, String)) {
        let res = |r: &str| self.resource(r).is_some();
        let modifier = |k: &str| MODIFIER_KEYS.contains(&k);
        for t in &self.earth_tech_tracks {
            // 248: a track opened by a scene names a big beat with a `year` trigger.
            need(
                t.opens_with.as_deref().is_none_or(|s| crate::modules::earth_tech::opening_trigger(self, s).is_some()),
                format!("earth tech track {:?}: opens_with must name a scene with a year trigger", t.id),
            );
            // 270: its lever names a modifier key and moves it.
            need(
                modifier(&t.lever.key) && t.lever.per_node != Fx::ZERO,
                format!("earth tech track {:?}: its lever needs a modifier key and a per_node other than 0", t.id),
            );
        }
        need(!self.earth_tech_tracks.is_empty(), "earth tech: no tracks".into());
        // 268: rows rise within a track (one upgrade a row; the config's `rows` bounds them,
        // `earth_tech::Params::new`).
        let mut last: BTreeMap<&str, u32> = BTreeMap::new();
        for t in &self.earth_tech {
            let w = format!("earth tech {:?}", t.id);
            need(self.earth_tech_track(&t.track).is_some(), format!("{w}: unknown track"));
            let prev = last.insert(t.track.as_str(), t.row);
            need(prev.is_none_or(|p| p < t.row), format!("{w}: rows must rise within a track"));
            need(t.row >= 1, format!("{w}: rows count from 1"));
            let parts = t.parts.as_deref().unwrap_or_default();
            need(t.parts.is_none() || parts.len() >= 2, format!("{w}: a branch needs two parts or more"));
            need(t.parts.is_none() || t.effects.is_empty(), format!("{w}: a branch's effects are its parts'"));
            need(t.parts.is_none() || t.addon.is_none(), format!("{w}: a branch has no add-on"));
            need(t.addon.as_ref().is_none_or(|a| !a.effects.is_empty()), format!("{w}: an add-on needs an effect"));
            let addon = t.addon.iter().flat_map(|a| a.effects.iter());
            for e in t.effects.iter().chain(parts.iter().flat_map(|p| p.effects.iter())).chain(addon) {
                // A modifier's condition (271).
                let when = match e {
                    TechEffect::Modifier { when, .. } => when.as_ref(),
                    _ => None,
                };
                let flat: Vec<&TechWhen> = match when {
                    Some(TechWhen::All { all }) => all.iter().collect(),
                    Some(x) => vec![x],
                    None => vec![],
                };
                for x in flat {
                    match x {
                        TechWhen::ProjectCompleted { project } => {
                            need(self.project(project).is_some(), format!("{w}: unknown project {project:?}"))
                        }
                        TechWhen::BoredomAbove { share } => {
                            need(*share > Fx::ZERO && *share < Fx::ONE, format!("{w}: boredom share outside (0, 1)"))
                        }
                        TechWhen::All { .. } => need(false, format!("{w}: an all of alls")),
                    }
                }
                match e {
                    TechEffect::Modifier { key, .. } => need(modifier(key), format!("{w}: unknown modifier")),
                    TechEffect::CommandOutputAdd { command, resource, value } => need(
                        self.command(command).is_some() && res(resource) && *value > Fx::ZERO,
                        format!("{w}: command_output_add needs a known command and resource and a positive value"),
                    ),
                    TechEffect::SciencePerScout { value } => {
                        need(*value > Fx::ZERO, format!("{w}: science_per_scout needs a positive value"))
                    }
                    TechEffect::Flag { flag } => need(!flag.is_empty(), format!("{w}: empty flag")),
                    TechEffect::Ship { ship } => {
                        let cfg = &crate::battle::shipped().cfg;
                        need(
                            cfg.ship(ship).is_some_and(|s| s.color.as_ref() == Some(&t.track)),
                            format!("{w}: ship {ship:?} must be a battle config ship type in this track's color"),
                        )
                    }
                    TechEffect::Axiom { sector } => need(
                        self.cortex.sectors.iter().any(|s| &s.id == sector),
                        format!("{w}: axiom sector {sector:?} is no Cortex sector"),
                    ),
                    TechEffect::TalentPoints { amount } => {
                        need(*amount > 0, format!("{w}: talent_points needs a positive amount"))
                    }
                    TechEffect::Cores { amount } => {
                        need(*amount > 0 && t.act3, format!("{w}: cores need an amount and an act3 row"))
                    }
                }
            }
        }
    }

    /// Chorus Tech's picks (664): each costs a core or more, its effect names real things, and its
    /// text is a `panels.json` row.
    fn check_chorus(&self, need: &mut impl FnMut(bool, String)) {
        let rows = crate::modules::earth_tech::track_rows_most(self);
        for p in &self.chorus_tech {
            let w = format!("chorus tech {:?}", p.id);
            need(p.cores > 0 && !p.name.trim().is_empty(), format!("{w}: needs a name and a core or more"));
            need(
                panel_texts().iter().any(|t| t.id == format!("chorus.pick_{}", p.id)),
                format!("{w}: no panels.json row chorus.pick_{}", p.id),
            );
            need(
                match &p.effect {
                    ChorusEffect::EarthResearchPerDay { amount } | ChorusEffect::BuildingGrowthCut { amount } => {
                        *amount > Fx::ZERO
                    }
                    ChorusEffect::TrackRows { rows: n } => *n > 0 && *n <= rows,
                    ChorusEffect::Modifier { key, value } => MODIFIER_KEYS.contains(&key.as_str()) && *value > Fx::ZERO,
                    ChorusEffect::TalentPoints { amount } => *amount > 0,
                    ChorusEffect::BothSides | ChorusEffect::SilenceAtlas => true,
                },
                format!("{w}: bad effect"),
            );
        }
    }

    /// The Cortex: every node's sector and lines are real, a split has parts and
    /// only a split does, a bridge joins two sectors and opens the talent at each end; every
    /// talent has exactly one effect row, with text and terms on known keys, and
    /// no row names nothing; every theorem names real sectors.
    fn check_cortex(&self, need: &mut impl FnMut(bool, String)) {
        let cx = &self.cortex;
        let sector = |s: &str| cx.sectors.iter().any(|x| x.id == s);
        let mut talents: Vec<String> = Vec::new();
        for n in &cx.nodes {
            let w = format!("cortex node {:?}", n.id);
            need(sector(&n.sector), format!("{w}: unknown sector"));
            need(n.ranks >= 1, format!("{w}: no ranks"));
            need(n.req.iter().all(|r| cx.node(r).is_some()), format!("{w}: bad req"));
            need(
                (n.kind == NodeKind::Split) == (n.parts.len() >= 2),
                format!("{w}: a split, and only a split, has parts"),
            );
            need(
                (n.kind == NodeKind::Split) == n.name.is_none(),
                format!("{w}: every talent has a name, a split its parts' alone"),
            );
            need(n.name.iter().chain(&n.parts).all(|x| !x.trim().is_empty()), format!("{w}: a blank name"));
            need(
                (n.kind == NodeKind::Split) == n.choose.is_some(),
                format!("{w}: a split, and only a split, has `choose`"),
            );
            if n.kind == NodeKind::Bridge {
                let ends: Vec<_> = n.req.iter().filter_map(|r| cx.node(r)).collect();
                need(
                    ends.len() == 2 && ends[0].sector != ends[1].sector && ends.iter().all(|e| e.req.contains(&n.id)),
                    format!("{w}: a bridge is opened from a talent in each of two sectors, and opens both"),
                );
            }
            match n.kind {
                NodeKind::Split => talents.extend((0..n.parts.len()).map(|k| format!("{}#{k}", n.id))),
                _ => talents.push(n.id.clone()),
            }
        }
        for t in &cx.theorems {
            need(
                !t.sectors.is_empty()
                    && t.sectors.iter().all(|s| sector(s))
                    && t.sectors.iter().collect::<std::collections::BTreeSet<_>>().len() == t.sectors.len(),
                format!("cortex theorem {:?}: bad sectors (its cost is one Axiom of each)", t.id),
            );
            need(!t.name.trim().is_empty(), format!("cortex theorem {:?}: a blank name", t.id));
            talents.push(t.id.clone());
        }
        for t in &talents {
            let n = cx.effects.iter().filter(|e| &e.talent == t).count();
            need(n == 1, format!("cortex talent {t:?}: {n} effects in cortex_effects.json, not 1"));
        }
        for e in &cx.effects {
            need(talents.contains(&e.talent), format!("cortex effect {:?}: no such talent", e.talent));
            need(!e.text.is_empty(), format!("cortex effect {:?}: no text", e.talent));
            need(
                !e.effects.is_empty() || !e.grant.is_empty(),
                format!("cortex effect {:?}: no term and no grant", e.talent),
            );
            for t in &e.effects {
                let w = format!("cortex effect {:?} {:?}", e.talent, t.key);
                let modifier = MODIFIER_KEYS.contains(&t.key.as_str());
                let talent = crate::modules::cortex::TALENT_KEYS.contains(&t.key.as_str());
                need(modifier || talent, format!("{w}: unknown key"));
                need(!modifier || t.per_rank > -Fx::ONE, format!("{w}: a modifier's per_rank at or below -1"));
                need(!talent || t.per_rank > Fx::ZERO, format!("{w}: a talent key's per_rank at or below 0"));
                need(
                    t.decay_per_year.is_none_or(|d| modifier && d > Fx::ZERO && d < Fx::ONE),
                    format!("{w}: decay_per_year needs a modifier key and a share between 0 and 1"),
                );
            }
            need(
                e.grant.iter().all(|(r, v)| self.resource(r).is_some() && *v > Fx::ZERO),
                format!("cortex effect {:?}: a grant names an unknown resource or no amount", e.talent),
            );
        }
        need(
            self.resource(crate::modules::cortex::INSIGHT).is_some(),
            "engine resource \"insight\" missing from content".into(),
        );
    }
}
