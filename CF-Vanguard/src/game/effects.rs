//! Strict, data-driven ability definitions. Printed prose remains reference text.
use serde::Deserialize;
use std::{collections::HashMap, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    OnPlace,
    OnRide,
    RiddenUpon,
    OnAttack,
    AttackStart,
    OnRetired,
    OnGuard,
    Intercept,
    OnBoost,
    OnBoosted,
    OnHit,
    OnBoostHit,
    Watch,
    OnReturned,
    OnSoulDropped,
    MainStart,
    EndStart,
    StandStart,
    DrawStart,
    RideStart,
    BattleStart,
    DriveReveal,
    BoostedDriveReveal,
    BattleEndAttack,
    BattleEndBoost,
    BattleEndTarget,
    Act,
    Auto,
    Continuous,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityZone {
    Vanguard,
    Rear,
    Hand,
    Drop,
    Guardian,
    Soul,
    Damage,
    Bind,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityPhase {
    Main,
    MainOrBattle,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    Watch(WatchPattern),
    BoostedFilter(TargetFilter),
    BoostedVanguard,
    SourceAttacking {
        vanguard: bool,
    },
    BattleHit(bool),
    SoulNames {
        names: Vec<String>,
        all: bool,
    },
    SourceSlot(usize),
    SourceRested(bool),
    Stat(StatRequirement),
    RiderFilter(TargetFilter),
    RiddenFilter(TargetFilter),
    During(String),
    CompareCounts {
        left: CountQuery,
        right: CountQuery,
        less: bool,
    },
    RetiredThisTurn {
        filter: TargetFilter,
        opponent: bool,
    },
    Count(CountRequirement),
    PlacedFrom(CardZone),
    RevealedCard(TargetFilter),
    BattleNumber {
        min: usize,
        max: usize,
    },
    DamageAtLeast(usize),
    VanguardClan(String),
    SoulHas(String),
    VanguardName(String),
    VanguardNameContains(String),
    FriendlyKeyword {
        clan: String,
        keyword: String,
    },
    OtherRearsAtLeast {
        clan: String,
        count: usize,
    },
    MoreRearsThanOpponent,
    AnyDifferentClan(String),
    BoostedName(String),
    VanguardNotName(String),
    RidingSameClan,
    OwnTurn,
    AttackTargetVanguard,
    BoostedClan(String),
    BoostedKeyword(String),
    BoosterClan(String),
    NoOtherClan(String),
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatRequirement {
    pub who: String,
    pub stat: String,
    pub minimum: Option<i32>,
    pub maximum: Option<i32>,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WatchPattern {
    #[serde(default)]
    pub by_own_effect: bool,
    pub kind: String,
    #[serde(default)]
    pub filter: TargetFilter,
    #[serde(default)]
    pub opponent: bool,
    #[serde(default)]
    pub other: bool,
    #[serde(default)]
    pub same_column: bool,
    #[serde(default)]
    pub self_only: bool,
    #[serde(default)]
    pub vanguard: Option<bool>,
    #[serde(default)]
    pub from: Option<CardZone>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TargetFilter {
    pub instance_id: Option<u64>,
    pub bound_by: Option<u64>,
    pub zone_object_id: Option<u64>,
    pub clan: Option<String>,
    pub min_grade: Option<u8>,
    pub max_grade: Option<u8>,
    pub name_contains: Option<String>,
    pub name: Option<String>,
    pub names: Vec<String>,
    pub excluded_names: Vec<String>,
    pub is_trigger: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardZone {
    Deck,
    Hand,
    Soul,
    Damage,
    Drop,
    Bind,
}
impl Default for CardZone {
    fn default() -> Self {
        Self::Deck
    }
}
impl CardZone {
    pub fn label(self) -> &'static str {
        match self {
            Self::Deck => "deck",
            Self::Hand => "hand",
            Self::Soul => "soul",
            Self::Damage => "damage zone",
            Self::Drop => "drop zone",
            Self::Bind => "bind zone",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardMove {
    #[serde(default)]
    pub bottom: bool,
    #[serde(default)]
    pub face_up: Option<bool>,
    pub from: CardZone,
    pub to: CardZone,
    #[serde(default)]
    pub filter: TargetFilter,
    #[serde(default)]
    pub shuffle: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryZone {
    Vanguard,
    Rear,
    Hand,
    Soul,
    Damage,
    Drop,
    Bind,
    Deck,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountQuery {
    #[serde(default)]
    pub bound_by_self: bool,
    pub zones: Vec<QueryZone>,
    #[serde(default)]
    pub filter: TargetFilter,
    #[serde(default)]
    pub opponent: bool,
    #[serde(default)]
    pub other: bool,
    #[serde(default)]
    pub same_name: bool,
    #[serde(default)]
    pub same_column: bool,
    #[serde(default)]
    pub locked: Option<bool>,
    #[serde(default)]
    pub open: bool,
    #[serde(default)]
    pub both_players: bool,
    #[serde(default)]
    pub unique_names: bool,
    #[serde(default)]
    pub slots: Vec<usize>,
    #[serde(default)]
    pub face_up: Option<bool>,
    #[serde(default)]
    pub rested: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountRequirement {
    pub query: CountQuery,
    pub min: Option<usize>,
    pub max: Option<usize>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScaledPower {
    amount: i32,
    query: CountQuery,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawContinuousGrant {
    #[serde(default)]
    rear_only: bool,
    #[serde(default)]
    front_only: bool,
    ability: RawAbility,
    target: String,
    #[serde(default)]
    filter: TargetFilter,
    #[serde(default)]
    other: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UnitAction {
    EndBattleMove {
        to: CardZone,
        bottom: bool,
    },
    NoIntercept,
    Freeze,
    Grant {
        skill: serde_json::Value,
        battle_only: bool,
        #[serde(skip)]
        compiled: Option<Box<Ability>>,
    },
    Power {
        amount: i32,
    },
    BattlePower {
        amount: i32,
    },
    Critical {
        amount: i32,
    },
    Move {
        to: CardZone,
    },
    Lock,
    Stand,
    Rest,
    Retire,
    EndTurn {
        draw: usize,
        retire: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitChoice {
    #[serde(default)]
    pub chooser_opponent: bool,
    #[serde(default)]
    pub all: bool,
    #[serde(default)]
    pub both_players: bool,
    #[serde(default)]
    pub front_only: bool,
    #[serde(default)]
    pub vanguard_only: bool,
    pub count: usize,
    #[serde(default)]
    pub up_to: bool,
    #[serde(default)]
    pub optional_actions: bool,
    #[serde(default)]
    pub opponent: bool,
    #[serde(default)]
    pub rear_only: bool,
    #[serde(default)]
    pub other: bool,
    #[serde(default)]
    pub filter: TargetFilter,
    pub actions: Vec<UnitAction>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchDestination {
    #[default]
    Rear,
    Hand,
    Vanguard,
    Soul,
    Drop,
    Bind,
    Damage,
    DeckBottom,
    DeckTop,
}
fn one() -> usize {
    1
}
fn yes() -> bool {
    true
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchCall {
    #[serde(default)]
    pub auto_select: bool,
    #[serde(default)]
    pub destination: SearchDestination,
    #[serde(default)]
    pub reveal: bool,
    #[serde(default)]
    pub shuffle_miss_only: bool,
    #[serde(default = "one")]
    pub count: usize,
    #[serde(default = "yes")]
    pub up_to: bool,
    #[serde(default)]
    pub from: CardZone,
    pub top: Option<usize>,
    #[serde(default)]
    pub filter: TargetFilter,
    #[serde(default)]
    pub rest: bool,
    #[serde(default)]
    pub open_only: bool,
    #[serde(default)]
    pub bottom_rest: bool,
    #[serde(default)]
    pub shuffle: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VanguardBonus {
    power: i32,
    critical: i32,
}
#[derive(Clone, Debug)]
pub struct GrantedAbility {
    pub ability: Ability,
    pub battle_only: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    SelfUnit,
    Friendly {
        other: bool,
        filter: TargetFilter,
    },
    Selection {
        other: bool,
        filter: TargetFilter,
        rear_only: bool,
        front_only: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    RideSource,
    NullifyOpponentTriggers,
    AttackBackRow {
        same_column: bool,
    },
    BoostVanguardOnly,
    BoostRestriction(TargetFilter),
    DeckLimit {
        name: String,
        count: usize,
    },
    EventActions(Vec<UnitAction>),
    MoveEventBottom(CardZone),
    GuardHandRestriction(TargetFilter),
    NoIntercept,
    MoveEvent(CardZone),
    CallSource,
    RepositionSelf,
    Clause(Box<Ability>),
    ShieldSelf(i32),
    TurnDamage {
        count: usize,
        up_to: bool,
        face_up: bool,
    },
    SearchCall(SearchCall),
    CopyNameSearchCall(TargetFilter),
    VanguardBonus {
        power: i32,
        critical: i32,
    },
    PowerPerCount {
        amount: i32,
        query: CountQuery,
    },
    ContinuousGrant {
        ability: Box<Ability>,
        target: Target,
    },
    MoveCard(CardMove),
    RevealTopDamage,
    EndTurnCardMove(CardMove),
    ChooseUnits(UnitChoice),
    GrantSelf {
        ability: Box<Ability>,
        battle_only: bool,
    },
    Power {
        amount: i32,
        target: Target,
    },
    Critical(i32),
    RestandOnRearHit,
    LoseTwinDrive,
    LoseRestraint,
    BattlePower(i32),
    BattleCritical(i32),
    BoostedBattlePower(i32),
    Draw(usize),
    Discard,
    PreventHit(TargetFilter),
    SoulCharge(usize),
    CallRiddenSelf,
    SearchDeckHand {
        top: Option<usize>,
        names: Vec<String>,
        filter: TargetFilter,
    },
    Retire(TargetFilter),
    RetireField(Cost),
    RestSelf,
    StandSelf,
    MoveSelfHand,
    MoveSelfSoul,
    MoveSelfDeck {
        bottom: bool,
    },
    PowerPerRear {
        amount: i32,
        filter: TargetFilter,
    },
    Lord,
    Restraint,
    NoRearAttack,
    NoBoost,
    Sentinel,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FieldPayment {
    Rest,
    Lock,
    RestLock,
    Move {
        to: CardZone,
        #[serde(default)]
        bottom: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldCost {
    #[serde(default)]
    pub self_only: bool,
    pub action: FieldPayment,
    #[serde(default)]
    pub filter: TargetFilter,
    #[serde(default)]
    pub other: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cost {
    BoundMove { to: CardZone, bottom: bool },
    Field(FieldCost),
    MoveSource(CardZone),
    TurnSourceDamage,
    MoveCard(CardMove),
    SoulBlast,
    MoveSelfToSoul,
    Discard,
    DiscardMatching(TargetFilter),
    RestSelf,
    RetireSelf,
    RetireUnit,
    RetireOther,
    RetireMatching(TargetFilter),
    RetireOtherMatching(TargetFilter),
}
impl Cost {
    pub fn label(&self) -> &'static str {
        match self {
            Self::BoundMove { .. } => "Move a card bound by this unit’s effect",
            Self::MoveSource(z) => match z {
                CardZone::Soul => "Put this card into soul",
                CardZone::Bind => "Bind this card",
                _ => "Move this card for the printed cost",
            },
            Self::TurnSourceDamage => "Turn this damage card face down",
            Self::Field(c) => match c.action {
                FieldPayment::Rest => "Rest a matching rear-guard",
                FieldPayment::RestLock => "Rest and lock a matching rear-guard",
                FieldPayment::Lock => "Lock a matching rear-guard",
                FieldPayment::Move { .. } => "Move a matching rear-guard for the printed cost",
            },
            Self::MoveCard(_) => "Choose a matching card for the printed zone payment",
            Self::MoveSelfToSoul => "Put this unit into soul",
            Self::SoulBlast => "Soul-Blast 1",
            Self::DiscardMatching(_) => "Discard a matching hand card",
            Self::Discard => "Discard 1",
            Self::RestSelf => "Rest this unit",
            Self::RetireSelf => "Retire this unit",
            Self::RetireUnit => "Retire a rear-guard",
            Self::RetireMatching(_) => "Retire a matching rear-guard",
            Self::RetireOtherMatching(_) => "Retire another matching rear-guard",
            Self::RetireOther => "Retire another rear-guard",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ability {
    pub id: String,
    pub label: String,
    pub timing: Timing,
    pub zones: Vec<AbilityZone>,
    pub phase: AbilityPhase,
    pub counter_blast: usize,
    pub counter_blast_filters: Vec<TargetFilter>,
    pub costs: Vec<Cost>,
    pub conditions: Vec<Condition>,
    pub effects: Vec<Effect>,
    pub optional: bool,
    pub once_per_turn: bool,
    pub printed_index: Option<usize>,
    pub printed_text: Option<String>,
    pub unsupported: Option<String>,
}
impl Ability {
    pub fn timing_label(&self) -> &'static str {
        match self.timing {
            Timing::Act => "ACT",
            Timing::Intercept
            | Timing::Watch
            | Timing::OnReturned
            | Timing::OnSoulDropped
            | Timing::OnPlace
            | Timing::EndStart
            | Timing::OnRide
            | Timing::AttackStart
            | Timing::RiddenUpon
            | Timing::OnAttack
            | Timing::OnBoost
            | Timing::OnBoosted
            | Timing::OnHit
            | Timing::OnBoostHit
            | Timing::OnGuard
            | Timing::OnRetired
            | Timing::StandStart
            | Timing::DrawStart
            | Timing::RideStart
            | Timing::BattleStart
            | Timing::MainStart
            | Timing::DriveReveal
            | Timing::BoostedDriveReveal
            | Timing::BattleEndAttack
            | Timing::BattleEndBoost
            | Timing::BattleEndTarget
            | Timing::Auto => "AUTO",
            Timing::Continuous => "CONT",
        }
    }
    pub fn circle_label(&self) -> String {
        self.zones
            .iter()
            .map(|zone| match zone {
                AbilityZone::Vanguard => "VC",
                AbilityZone::Rear => "RC",
                AbilityZone::Hand => "HAND",
                AbilityZone::Drop => "DROP",
                AbilityZone::Guardian => "GC",
                AbilityZone::Soul => "SOUL",
                AbilityZone::Damage => "DAMAGE",
                AbilityZone::Bind => "BIND",
                AbilityZone::Other => "PRINTED ZONE",
            })
            .collect::<Vec<_>>()
            .join(" / ")
    }
    pub fn cost_label(&self) -> String {
        if self.unsupported.is_some() {
            "See printed cost".into()
        } else if !self.costs.is_empty() {
            let mut labels = Vec::new();
            if self.counter_blast > 0 {
                labels.push(format!("CB{}", self.counter_blast));
            }
            let sb = self.costs.iter().filter(|c| **c == Cost::SoulBlast).count();
            if sb > 0 {
                labels.push(format!("SB{sb}"));
            }
            for cost in &self.costs {
                if *cost != Cost::SoulBlast {
                    labels.push(cost.label().to_owned());
                }
            }
            labels.join(" + ")
        } else if self.counter_blast == 0 {
            "No cost".into()
        } else {
            format!("CB{}", self.counter_blast)
        }
    }
    pub fn summary(&self) -> String {
        if let Some(reason) = &self.unsupported {
            return reason.clone();
        }
        self.effects
            .iter()
            .map(|effect| match effect {
                Effect::RideSource=>"Ride this card as the new Vanguard".into(),
                Effect::NullifyOpponentTriggers=>"The opponent’s trigger effects are nullified".into(),
                Effect::AttackBackRow{same_column}=>if *same_column {"May attack an opposing back-row unit in the same column".into()}else{"May attack opposing back-row units".into()},
                Effect::BoostVanguardOnly=>"This unit can only boost a Vanguard".into(),
                Effect::BoostRestriction(_)=>"This unit cannot boost the matching units".into(),
                Effect::DeckLimit{name,count}=>format!("Up to {count} cards named {name} may be included in your deck"),
                Effect::EventActions(_)=>"Resolve the printed actions on the triggering unit".into(),
                Effect::MoveEventBottom(z)=>format!("Put the triggering card on the bottom of {}",z.label()),
                Effect::GuardHandRestriction(_)=>"The opponent cannot call the matching cards from hand to guard in this battle".into(),
                Effect::NoIntercept=>"The opponent cannot intercept".into(),
                Effect::RepositionSelf=>"Move this unit to an open rear-guard circle, retaining its state".into(),
                Effect::MoveEvent(z)=>format!("Put the triggering card into {}",z.label()),
                Effect::CallSource=>"Call this card to a rear-guard circle".into(),
                Effect::BattleCritical(amount)=>format!("This unit gets {amount:+} critical until end of battle"),
                Effect::ShieldSelf(amount)=>format!("This guardian gets {amount:+} shield until end of battle"),
                Effect::Clause(a)=>format!("Resolve a conditional clause: {}",a.summary()),
                Effect::TurnDamage{count,up_to,face_up}=>format!("Choose {}{count} damage card(s) and turn them face {}",if *up_to {"up to "}else{""},if *face_up {"up"}else{"down"}),
                Effect::SearchCall(c)=>format!("Choose {}{} matching card(s) for {}",if c.up_to {"up to "}else{""},c.count,if c.destination==SearchDestination::Hand {"your hand"}else{"rear-guard circles"}),
                Effect::CopyNameSearchCall(_)=>"Choose a rear-guard, then search and call a card with its name".into(),
                Effect::VanguardBonus{power,critical}=>format!("Your Vanguard gets {power:+} power and {critical:+} critical until end of turn"),
                Effect::PowerPerCount{amount,..}=>format!("Gets {amount:+} power per matching card"),
                Effect::ContinuousGrant{..}=>"Gains the printed skill while the continuous requirement is met".into(),
                Effect::MoveCard(m) => format!("Choose a matching card from {:?} and put it into {:?}",m.from,m.to),
                Effect::RevealTopDamage => "Reveal the top deck card and put it into damage without resolving triggers".into(),
                Effect::EndTurnCardMove(_) => "At end of turn, choose a card for the printed zone movement".into(),
                Effect::ChooseUnits(choice) => format!("Choose {}{} matching unit(s) and resolve their printed actions", if choice.up_to { "up to " } else { "" }, choice.count),
                Effect::GrantSelf { battle_only, .. } => format!("This unit gains the printed skill until end of {}", if *battle_only { "battle" } else { "turn" }),
                Effect::Power {
                    amount,
                    target: Target::SelfUnit,
                } => format!("This unit gets {amount:+} power until end of turn"),
                Effect::Power { amount, .. } => {
                    format!("Choose a friendly unit for {amount:+} power until end of turn")
                }
                Effect::RestandOnRearHit => {
                    "Until end of turn, stand this unit when its attack hits an opposing rear-guard"
                        .into()
                }
                Effect::LoseRestraint => "This unit loses Restraint until end of turn".into(),
                Effect::BoostedBattlePower(n) => format!("The boosted unit gets {n:+} power for this battle"),
                Effect::BattlePower(n) => format!("This unit gets {n:+} power until this battle ends"),
                Effect::LoseTwinDrive => "This unit loses Twin Drive until end of turn".into(),
                Effect::Critical(amount) => {
                    format!("This unit gets {amount:+} critical until end of turn")
                }
                Effect::RetireField(_) => "Retire a legal rear-guard to the drop zone".into(),
                Effect::PowerPerRear {amount,..} => format!("Gets {amount:+} power per matching rear-guard"),
                Effect::Lord => "Cannot attack while a different-clan unit is present".into(),
                Effect::Restraint => "This unit cannot attack".into(),
                Effect::NoRearAttack => "This unit cannot attack rear-guards".into(),
                Effect::NoBoost => "Your units cannot boost this unit".into(),
                Effect::Sentinel => "Deck limit: four Sentinels total".into(),
                Effect::RestSelf => "Rest this unit if standing".into(),
                Effect::StandSelf => "Stand this unit if rested".into(),
                Effect::MoveSelfHand => "Return this rear-guard to hand".into(),
                Effect::MoveSelfSoul => "Put this rear-guard into soul".into(),
                Effect::MoveSelfDeck{bottom} => format!("Put this rear-guard on the {} of the deck",if *bottom {"bottom"} else {"top"}),
                Effect::PreventHit(_) => "The chosen attacked unit cannot be hit during this battle".into(),
                Effect::Discard => "Choose one card from hand and discard it".into(),
                Effect::Draw(count) => format!("Draw {count} card(s)"),
                Effect::SoulCharge(count) => format!("Soul-Charge {count}"),
                Effect::CallRiddenSelf => {
                    "Call the ridden unit from soul to a rear-guard circle".into()
                }
                Effect::SearchDeckHand { .. } => "Search your deck for up to one matching card, reveal it, put it into your hand, and shuffle".into(),
                Effect::Retire(filter) => format!(
                    "Retire an opposing rear-guard{}{}",
                    filter
                        .min_grade
                        .map(|g| format!(" of grade {g} or greater"))
                        .unwrap_or_default(),
                    filter
                        .max_grade
                        .map(|g| format!(" of grade {g} or less"))
                        .unwrap_or_default()
                ),

            })
            .collect::<Vec<_>>()
            .join("; ")
    }
}
#[derive(Clone, Debug, Default)]
pub struct EffectCatalog {
    cards: HashMap<String, Vec<Ability>>,
    printings: HashMap<String, Vec<Ability>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCatalog {
    version: u32,
    cards: HashMap<String, Vec<RawAbility>>,
    #[serde(default)]
    printings: HashMap<String, Vec<RawAbility>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAbility {
    id: String,
    label: String,
    timing: String,
    zones: Vec<String>,
    phase: Option<String>,
    cost: Option<String>,
    #[serde(default)]
    conditions: Vec<String>,
    effects: Vec<String>,
    #[serde(default)]
    optional: bool,
    #[serde(default)]
    once_per_turn: bool,
    printed_index: Option<usize>,
    printed_text: Option<String>,
    unsupported: Option<String>,
}
impl EffectCatalog {
    pub fn bundled() -> Self {
        Self::parse(include_str!("../../assets/card_effects.generated.json"))
            .expect("catalog-derived effect definitions")
    }
    pub fn for_definition(&self, card: &crate::game::card::Card) -> &[Ability] {
        match card.definition_id {
            Some(id) => self.printings.get(id).map(Vec::as_slice).unwrap_or(&[]),
            None => self.for_card(card.name),
        }
    }
    pub fn for_printing(&self, id: &str) -> &[Ability] {
        self.printings.get(id).map(Vec::as_slice).unwrap_or(&[])
    }
    pub fn for_card(&self, name: &str) -> &[Ability] {
        self.cards.get(name).map(Vec::as_slice).unwrap_or(&[])
    }
    /// Files are read at startup, never from the renderer or rules resolution loop.
    pub fn load_runtime() -> Result<Self, String> {
        let executable = std::env::current_exe().ok();
        let working_directory = std::env::current_dir().ok();
        let roots = crate::platform::resource_roots(
            executable.as_deref(),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
            working_directory.as_deref(),
        );
        Self::load_from_roots(&roots)
    }

    fn load_from_roots(roots: &[PathBuf]) -> Result<Self, String> {
        for root in roots {
            let path = root.join("assets/card_effects.generated.json");
            match std::fs::read_to_string(&path) {
                Ok(json) => {
                    return Self::parse(&json).map_err(|e| format!("{}: {e}", path.display()))
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
        }
        Ok(Self::bundled())
    }
    pub fn parse(json: &str) -> Result<Self, String> {
        let raw: RawCatalog = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if raw.version != 1 {
            return Err("Unsupported card-effects version.".into());
        }
        let mut cards = HashMap::new();
        for (name, raw_abilities) in raw.cards {
            if name.trim().is_empty() || raw_abilities.len() > 16 {
                return Err("Invalid card name or ability count.".into());
            }
            let mut abilities: Vec<Ability> = Vec::new();
            for raw in raw_abilities {
                let ability = compile(raw).map_err(|e| format!("{name}: {e}"))?;
                if abilities.iter().any(|a| {
                    a.id == ability.id
                        || a.printed_index.is_some() && a.printed_index == ability.printed_index
                }) {
                    return Err(format!("{name}: duplicate ability ID {}", ability.id));
                }
                abilities.push(ability);
            }
            cards.insert(name, abilities);
        }
        let mut printings = HashMap::new();
        for (id, abilities) in raw.printings {
            if id.is_empty() || abilities.len() > 16 {
                return Err("Invalid printing".into());
            }
            let compiled = abilities
                .into_iter()
                .map(compile)
                .collect::<Result<Vec<_>, _>>()?;
            let mut seen = std::collections::HashSet::new();
            if compiled.iter().any(|a| !seen.insert(a.id.clone())) {
                return Err("Duplicate printing skill".into());
            }
            printings.insert(id, compiled);
        }
        Ok(Self { cards, printings })
    }
}
fn split_cost_parts(text: &str) -> Result<Vec<&str>, String> {
    let (mut quoted, mut escaped, mut depth, mut start) = (false, false, 0i32, 0);
    let mut parts = Vec::new();
    for (i, ch) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted {
            match ch {
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                '&' if depth == 0 => {
                    parts.push(&text[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
            if depth < 0 {
                return Err("Unbalanced cost expression".into());
            }
        }
    }
    if quoted || depth != 0 {
        return Err("Unbalanced cost expression".into());
    }
    parts.push(&text[start..]);
    Ok(parts)
}
fn compile(raw: RawAbility) -> Result<Ability, String> {
    compile_at_depth(raw, 0)
}
fn compile_at_depth(raw: RawAbility, depth: usize) -> Result<Ability, String> {
    if depth > 8 {
        return Err("Granted skills are nested too deeply".into());
    }
    if raw.id.trim().is_empty()
        || raw.label.trim().is_empty()
        || raw.effects.is_empty() && raw.unsupported.is_none()
        || raw.effects.len() > 32
    {
        return Err("Ability needs an ID, label, and 1–32 effects.".into());
    }
    let timing = match raw.timing.as_str() {
        "ON_PLACE" => Timing::OnPlace,
        "ON_RIDE" => Timing::OnRide,
        "RIDDEN_UPON" => Timing::RiddenUpon,
        "ON_ATTACK" => Timing::OnAttack,
        "ATTACK_START" => Timing::AttackStart,
        "ON_RETIRED" => Timing::OnRetired,
        "ON_BOOST" => Timing::OnBoost,
        "ON_BOOSTED" => Timing::OnBoosted,
        "ON_HIT" => Timing::OnHit,
        "ON_GUARD" => Timing::OnGuard,
        "INTERCEPT" => Timing::Intercept,
        "MAIN_START" => Timing::MainStart,
        "END_START" => Timing::EndStart,
        "STAND_START" => Timing::StandStart,
        "DRAW_START" => Timing::DrawStart,
        "RIDE_START" => Timing::RideStart,
        "BATTLE_START" => Timing::BattleStart,
        "DRIVE_REVEAL" => Timing::DriveReveal,
        "BOOSTED_DRIVE_REVEAL" => Timing::BoostedDriveReveal,
        "BATTLE_END_ATTACK" => Timing::BattleEndAttack,
        "BATTLE_END_BOOST" => Timing::BattleEndBoost,
        "BATTLE_END_TARGET" => Timing::BattleEndTarget,
        "ON_BOOST_HIT" => Timing::OnBoostHit,
        "WATCH" => Timing::Watch,
        "ON_RETURNED" => Timing::OnReturned,
        "ON_SOUL_DROPPED" => Timing::OnSoulDropped,
        "ACT" => Timing::Act,
        "AUTO" if raw.unsupported.is_some() || depth > 0 => Timing::Auto,
        "CONT" => Timing::Continuous,
        _ => return Err(format!("Unsupported timing: {}", raw.timing)),
    };
    let zones = raw
        .zones
        .iter()
        .map(|s| match s.as_str() {
            "VC" => Ok(AbilityZone::Vanguard),
            "RC" => Ok(AbilityZone::Rear),
            "HAND" if raw.unsupported.is_some() => Ok(AbilityZone::Hand),
            "DROP" if raw.unsupported.is_some() => Ok(AbilityZone::Drop),
            "GC" if raw.unsupported.is_some()
                || matches!(timing, Timing::OnGuard | Timing::Intercept) =>
            {
                Ok(AbilityZone::Guardian)
            }
            "HAND" if timing == Timing::Act => Ok(AbilityZone::Hand),
            "DROP" if timing == Timing::Act => Ok(AbilityZone::Drop),
            "SOUL" if timing == Timing::Act => Ok(AbilityZone::Soul),
            "DAMAGE" if timing == Timing::Act => Ok(AbilityZone::Damage),
            "BIND" if timing == Timing::Act => Ok(AbilityZone::Bind),
            "OTHER" if raw.unsupported.is_some() => Ok(AbilityZone::Other),
            _ => Err(format!("Unsupported zone: {s}")),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if zones.is_empty() {
        return Err("Ability needs a field zone.".into());
    }
    let phase = match raw.phase.as_deref().unwrap_or("MAIN") {
        "MAIN" => AbilityPhase::Main,
        "MAIN_OR_BATTLE" => AbilityPhase::MainOrBattle,
        s => return Err(format!("Unsupported phase: {s}")),
    };
    let mut counter_blast = 0;
    let mut counter_blast_filters = Vec::new();
    let mut costs = Vec::new();
    let cost_text = raw.cost.unwrap_or_default();
    for part in split_cost_parts(&cost_text)? {
        if let Some(json) = part.trim().strip_prefix("PAY_BOUND_CARD ") {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Bound {
                to: CardZone,
                #[serde(default)]
                bottom: bool,
            }
            let b: Bound =
                serde_json::from_str(json).map_err(|e| format!("Invalid bound payment: {e}"))?;
            if b.to == CardZone::Bind {
                return Err("Invalid bound payment destination".into());
            }
            costs.push(Cost::BoundMove {
                to: b.to,
                bottom: b.bottom,
            });
            continue;
        }
        if let Some(zone) = part.trim().strip_prefix("PAY_SOURCE ") {
            let z = serde_json::from_str(&format!("\"{zone}\""))
                .map_err(|e| format!("Invalid source destination: {e}"))?;
            costs.push(Cost::MoveSource(z));
            continue;
        }
        if part.trim() == "TURN_SOURCE_DAMAGE" {
            costs.push(Cost::TurnSourceDamage);
            continue;
        }
        if let Some(json) = part.trim().strip_prefix("PAY_FIELD ") {
            let c: FieldCost =
                serde_json::from_str(json).map_err(|e| format!("Invalid field payment: {e}"))?;
            costs.push(Cost::Field(c));
            continue;
        }
        if let Some(json) = part.trim().strip_prefix("PAY_MOVE_CARD ") {
            costs.push(Cost::MoveCard(parse_card_move(json)?));
            continue;
        }
        let (base, filter) = if let Some((base, json)) = part.trim().split_once(" FILTER=") {
            let filter: TargetFilter =
                serde_json::from_str(json).map_err(|e| format!("Invalid cost filter: {e}"))?;
            if filter
                .min_grade
                .zip(filter.max_grade)
                .is_some_and(|(a, b)| a > b)
            {
                return Err("Contradictory cost filter".into());
            }
            (base, Some(filter))
        } else {
            (part, None)
        };
        let token = base.to_uppercase().replace([' ', '-'], "");
        if let Some(filter) = filter.as_ref() {
            match token.as_str() {
                "RETIRE" => {
                    costs.push(Cost::RetireMatching(filter.clone()));
                    continue;
                }
                "RETIREOTHER" => {
                    costs.push(Cost::RetireOtherMatching(filter.clone()));
                    continue;
                }
                "DISCARD" => {
                    costs.push(Cost::DiscardMatching(filter.clone()));
                    continue;
                }
                t if t.starts_with("CB") || t.starts_with("COUNTERBLAST") => {}
                _ => return Err("Unsupported filtered cost".into()),
            }
        }
        if token.is_empty() || token == "NONE" {
            continue;
        }
        if let Some(n) = token
            .strip_prefix("CB")
            .or_else(|| token.strip_prefix("COUNTERBLAST"))
        {
            let count = n
                .parse::<u8>()
                .map_err(|_| format!("Invalid cost: {part}"))? as usize;
            counter_blast += count;
            counter_blast_filters.extend(std::iter::repeat_n(filter.unwrap_or_default(), count));
        } else if let Some(n) = token
            .strip_prefix("SB")
            .or_else(|| token.strip_prefix("SOULBLAST"))
        {
            let count = n
                .parse::<u8>()
                .map_err(|_| format!("Invalid cost: {part}"))?;
            costs.extend(std::iter::repeat_n(Cost::SoulBlast, count as usize));
        } else if let Some(clan) = part
            .trim()
            .strip_prefix("DISCARD CLAN=")
            .filter(|s| !s.is_empty())
        {
            costs.push(Cost::DiscardMatching(TargetFilter {
                clan: Some(clan.to_owned()),
                ..Default::default()
            }));
        } else if let Some(clan) = part
            .trim()
            .strip_prefix("RETIRE CLAN=")
            .filter(|s| !s.is_empty())
        {
            costs.push(Cost::RetireMatching(TargetFilter {
                clan: Some(clan.to_owned()),
                ..Default::default()
            }));
        } else {
            costs.push(match token.as_str() {
                "MOVESELFSOUL" => Cost::MoveSelfToSoul,
                "DISCARD" | "DISCARD1" => Cost::Discard,
                "REST" | "RESTSELF" | "RESTTHISUNIT" => Cost::RestSelf,
                "RETIRESELF" | "RETIRETHISUNIT" => Cost::RetireSelf,
                "RETIREUNIT" | "RETIREAUNIT" => Cost::RetireUnit,
                "RETIREOTHER" | "RETIREANOTHERUNIT" => Cost::RetireOther,
                _ => return Err(format!("Unsupported cost: {part}")),
            });
        }
    }
    if counter_blast > 255 || costs.len() > 255 {
        return Err("Cost is too large".into());
    }
    if costs.iter().filter(|c| **c == Cost::RestSelf).count() > 1 {
        return Err("Cannot rest the same unit twice as a cost".into());
    }
    if let (Some(retire), Some(rest)) = (
        costs.iter().position(|c| *c == Cost::RetireSelf),
        costs.iter().position(|c| *c == Cost::RestSelf),
    ) {
        if retire < rest {
            return Err("Cannot rest a source after retiring it".into());
        }
    }
    let conditions = raw
        .conditions
        .iter()
        .map(|s| {
            if let Some(json) = s.strip_prefix("RIDER_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::RiderFilter)
                    .map_err(|e| format!("Invalid rider filter: {e}"));
            }
            if let Some(json) = s.strip_prefix("RIDDEN_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::RiddenFilter)
                    .map_err(|e| format!("Invalid ridden-card filter: {e}"));
            }
            if let Some(json) = s.strip_prefix("STAT ") {
                let stat: StatRequirement = serde_json::from_str(json)
                    .map_err(|e| format!("Invalid stat condition: {e}"))?;
                if !["self", "opponent", "boosted"].contains(&stat.who.as_str())
                    || !["power", "critical"].contains(&stat.stat.as_str())
                    || stat.minimum.zip(stat.maximum).is_some_and(|(a, b)| a > b)
                    || stat.minimum.is_none() && stat.maximum.is_none()
                {
                    return Err("Invalid stat condition bounds".into());
                }
                return Ok(Condition::Stat(stat));
            }
            if s == "SOURCE_RESTED" || s == "SOURCE_STANDING" {
                return Ok(Condition::SourceRested(s == "SOURCE_RESTED"));
            }
            if let Some(value) = s.strip_prefix("SOURCE_SLOT ") {
                let slot = value.parse::<usize>().map_err(|_| "Invalid source slot")?;
                if slot > 4 {
                    return Err("Invalid source slot".into());
                }
                return Ok(Condition::SourceSlot(slot));
            }
            if let Some(json) = s.strip_prefix("SOUL_NAMES ") {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Names {
                    names: Vec<String>,
                    all: bool,
                }
                let n: Names =
                    serde_json::from_str(json).map_err(|e| format!("Invalid soul names: {e}"))?;
                if n.names.is_empty() || n.names.len() > 10 {
                    return Err("Invalid soul names".into());
                }
                return Ok(Condition::SoulNames {
                    names: n.names,
                    all: n.all,
                });
            }
            if s == "BATTLE_HIT" || s == "BATTLE_MISSED" {
                return Ok(Condition::BattleHit(s == "BATTLE_HIT"));
            }
            if s == "SOURCE_ATTACKING" || s == "SOURCE_ATTACKING_VANGUARD" {
                return Ok(Condition::SourceAttacking {
                    vanguard: s.ends_with("VANGUARD"),
                });
            }
            if let Some(json) = s.strip_prefix("COMPARE_COUNTS ") {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Comparison {
                    left: CountQuery,
                    right: CountQuery,
                    less: bool,
                }
                let c: Comparison = serde_json::from_str(json)
                    .map_err(|e| format!("Invalid count comparison: {e}"))?;
                validate_query(&c.left)?;
                validate_query(&c.right)?;
                return Ok(Condition::CompareCounts {
                    left: c.left,
                    right: c.right,
                    less: c.less,
                });
            }
            if let Some(json) = s.strip_prefix("RETIRED_THIS_TURN ") {
                return serde_json::from_str(json)
                    .map(|f| Condition::RetiredThisTurn {
                        filter: f,
                        opponent: false,
                    })
                    .map_err(|e| format!("Invalid retirement history filter: {e}"));
            }
            if s == "BOOSTED_VANGUARD" {
                return Ok(Condition::BoostedVanguard);
            }
            if let Some(json) = s.strip_prefix("BOOSTED_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::BoostedFilter)
                    .map_err(|e| format!("Invalid boost filter: {e}"));
            }
            if let Some(stage) = s.strip_prefix("DURING ") {
                if !["main", "battle", "end"].contains(&stage) {
                    return Err("Invalid phase requirement".into());
                }
                return Ok(Condition::During(stage.into()));
            }
            if let Some(json) = s.strip_prefix("WATCH ") {
                let event: WatchPattern = serde_json::from_str(json)
                    .map_err(|e| format!("Invalid event pattern: {e}"))?;
                if ![
                    "placed",
                    "retired",
                    "stood",
                    "damage",
                    "guardian_drop",
                    "attack",
                    "hit",
                    "battle_end",
                ]
                .contains(&event.kind.as_str())
                {
                    return Err("Invalid event kind".into());
                }
                return Ok(Condition::Watch(event));
            }
            if let Some(json) = s.strip_prefix("REVEALED_CARD ") {
                return serde_json::from_str(json)
                    .map(Condition::RevealedCard)
                    .map_err(|e| format!("Invalid revealed-card filter: {e}"));
            }
            if let Some(bounds) = s.strip_prefix("BATTLE_NUMBER ") {
                let (a, b) = bounds.split_once(':').ok_or("Invalid battle bounds")?;
                let min = a.parse().map_err(|_| "Invalid battle minimum")?;
                let max = b.parse().map_err(|_| "Invalid battle maximum")?;
                if min == 0 || min > max {
                    return Err("Invalid battle bounds".into());
                }
                return Ok(Condition::BattleNumber { min, max });
            }
            if let Some(zone) = s.strip_prefix("PLACED_FROM ") {
                return serde_json::from_str::<CardZone>(&format!("\"{zone}\""))
                    .map(Condition::PlacedFrom)
                    .map_err(|e| format!("Invalid placement zone: {e}"));
            }
            if let Some(json) = s.strip_prefix("COUNT ") {
                let condition: CountRequirement = serde_json::from_str(json)
                    .map_err(|e| format!("Invalid count condition: {e}"))?;
                validate_query(&condition.query)?;
                if condition.min.is_none() && condition.max.is_none()
                    || condition.min.zip(condition.max).is_some_and(|(a, b)| a > b)
                {
                    return Err("Invalid count bounds".into());
                }
                return Ok(Condition::Count(condition));
            }
            if let Some(n) = s.strip_prefix("DAMAGE>=") {
                return n
                    .parse::<u8>()
                    .map(|n| Condition::DamageAtLeast(n as usize))
                    .map_err(|_| format!("Invalid condition: {s}"));
            }
            if let Some(name) = s.strip_prefix("VG_CLAN=").filter(|s| !s.is_empty()) {
                return Ok(Condition::VanguardClan(name.into()));
            }
            if let Some(name) = s.strip_prefix("SOUL_HAS=").filter(|s| !s.is_empty()) {
                return Ok(Condition::SoulHas(name.into()));
            }
            if let Some(name) = s
                .strip_prefix("VG_NAME_CONTAINS=")
                .filter(|s| !s.is_empty())
            {
                return Ok(Condition::VanguardNameContains(name.into()));
            }
            if let Some(name) = s.strip_prefix("BOOSTED_NAME=").filter(|s| !s.is_empty()) {
                return Ok(Condition::BoostedName(name.into()));
            }
            if let Some(clan) = s
                .strip_prefix("ANY_DIFFERENT_CLAN=")
                .filter(|s| !s.is_empty())
            {
                return Ok(Condition::AnyDifferentClan(clan.into()));
            }
            if s == "MORE_REARS_THAN_OPPONENT" {
                return Ok(Condition::MoreRearsThanOpponent);
            }
            if let Some(rest) = s.strip_prefix("FRIENDLY_KEYWORD=") {
                let (clan, keyword) = rest
                    .split_once(';')
                    .filter(|(c, k)| !c.is_empty() && !k.is_empty())
                    .ok_or_else(|| format!("Invalid condition: {s}"))?;
                return Ok(Condition::FriendlyKeyword {
                    clan: clan.into(),
                    keyword: keyword.into(),
                });
            }
            if let Some(rest) = s.strip_prefix("OTHER_REARS>=") {
                let (n, clan) = rest
                    .split_once(";CLAN=")
                    .filter(|(_, c)| !c.is_empty())
                    .ok_or_else(|| format!("Invalid condition: {s}"))?;
                return Ok(Condition::OtherRearsAtLeast {
                    clan: clan.into(),
                    count: n
                        .parse::<u8>()
                        .map_err(|_| format!("Invalid condition: {s}"))?
                        as usize,
                });
            }
            if let Some(name) = s.strip_prefix("VG_NAME=").filter(|s| !s.is_empty()) {
                return Ok(Condition::VanguardName(name.into()));
            }
            if let Some(name) = s.strip_prefix("VG_NOT_NAME=").filter(|s| !s.is_empty()) {
                return Ok(Condition::VanguardNotName(name.into()));
            }
            if let Some(k) = s.strip_prefix("BOOSTED_KEYWORD=") {
                return Ok(Condition::BoostedKeyword(k.into()));
            }
            if let Some(c) = s.strip_prefix("BOOSTED_CLAN=") {
                return Ok(Condition::BoostedClan(c.into()));
            }
            if let Some(c) = s.strip_prefix("BOOSTER_CLAN=") {
                return Ok(Condition::BoosterClan(c.into()));
            }
            if s == "ATTACK_TARGET_VANGUARD" {
                return Ok(Condition::AttackTargetVanguard);
            }
            if s == "OWN_TURN" {
                return Ok(Condition::OwnTurn);
            }
            if let Some(clan) = s.strip_prefix("NO_OTHER_CLAN=").filter(|s| !s.is_empty()) {
                return Ok(Condition::NoOtherClan(clan.into()));
            }
            if s == "RIDING_SAME_CLAN" {
                return Ok(Condition::RidingSameClan);
            }
            Err(format!("Unsupported condition: {s}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let effects = raw
        .effects
        .iter()
        .map(|s| parse_effect(s, depth))
        .collect::<Result<Vec<_>, _>>()?;
    if timing == Timing::Continuous && (counter_blast > 0 || !costs.is_empty()) {
        return Err("Continuous rules cannot have activation costs".into());
    }
    if timing != Timing::Continuous
        && effects
            .iter()
            .any(|e| matches!(e, Effect::ContinuousGrant { .. }))
    {
        return Err("Continuous grants require CONT timing".into());
    }
    if timing == Timing::Continuous
        && conditions
            .iter()
            .any(|c| matches!(c,Condition::Stat(s) if s.stat!="critical" || s.who!="self"))
    {
        return Err("Unsupported continuous stat dependency".into());
    }
    if timing == Timing::Continuous
        && conditions.iter().any(|c| matches!(c, Condition::Stat(_)))
        && effects
            .iter()
            .any(|e| matches!(e, Effect::Critical(_) | Effect::ContinuousGrant { .. }))
    {
        return Err("Cyclic continuous stat dependency".into());
    }
    Ok(Ability {
        id: raw.id,
        label: raw.label,
        timing,
        zones,
        phase,
        counter_blast,
        counter_blast_filters,
        costs,
        conditions,
        effects,
        printed_index: raw.printed_index,
        printed_text: raw.printed_text,
        unsupported: raw.unsupported,
        optional: raw.optional,
        once_per_turn: raw.once_per_turn,
    })
}
fn parse_effect(text: &str, depth: usize) -> Result<Effect, String> {
    if text == "RIDE_SOURCE" {
        return Ok(Effect::RideSource);
    }
    if text == "NULLIFY_OPPONENT_TRIGGERS" {
        return Ok(Effect::NullifyOpponentTriggers);
    }
    if text == "ATTACK_BACK_ROW" || text == "ATTACK_BACK_ROW_SAME_COLUMN" {
        return Ok(Effect::AttackBackRow {
            same_column: text.ends_with("SAME_COLUMN"),
        });
    }
    if text == "BOOST_VANGUARD_ONLY" {
        return Ok(Effect::BoostVanguardOnly);
    }
    if let Some(json) = text.strip_prefix("BOOST_RESTRICTION ") {
        return serde_json::from_str(json)
            .map(Effect::BoostRestriction)
            .map_err(|e| format!("Invalid boost filter: {e}"));
    }
    if let Some(json) = text.strip_prefix("DECK_LIMIT ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Limit {
            name: String,
            count: usize,
        }
        let l: Limit =
            serde_json::from_str(json).map_err(|e| format!("Invalid deck limit: {e}"))?;
        if l.name.is_empty() || l.count == 0 || l.count > 50 {
            return Err("Invalid deck limit".into());
        }
        return Ok(Effect::DeckLimit {
            name: l.name,
            count: l.count,
        });
    }
    if let Some(json) = text.strip_prefix("EVENT_ACTIONS ") {
        let command = format!("CHOOSE_UNITS {{\"count\":1,\"rear_only\":true,\"actions\":{json}}}");
        let Effect::ChooseUnits(c) = parse_effect(&command, depth + 1)? else {
            return Err("Invalid event action".into());
        };
        return Ok(Effect::EventActions(c.actions));
    }
    if let Some(zone) = text.strip_prefix("MOVE_EVENT_BOTTOM ") {
        return serde_json::from_str(&format!("\"{zone}\""))
            .map(Effect::MoveEventBottom)
            .map_err(|e| format!("Invalid event destination: {e}"));
    }
    if text == "NO_INTERCEPT" {
        return Ok(Effect::NoIntercept);
    }
    if let Some(json) = text.strip_prefix("GUARD_HAND_RESTRICTION ") {
        return serde_json::from_str(json)
            .map(Effect::GuardHandRestriction)
            .map_err(|e| format!("Invalid guard filter: {e}"));
    }
    if let Some(zone) = text.strip_prefix("MOVE_EVENT ") {
        return serde_json::from_str(&format!("\"{zone}\""))
            .map(Effect::MoveEvent)
            .map_err(|e| format!("Invalid event destination: {e}"));
    }
    if text == "REPOSITION_SELF" {
        return Ok(Effect::RepositionSelf);
    }
    if text == "CALL_SOURCE" {
        return Ok(Effect::CallSource);
    }
    if let Some(json) = text.strip_prefix("CLAUSE ") {
        let raw: RawAbility =
            serde_json::from_str(json).map_err(|e| format!("Invalid clause: {e}"))?;
        let ability = compile_at_depth(raw, depth + 1)?;
        if ability.unsupported.is_some() || ability.once_per_turn {
            return Err("Invalid nested clause".into());
        }
        return Ok(Effect::Clause(Box::new(ability)));
    }

    if let Some(json) = text.strip_prefix("TURN_DAMAGE ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Choice {
            count: usize,
            up_to: bool,
            face_up: bool,
        }
        let c: Choice =
            serde_json::from_str(json).map_err(|e| format!("Invalid damage choice: {e}"))?;
        if c.count == 0 || c.count > 50 {
            return Err("Invalid damage choice count".into());
        }
        return Ok(Effect::TurnDamage {
            count: c.count,
            up_to: c.up_to,
            face_up: c.face_up,
        });
    }

    if let Some(json) = text.strip_prefix("SEARCH_CALL ") {
        let call: SearchCall =
            serde_json::from_str(json).map_err(|e| format!("Invalid search call: {e}"))?;
        if call.reveal && call.top != Some(1)
            || call.count == 0
            || call.count > 5
            || call.top.is_some_and(|n| n == 0 || n > 50)
            || call.from != CardZone::Deck
                && (call.top.is_some() || call.shuffle || call.bottom_rest)
            || call.from == CardZone::Deck && call.top.is_none() && !call.shuffle
            || call.bottom_rest && call.top.is_none()
        {
            return Err("Unsupported search-call bounds or remainder ordering".into());
        }
        return Ok(Effect::SearchCall(call));
    }
    if let Some(json) = text.strip_prefix("COPY_NAME_CALL ") {
        return serde_json::from_str(json)
            .map(Effect::CopyNameSearchCall)
            .map_err(|e| format!("Invalid copied-name selector: {e}"));
    }
    if let Some(json) = text.strip_prefix("VANGUARD_BONUS ") {
        let b: VanguardBonus =
            serde_json::from_str(json).map_err(|e| format!("Invalid Vanguard bonus: {e}"))?;
        return Ok(Effect::VanguardBonus {
            power: b.power,
            critical: b.critical,
        });
    }
    if let Some(json) = text.strip_prefix("POWER_PER_COUNT ") {
        let scale: ScaledPower =
            serde_json::from_str(json).map_err(|e| format!("Invalid count power: {e}"))?;
        validate_query(&scale.query)?;
        return Ok(Effect::PowerPerCount {
            amount: scale.amount,
            query: scale.query,
        });
    }
    if let Some(json) = text.strip_prefix("CONT_GRANT ") {
        let raw: RawContinuousGrant =
            serde_json::from_str(json).map_err(|e| format!("Invalid continuous grant: {e}"))?;
        let ability = compile_at_depth(raw.ability, depth + 1)?;
        if ability.unsupported.is_some() {
            return Err("Cannot grant an unsupported skill".into());
        }
        let target = match raw.target.as_str() {
            "self" => Target::SelfUnit,
            "friendly" if raw.front_only || raw.rear_only => Target::Selection {
                other: raw.other,
                filter: raw.filter,
                rear_only: raw.rear_only,
                front_only: raw.front_only,
            },
            "friendly" => Target::Friendly {
                other: raw.other,
                filter: raw.filter,
            },
            _ => return Err("Invalid continuous grant target".into()),
        };
        return Ok(Effect::ContinuousGrant {
            ability: Box::new(ability),
            target,
        });
    }
    if let Some(json) = text.strip_prefix("MOVE_CARD ") {
        return Ok(Effect::MoveCard(parse_card_move(json)?));
    }
    if let Some(json) = text.strip_prefix("END_TURN_MOVE_CARD ") {
        return Ok(Effect::EndTurnCardMove(parse_card_move(json)?));
    }
    if text == "REVEAL_TOP_DAMAGE NO_TRIGGER" {
        return Ok(Effect::RevealTopDamage);
    }
    match text {
        "STAND SELF" => return Ok(Effect::StandSelf),
        "RETURN SELF HAND" => return Ok(Effect::MoveSelfHand),
        "MOVE SELF SOUL" => return Ok(Effect::MoveSelfSoul),
        "MOVE SELF DECK_TOP" => return Ok(Effect::MoveSelfDeck { bottom: false }),
        "MOVE SELF DECK_BOTTOM" => return Ok(Effect::MoveSelfDeck { bottom: true }),
        _ => {}
    }
    for (prefix, battle_only) in [("GRANT_SELF_TURN ", false), ("GRANT_SELF_BATTLE ", true)] {
        if let Some(json) = text.strip_prefix(prefix) {
            let raw: RawAbility =
                serde_json::from_str(json).map_err(|e| format!("Invalid granted skill: {e}"))?;
            let ability = compile_at_depth(raw, depth + 1)?;
            if ability.unsupported.is_some() {
                return Err("Cannot grant an unsupported skill".into());
            }
            return Ok(Effect::GrantSelf {
                ability: Box::new(ability),
                battle_only,
            });
        }
    }
    if let Some(json) = text.strip_prefix("CHOOSE_UNITS ") {
        let mut choice: UnitChoice =
            serde_json::from_str(json).map_err(|e| format!("Invalid unit selection: {e}"))?;
        if choice.count == 0
            || choice.count > if choice.both_players { 12 } else { 6 }
            || choice.actions.is_empty()
            || choice.actions.len() > 16
            || choice.actions.iter().any(|a| {
                matches!(
                    a,
                    UnitAction::Retire
                        | UnitAction::Lock
                        | UnitAction::Move { .. }
                        | UnitAction::EndTurn { retire: true, .. }
                ) && !choice.rear_only
            })
            || choice
                .actions
                .iter()
                .any(|a| matches!(a, UnitAction::EndTurn {draw,..} if *draw > 50))
            || choice
                .filter
                .min_grade
                .zip(choice.filter.max_grade)
                .is_some_and(|(a, b)| a > b)
        {
            return Err("Invalid unit selection bounds or retirement zone".into());
        }
        for action in &mut choice.actions {
            if let UnitAction::Grant {
                skill, compiled, ..
            } = action
            {
                let nested: RawAbility = serde_json::from_value(skill.clone())
                    .map_err(|e| format!("Invalid selected grant: {e}"))?;
                let ability = compile_at_depth(nested, depth + 1)?;
                if ability.unsupported.is_some() {
                    return Err("Cannot grant an unsupported skill".into());
                }
                *compiled = Some(Box::new(ability));
            }
        }
        return Ok(Effect::ChooseUnits(choice));
    }
    match text {
        "DISCARD" | "DISCARD 1" => return Ok(Effect::Discard),
        "LOSE SELF RESTRAINT" => return Ok(Effect::LoseRestraint),
        "LORD" => return Ok(Effect::Lord),
        "RESTRAINT" => return Ok(Effect::Restraint),
        "NO_REAR_ATTACK" => return Ok(Effect::NoRearAttack),
        "NO_BOOST" => return Ok(Effect::NoBoost),
        "SENTINEL" => return Ok(Effect::Sentinel),
        "REST SELF" => return Ok(Effect::RestSelf),
        "RETIRE SELF" => return Ok(Effect::RetireField(Cost::RetireSelf)),
        "RETIRE UNIT" => return Ok(Effect::RetireField(Cost::RetireUnit)),
        "RETIRE OTHER" => return Ok(Effect::RetireField(Cost::RetireOther)),
        _ => {}
    }

    if text == "CALL RIDDEN_SELF" {
        return Ok(Effect::CallRiddenSelf);
    }
    if let Some(count) = text.strip_prefix("SOUL_CHARGE ") {
        return count
            .parse::<u8>()
            .map(|n| Effect::SoulCharge(n as usize))
            .map_err(|_| format!("Invalid Soul-Charge: {text}"));
    }
    let mut sections = text.split(';');
    let parts = sections
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>();
    let mut filter = TargetFilter::default();
    let mut names = Vec::new();
    let mut top = None;
    for section in sections {
        let section = section.trim();
        if let Some(n) = section.strip_prefix("TOP=") {
            top = Some(n.parse::<u8>().map_err(|_| "Invalid search window")? as usize);
        } else if let Some(name) = section.strip_prefix("NAME=").filter(|s| !s.is_empty()) {
            names.push(name.to_owned());
        } else if let Some(clan) = section.strip_prefix("CLAN=").filter(|s| !s.is_empty()) {
            filter.clan = Some(clan.into());
        } else if let Some(grade) = section.strip_prefix("GRADE<=") {
            filter.max_grade = Some(
                grade
                    .parse()
                    .map_err(|_| format!("Invalid grade: {text}"))?,
            );
        } else if let Some(grade) = section.strip_prefix("GRADE>=") {
            filter.min_grade = Some(
                grade
                    .parse()
                    .map_err(|_| format!("Invalid grade: {text}"))?,
            );
        } else {
            return Err(format!("Unsupported effect filter: {section}"));
        }
    }
    if (!names.is_empty() || top.is_some()) && parts.as_slice() != ["SEARCH", "DECK", "HAND"] {
        return Err(format!("NAME filters apply only to deck searches: {text}"));
    }
    if filter
        .min_grade
        .zip(filter.max_grade)
        .is_some_and(|(min, max)| min > max)
    {
        return Err(format!("Contradictory grade filter: {text}"));
    }
    let amount = |n: &str| {
        n.parse::<i32>()
            .map_err(|_| format!("Invalid effect amount: {text}"))
    };
    match parts.as_slice() {
        ["PREVENT_HIT"] => Ok(Effect::PreventHit(filter)),
        ["SEARCH", "DECK", "HAND"] => Ok(Effect::SearchDeckHand { top, names, filter }),
        ["BATTLE_POWER", "BOOSTED", n] if filter == TargetFilter::default() => {
            Ok(Effect::BoostedBattlePower(amount(n)?))
        }
        ["BATTLE_POWER", "SELF", n] if filter == TargetFilter::default() => {
            Ok(Effect::BattlePower(amount(n)?))
        }
        ["POWER_PER_REAR", n] => Ok(Effect::PowerPerRear {
            amount: amount(n)?,
            filter,
        }),
        ["POWER", target, n] => {
            let target = match *target {
                "SELF" if filter == TargetFilter::default() => Target::SelfUnit,
                "FRIENDLY" => Target::Friendly {
                    other: false,
                    filter,
                },
                "OTHER_FRIENDLY" => Target::Friendly {
                    other: true,
                    filter,
                },
                _ => return Err(format!("Unsupported power target: {text}")),
            };
            Ok(Effect::Power {
                amount: amount(n)?,
                target,
            })
        }
        ["BATTLE_CRITICAL", "SELF", n] if filter == TargetFilter::default() => {
            Ok(Effect::BattleCritical(amount(n)?))
        }
        ["SHIELD", "SELF", n] if filter == TargetFilter::default() => {
            Ok(Effect::ShieldSelf(amount(n)?))
        }
        ["CRITICAL", "SELF", n] if filter == TargetFilter::default() => {
            Ok(Effect::Critical(amount(n)?))
        }
        ["DRAW", n] if filter == TargetFilter::default() => {
            let count = n
                .parse::<u8>()
                .map_err(|_| format!("Invalid draw count: {text}"))?;
            Ok(Effect::Draw(count as usize))
        }
        ["RETIRE", "OPPONENT_REAR"] => Ok(Effect::Retire(filter)),
        ["GRANT", "SELF", "RESTAND_ON_REAR_HIT"] if filter == TargetFilter::default() => {
            Ok(Effect::RestandOnRearHit)
        }
        ["LOSE", "SELF", "TWIN_DRIVE"] if filter == TargetFilter::default() => {
            Ok(Effect::LoseTwinDrive)
        }
        _ => Err(format!("Unsupported effect keyword: {text}")),
    }
}
fn validate_query(q: &CountQuery) -> Result<(), String> {
    let mut unique = std::collections::HashSet::new();
    if q.bound_by_self && q.zones != vec![QueryZone::Bind]
        || q.slots.iter().any(|&i| i > 4)
        || q.locked == Some(true)
            && (q.filter != TargetFilter::default() || q.unique_names || q.same_name)
        || q.locked.is_some() && q.zones != vec![QueryZone::Rear]
        || !q.slots.is_empty() && q.zones != vec![QueryZone::Rear]
        || q.open && (q.filter != TargetFilter::default() || q.zones != vec![QueryZone::Rear])
        || q.unique_names && q.zones != vec![QueryZone::Rear]
        || q.zones.is_empty()
        || q.zones.iter().any(|z| !unique.insert(format!("{z:?}")))
        || q.filter
            .min_grade
            .zip(q.filter.max_grade)
            .is_some_and(|(a, b)| a > b)
    {
        return Err("Invalid count-query zones or filter".into());
    }
    Ok(())
}
fn parse_card_move(json: &str) -> Result<CardMove, String> {
    let m: CardMove = serde_json::from_str(json).map_err(|e| format!("Invalid card move: {e}"))?;
    if m.from == m.to
        || m.filter
            .min_grade
            .zip(m.filter.max_grade)
            .is_some_and(|(a, b)| a > b)
    {
        return Err("Invalid card move zones or grade filter".into());
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn same_name_printings_resolve_their_own_rules_and_unknown_printings_do_not_fallback() {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/official_era_cards.json")).unwrap();
        let catalog = EffectCatalog::bundled();
        let record = |id: &str| {
            records["cards"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["card_number"] == id)
                .unwrap()
        };
        let classic = crate::game::deck::card_from_record(record("BT01/004EN"));
        let newer = crate::game::deck::card_from_record(record("BT15/004EN"));
        assert_eq!(classic.name, newer.name);
        assert!(catalog
            .for_definition(&classic)
            .iter()
            .any(|a| a.timing == Timing::Act && a.counter_blast == 3));
        assert!(!catalog
            .for_definition(&newer)
            .iter()
            .any(|a| a.timing == Timing::Act && a.counter_blast == 3));
        let mut unknown = newer.clone();
        unknown.definition_id = Some("missing-printing");
        assert!(catalog.for_definition(&unknown).is_empty());
    }
    fn definition(cost: Option<&str>, effects: Vec<&str>) -> String {
        json!({"version":1,"cards":{"Test":[{"id":"test","label":"Test","timing":"ACT","zones":["VC"],"cost":cost,"conditions":["DAMAGE>=4","VG_CLAN=Royal Paladin","SOUL_HAS=Blaster Blade"],"effects":effects}]}}).to_string()
    }
    #[test]
    fn relocated_package_effects_override_fallbacks_and_report_invalid_edits() {
        let root =
            std::env::temp_dir().join(format!("vanguard-portable-effects-{}", std::process::id()));
        let assets = root.join("assets");
        std::fs::create_dir_all(&assets).unwrap();
        let path = assets.join("card_effects.generated.json");
        std::fs::write(&path, definition(Some("CB2"), vec!["DRAW 1"])).unwrap();
        let executable = root.join("vanguard_story.exe");
        let roots = crate::platform::resource_roots(
            Some(&executable),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
            Some(std::path::Path::new("unrelated-working-directory")),
        );
        let catalog = EffectCatalog::load_from_roots(&roots).unwrap();
        assert_eq!(catalog.for_card("Test")[0].counter_blast, 2);
        std::fs::write(&path, "invalid edit").unwrap();
        assert!(EffectCatalog::load_from_roots(&roots).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn structured_choices_and_nested_grants_reject_unknown_or_unsafe_operations() {
        for action in [
            json!({"count":7,"rear_only":true,"actions":[{"kind":"retire"}]}),
            json!({"count":1,"actions":[{"kind":"retire"}]}),
            json!({"count":1,"rear_only":true,"actions":[{"kind":"unknown"}]}),
        ] {
            assert!(EffectCatalog::parse(&definition(
                None,
                vec![&format!("CHOOSE_UNITS {action}")]
            ))
            .is_err());
        }
        let mut nested =
            json!({"id":"a","label":"Nested","timing":"ACT","zones":["VC"],"effects":["DRAW 1"]});
        for _ in 0..10 {
            nested = json!({"id":"a","label":"Nested","timing":"ACT","zones":["VC"],"effects":[format!("GRANT_SELF_TURN {nested}")]});
        }
        assert!(
            EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[nested]}}).to_string())
                .is_err()
        );
        let filter = "CB1 FILTER={\"name_contains\":\"A & B\"}";
        let catalog = EffectCatalog::parse(&definition(Some(filter), vec!["DRAW 1"])).unwrap();
        assert_eq!(
            catalog.for_card("Test")[0].counter_blast_filters[0]
                .name_contains
                .as_deref(),
            Some("A & B")
        );
    }
    #[test]
    fn keywords_compile_costs_conditions_and_ordered_effects() {
        for cost in ["CB2", "CB 2", "Counter-Blast 2"] {
            let catalog = EffectCatalog::parse(&definition(
                Some(cost),
                vec!["POWER SELF 5000", "CRITICAL SELF 1", "DRAW 1"],
            ))
            .unwrap();
            let ability = &catalog.for_card("Test")[0];
            assert_eq!(ability.counter_blast, 2);
            assert_eq!(ability.conditions[0], Condition::DamageAtLeast(4));
            assert_eq!(ability.effects.len(), 3);
            assert_eq!(ability.effects[2], Effect::Draw(1));
        }
        for cost in [None, Some("NONE"), Some("")] {
            assert_eq!(
                EffectCatalog::parse(&definition(cost, vec!["DRAW 1"]))
                    .unwrap()
                    .for_card("Test")[0]
                    .counter_blast,
                0
            );
        }
        assert_eq!(
            EffectCatalog::parse(&definition(Some("SB4"), vec!["DRAW 1"]))
                .unwrap()
                .for_card("Test")[0]
                .costs,
            vec![Cost::SoulBlast; 4]
        );
        assert!(
            EffectCatalog::parse(&definition(Some("CB2 & unknown cost"), vec!["DRAW 1"])).is_err()
        );
    }
    #[test]
    fn unknown_or_malformed_definitions_fail_closed() {
        for effect in [
            "DESTROY EVERYTHING",
            "DRAW two",
            "RETIRE OPPONENT_REAR;GRAED<=2",
            "RETIRE OPPONENT_REAR;GRADE>=3;GRADE<=1",
            "DRAW 1;CLAN=Kagero",
            "POWER SELF 1000;GRADE<=2",
        ] {
            assert!(
                EffectCatalog::parse(&definition(Some("CB2"), vec![effect])).is_err(),
                "{effect}"
            );
        }
        let mut raw: serde_json::Value =
            serde_json::from_str(&definition(Some("CB2"), vec!["DRAW 1"])).unwrap();
        raw["cards"]["Test"][0]["timing"] = json!("UNKNOWN_EVENT");
        assert!(EffectCatalog::parse(&raw.to_string()).is_err());
        raw["cards"]["Test"][0]["timing"] = json!("ACT");
        raw["cards"]["Test"][0]["conditions"] = json!(["UNKNOWN=1"]);
        assert!(EffectCatalog::parse(&raw.to_string()).is_err());
    }
    #[test]
    fn bundled_definitions_match_catalog_cards_and_supported_timing() {
        let catalog = EffectCatalog::bundled();
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/official_era_cards.json")).unwrap();
        for name in catalog.cards.keys() {
            assert!(
                records["cards"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|r| r["card_name"].as_str() == Some(name)),
                "{name}"
            );
        }
        assert_eq!(catalog.for_card("Blaster Blade").len(), 2);
        assert_eq!(catalog.for_card("Soul Guiding Elf")[0].timing, Timing::Act);
        assert_eq!(catalog.for_card("Ripple Banshee")[0].counter_blast, 0);
        assert!(catalog.for_card("Unimplemented card").is_empty());
    }
}
