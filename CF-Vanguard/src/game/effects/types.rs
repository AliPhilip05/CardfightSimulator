//! Typed ability definitions and serialized selection shapes.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    OnPlace,
    OnRide,
    RiddenUpon,
    OnAttack,
    AttackStart,
    OnRetired,
    OnGuard,
    OnAttacked,
    GuardStart,
    Intercept,
    OnBoost,
    OnBoosted,
    OnHit,
    OnBoostHit,
    Watch,
    OnReturned,
    OnSoulDropped,
    OnGuardianDropped,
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
    AttackTargetFilter(TargetFilter),
    CalledThisTurn {
        filter: TargetFilter,
        minimum: usize,
    },
    RetiredDuringMain {
        opponent: bool,
    },
    LastDiscardSameName(usize),
    BoostedSameNameCount(usize),
    NotDeclaredMatch,
    LastCardNotFilter(TargetFilter),
    LastChanged(usize),
    LastRode,
    SourceBeingAttacked,
    AttackerVanguard,
    DeclaredMatch,
    LastCardFilter(TargetFilter),
    SourceNotStoodThisTurn,
    NoBooster,
    AttackerFilter(TargetFilter),
    OncePerBattle,
    LastSucceeded,
    LastFailed,
    LastCalled(usize),
    LastRevealed(usize),
    LastMoved(CardZone),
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
        inclusive: bool,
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
    OpponentTurn,
    AttackTargetVanguard,
    AttackTargetRear,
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
    pub effect_filter: Option<TargetFilter>,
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
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct TargetFilter {
    pub zone_objects: Vec<u64>,
    pub instance_id: Option<u64>,
    pub bound_by: Option<u64>,
    pub zone_object_id: Option<u64>,
    pub clan: Option<String>,
    pub race: Option<String>,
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
#[derive(Default)]
pub enum CardZone {
    #[default]
    Deck,
    Hand,
    Soul,
    Damage,
    Drop,
    Bind,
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
    pub opponent: bool,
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
    pub front_only: bool,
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
pub(super) struct ScaledPower {
    pub(super) amount: i32,
    pub(super) query: CountQuery,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawContinuousGrant {
    #[serde(default)]
    pub(super) rear_only: bool,
    #[serde(default)]
    pub(super) front_only: bool,
    pub(super) ability: RawAbility,
    pub(super) target: String,
    #[serde(default)]
    pub(super) filter: TargetFilter,
    #[serde(default)]
    pub(super) other: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UnitAction {
    Bind {
        #[serde(default)]
        return_end: bool,
    },
    Ride {
        #[serde(default)]
        restore_at_end: bool,
    },
    EndTurnMoveThen {
        to: CardZone,
        then: Vec<String>,
        #[serde(skip)]
        compiled: Vec<Effect>,
    },
    Swap,
    SwapSource,
    Remember,
    EndTurnMove {
        to: CardZone,
        #[serde(default)]
        bottom: bool,
        #[serde(default)]
        shuffle: bool,
    },
    BattleCritical {
        amount: i32,
    },
    EndBattleMove {
        to: CardZone,
        bottom: bool,
        #[serde(default)]
        shuffle: bool,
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
    pub max_power: Option<i32>,
    #[serde(default)]
    pub exclude_battle_participants: bool,
    #[serde(default)]
    pub back_only: bool,
    #[serde(default)]
    pub same_column: bool,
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
    Guardian,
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
    pub shuffle_first: bool,
    #[serde(default)]
    pub reveal_selected: bool,
    #[serde(default)]
    pub top_rest: bool,
    #[serde(default)]
    pub face_up: Option<bool>,
    #[serde(default)]
    pub required_grades: Vec<u8>,
    #[serde(default)]
    pub grade_budget: Option<u16>,
    #[serde(default)]
    pub same_grade_as_vanguard: bool,
    #[serde(default)]
    pub source_power: bool,
    #[serde(default)]
    pub miss_destination: Option<SearchDestination>,
    #[serde(default)]
    pub repeat_if_called: bool,
    #[serde(default)]
    pub opponent: bool,
    #[serde(default)]
    pub required_names: Vec<String>,
    #[serde(default)]
    pub drop_rest: bool,
    #[serde(default)]
    pub same_column: bool,
    #[serde(default)]
    pub event_column: bool,
    #[serde(default)]
    pub actions: Vec<UnitAction>,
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
pub(super) struct VanguardBonus {
    pub(super) power: i32,
    pub(super) critical: i32,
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
    BindHand {
        opponent: bool,
        random: bool,
    },
    LockTopDeck {
        opponent: bool,
    },
    ScheduleEnd(Vec<Effect>),
    RememberedActions(Vec<UnitAction>),
    BoostedActions(Vec<UnitAction>),
    CallSourceOpen,
    FieldToDeckOrder,
    ReturnBoundAtEnd,
    PaidRetiredPower,
    ReturnRememberedNames,
    ScheduleBoundRecall {
        count: usize,
    },
    DrawCards {
        count: usize,
        opponent: bool,
    },
    ShuffleDeck,
    CriticalGame(i32),
    GrantSelfGame(Box<Ability>),
    LoseContinuous(TargetFilter),
    NoNormalRide {
        opponent: bool,
    },
    CallEvent {
        open_only: bool,
    },
    CallSourceGuardian,
    ExtraDrive,
    DirectDamageOpponent,
    DrawUpTo {
        count: usize,
        opponent: bool,
    },
    RepeatCount {
        query: CountQuery,
        effects: Vec<Effect>,
    },
    ScaledStat {
        query: CountQuery,
        amount: i32,
        critical: bool,
        battle_only: bool,
        opponent_vanguard: bool,
    },
    RevealSource,
    RevealTop,
    RevealTopDamageFaceDown,
    MoveLastCard(CardZone),
    DeclareName(TargetFilter),
    BattleAllFront,
    PreventBattleDamage,
    RetireGuardian {
        nullify_protection: bool,
    },
    AttackerBattlePower(i32),
    RedirectAttack(TargetFilter),
    DiscardCards {
        count: usize,
        up_to: bool,
        opponent: bool,
        filter: TargetFilter,
    },
    RevealCards {
        count: usize,
        up_to: bool,
        filter: TargetFilter,
    },
    Win,
    UnlockAll,
    OmegaLockOpponent,
    AdditionalClan(String),
    ClanAura {
        clan: String,
        filter: TargetFilter,
    },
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
    SourceActions(Vec<UnitAction>),
    MoveEventBottom(CardZone),
    GuardHandRestriction(TargetFilter),
    NoIntercept,
    MoveEvent(CardZone),
    CallSource,
    CallSourcePlan {
        actions: Vec<UnitAction>,
        same_column: bool,
    },
    RepositionSelf,
    Clause(Box<Ability>),
    ShieldSelf(i32),
    ShieldPerCount {
        amount: i32,
        query: CountQuery,
    },
    TurnAllDamageFaceUp,

    TurnDamage {
        count: usize,
        up_to: bool,
        face_up: bool,
    },
    SearchCall(SearchCall),
    SearchChosenNames {
        plan: SearchCall,
        per_unit: bool,
    },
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
    MoveSelfDrop,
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
    #[serde(default)]
    pub same_column: bool,
    pub action: FieldPayment,
    #[serde(default)]
    pub filter: TargetFilter,
    #[serde(default)]
    pub other: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cost {
    FieldMany {
        payment: FieldCost,
        minimum: usize,
        maximum: usize,
    },
    DeckTop(CardZone),
    RevealHand(TargetFilter),
    RevealMove(CardMove),
    RevealSourceDeck(bool),
    RevealSource,
    RestVanguard(TargetFilter),
    BoundMove {
        to: CardZone,
        bottom: bool,
    },
    Field(FieldCost),
    MoveSource(CardZone),
    TurnSourceDamage,
    MoveCard(CardMove),
    MoveAny(Vec<CardMove>),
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
    pub consume_on_resolution: bool,
    pub printed_index: Option<usize>,
    pub printed_text: Option<String>,
    pub unsupported: Option<String>,
}
