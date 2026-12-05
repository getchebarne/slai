use crate::modifier::ModifierKind;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::CardRarity;
use crate::types::CostScope;
use crate::types::DeltaSign;
use crate::types::Key;
use crate::types::Location;
use crate::types::MonsterName;
use crate::types::RelicName;
use crate::types::RelicTier;
use crate::types::RewardKind;
use crate::types::ShopSlot;

// EffectKind: the shared "what happens" enum
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EffectKind {
    AccuracyResync,
    ActTransition,
    AdventurerSearch,
    BeatOfDeathProc,
    BlockGain {
        amount: u16,
    },
    BlockSet {
        amount: u16,
    },
    BonfireOffer,
    CardAdd {
        card_name: CardName,
        card_pile: CardPile,
        count: u16,
        upgraded: bool,
    },
    CardAddRandom {
        color: CardColor,
        card_kind: Option<CardKind>,
        card_pile: CardPile,
        count: u16,
        cost_zero: Option<CostScope>,
        upgraded: bool,
        rarity: Option<CardRarity>,
    },
    CardAdopt {
        landing: bool, // The second pass, which CardAdopt queues for itself
    },
    CardBottle,
    CardCostMinusDiscards,
    CardDiscard {
        source: DiscardSource,
    },
    CardDiscoverSelect {
        cost_zero: Option<CostScope>,
        card_pile: CardPile,
        copies: u8,
    },
    CardDiscoverRoll {
        card_kind: Option<CardKind>,
        color: CardColor,
        exclude: &'static [CardName],
        count: u8,
    },
    CardDraw {
        count: u16,
    },
    CardDrawIfNoAttacks {
        count: u16,
    },
    CardDrawUpTo {
        amount: u8,
    },
    CardDuplicate {
        card_pile: CardPile,
    },
    CardExhaust,
    CardFreePlaySpend,
    CardMove {
        card_pile: CardPile,
        cost_zero: Option<CostScope>,
    },
    CardNightmareSelect,
    CardNightmareSpawn,
    CardPileEventRollClear,
    CardPlace {
        pile: CardPile,
    },
    BombArm {
        turns: u8,
        damage: u16,
    },
    BombTick {
        seq: u32, // The Bomb's stamp
    },
    LifestealHeal,
    CardPlayRelocate,
    CardPlayFromCardPileDrawTop,
    CardPlayQueueClear,
    CardPurge,
    CardRemove,
    CardRetain,
    CardSetupSelect {
        free: bool,
        bottom: bool,
    },
    CardStasisReturn {
        hand_full: bool, // Fixed as the holder leaves; a full hand sends the Card to the discard pile
    },
    CardStasisSteal,
    CardTransform {
        upgraded: bool,
    },
    CardUpgrade,
    ChestOpen,
    CombatEnd {
        escaped_character: bool,
    },
    CombatStart {
        elite: bool,
    },
    DamageDeal {
        amount: u16,
        lifesteal: bool, // Life Suck
    },
    DamageFinisher {
        damage: u16,
    },
    DamageFlechettes {
        damage: u16,
    },
    DamageMindBlast, // Mind Blast's hit; its play turns it into a DamagePhysical for the draw pile's size
    DamagePhysical {
        amount: u16,
        instances: u16,       // Hits on one target, resolved one at a time
        lifesteal: bool,      // Life Suck
        if_poisoned: bool,    // Bane: a hit that lands only on a Poisoned target
        block_from_hit: bool, // Smash: the attacker gains block equal to the hit's computed damage
        scaled_at: ScaledAt,
    },
    Death {
        with_leader: bool, // A Minion its leader's death takes down
    },
    DebuffsClear,
    DefensiveMode,
    DistractionAdd,
    DuVuDollRecount,
    EnergyDelta {
        sign: DeltaSign,
        amount: u16,
    },
    EscapePlanCheck {
        block: u16,
    },
    EventAdvanceStage {
        delta: i8,
    },
    EventClose,
    EventConsume,
    FaceMonster, // The Surrounded Character turns to its target, so Back Attack moves to the other Monster
    Gamble {
        choose_discards: bool,
    },
    GambleDraw {
        discards_before: u16, // This turn's discards as the Gamble began
    },
    GameOver,
    GiryaLift,
    GlassKnifeDecay {
        delta: i16,
    },
    GoldDelta {
        sign: DeltaSign,
        amount: Amount,
    },
    GoldSteal {
        amount: u8,
    },
    HalfDeadRebirth,
    HandOfGreedProc {
        gold: u16,
    },
    HealthDelta {
        sign: DeltaSign,
        amount: Amount,
    },
    HealthSet {
        amount: Amount,
    },
    HeelHookProc {
        damage: u16,
    },
    HexaghostBurnIncrease {
        count: u8,
    },
    JoustBet {
        on_owner: bool,
    },
    KeyObtain {
        key: Key,
    },
    KeySapphireLink,
    KnowingSkullCostBump,
    LagavulinWake,
    LibraryCardsRoll, // The Library's offer: 20 Cards into the event's roll, for its selection
    MatchFlipSeen,
    MatchFlipUnseen,
    MausoleumOpen,
    MaxHealthDelta {
        sign: DeltaSign,
        amount: Amount,
    },
    MayhemProc,
    ModifierDelta {
        modifier_kind: ModifierKind,
        stacks: i16,
    },
    ModifierMultiply {
        modifier_kind: ModifierKind,
        factor: u8,
    },
    ModifierRemove {
        modifier_kind: ModifierKind,
    },
    ModifierStrengthNegativeRemove,
    ModifierTick,
    MonsterEscape,
    MonsterRemove,
    MonsterSpawn {
        name: MonsterName,
        minion: bool, // The Gremlin Leader's and Reptomancer's summons
        slot: usize,
    },
    MonsterSplit {
        name: MonsterName,
        slot_offset: isize,
    },
    MonsterSummon {
        summon: &'static Summon,
    },
    MoveExecute,
    MoveUpdate {
        move_override: Option<usize>,
    },
    NeowCardsRoll {
        colorless: bool,
        rare_only: bool,
    }, // Neow's card offer: 3 Cards into the event's roll, for its selection
    NoOp,
    PhilosopherStoneProc,
    PoisonTick {
        amount: u16,
    },
    PotionAddRandom {
        limited: bool,
        uniform: bool,
    },
    PotionAdopt,
    PotionDiscard,
    PotionUse {
        at_selection: bool, // Drunk while a selection waits
    },
    RelicAdopt,
    RelicGrantPool {
        pool: &'static [RelicName],
    },
    RelicGrantRandom {
        tier: Option<RelicTier>,
        exclusion: RelicExclusion,
    },
    RelicGrantSpecific {
        name: RelicName,
    },
    RelicLose,
    RestDig,
    RestSiteConsume,
    RestSmith,
    RestToke,
    RitualDaggerProc {
        bump: u16,
    },
    RewardRollCards {
        bundles: u8,
        trigger: RewardRollTrigger,
    },
    RewardRollGold {
        amount: Amount,
    },
    RewardRollPotions {
        count: u8,
        trigger: RewardRollTrigger,
    },
    RelicRewardRemoveOne,
    RewardRollRelic {
        roll: RelicRoll,
        exclusion: RelicExclusion,
    },
    RewardTake {
        reward_kind: RewardKind,
    },
    RoomEnter {
        location: Location,
        landing: bool, // The second pass, which RoomEnter queues behind the entry Relics' gold
    },
    RoomExit,
    RoomSelect,
    ScrapOozeReach {
        chance: u8,
        advance_on_miss: bool,
    },
    SetCostOverride {
        amount: u16,
        only_reduce: bool,
        random: bool,
        scope: CostScope,
    },
    ShopBuild,
    ShopBuy {
        slot: ShopSlot,
    },
    ShopPurge,
    ShuffleCardPileDiscardIntoCardPileDraw,
    ShuffleRelicHooks,
    SingingBowlProc,
    SkewerProc {
        damage: u16,
    }, // One per X of Skewer's play: scales its damage as the play starts and queues one hit at the back that keeps it
    SlowProc,
    SneakyStrikeProc {
        energy: u8,
    },
    StormOfSteelProc {
        upgraded: bool,
    },
    StrengthLoseTemp {
        stacks: i16,
    },
    TimeWarpProc,
    TurnEndCharacter {
        stage: TurnEndCharacterStage,
    },
    TurnEndMonster,
    TurnMonsters {
        stage: TurnMonstersStage,
    },
    TurnStartCharacter,
    TurnStartMonster,
    UnceasingTopDraw,
    UnloadDiscard,
    WheelSpin,
}

// A summoner's data, one static per summoner, so `MonsterSummon` carries a single reference
#[derive(Debug, PartialEq)]
pub struct Summon {
    pub pool: &'static [MonsterName], // Rolled as the summon lands; a repeated name weighs more
    pub posts: &'static [usize],      // Roster slots in fill order; the first empty one is taken
    pub minion: bool,
}

// How far the staged Relic is already resolved; each variant rolls only what remains
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RelicRoll {
    Thresholds { th_common: u8, th_uncommon: u8 },
    Tier(RelicTier),
    Pool(&'static [RelicName]), // Uniform over the unowned entries; Circlet when all are owned
    Name(RelicName),
}

// Redraw loops around the relic draw
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RelicExclusion {
    Unfiltered,
    Screenless,  // Skip Bottles and Whetstone
    NonCampfire, // Skip Girya, Shovel, Peace Pipe
}

// Who is asking for a reward roll
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RewardRollTrigger {
    CallingBell,
    Cauldron,
    CombatBoss,
    CombatElite,
    CombatMonster,
    DreamCatcher,
    EventFight,
    EventFightUnpaid,
    Lab,
    NeowPotions,
    Orrery,
    SensoryStone,
    SmokeBomb,
    TinyHouse,
    WomanInBlue,
}

// Origin tag the CardDiscard handler branches on
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DiscardSource {
    Explicit,
    ExplicitRelicsFirst, // Unload and the Gamble selection: the discard Relics fire before the Card's own discard effects
    EndOfTurn,
}

// Origin tag the CardPlay handler branches on; Replay is a Burst / Duplication replay of the Card itself
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlaySource {
    Hand,
    DrawTop,
    Replay,
    ReplayCopy { id_card_original: usize }, // Necronomicon's replay of a copy of the Card; the copy's changes to itself land on the original
    TurnEnd { hand_size: u16 }, // A Card playing itself out of hand; Regret loses the hand size as the turn ended
}

// The Character's turn end, each stage waiting for everything queued before it
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TurnEndCharacterStage {
    FirstPass, // The turn-end Relics, Plated Armor and the Cards that play themselves out of hand
    Landing,   // The per-turn cost resets, Regeneration and the other end-of-turn Modifier hooks
    Discard,   // The hand as the hooks left it: Ethereal Cards exhaust, the rest are discarded
}

// The Monsters' half of the round, each stage waiting for everything queued before it
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TurnMonstersStage {
    TurnStarts, // Every Monster's turn starts, its Poison tick with it
    Moves,      // Every Monster in the roster acts in slot order, a half-dead one included
    RoundEnd,   // Every Monster's turn ends, then the Character's next turn starts
}

// A Card play waiting in the card play queue; it starts once every queued effect has resolved
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardPlay {
    pub id_card: usize,
    pub id_target: Option<usize>,
    pub play_source: PlaySource,
    pub energy: u16,         // Fixed when queued; X-cost Cards read it as X
    pub cost_effective: u16, // Fixed when queued; the play's cost, which a hand play pays and Wrist Blade and Necronomicon read
    pub draw_pile_size: u16, // Fixed when queued; Mind Blast hits for it
}

// Which value a Relative amount's fraction reads: the current one, or the one the event opened with
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReadAt {
    Now,
    EventOpen,
}

// When a hit's amount is scaled: as it's dealt, or already as its play started (Skewer)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScaledAt {
    Now,
    PlayStart,
}

// How a Relative amount rounds its fraction
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rounding {
    Truncate,       // Rounded down
    TruncateMinOne, // Rounded down, then raised to at least 1
    HalfUp,         // Rounded half-up
    Ceil,           // Rounded up
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Amount {
    Absolute(u16),
    Relative {
        numerator: u8,
        denominator: u8,
        rounding: Rounding,
        read_at: ReadAt,
    },
    Range {
        min: u16,
        max: u16,
    },
}

// Source pool for a Resolve effect
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CandidatePool {
    CardPileHand,
    Character,
    Monsters,
    MonsterSelected,
    Source,
    CardPileDiscover,
    CardPileDeck,
    CardPileDraw,
    CardPileDiscard,
    CardPileExhaust,
    CardPileEventRoll,
    RelicEventRoll,
    PotionEventRoll,
}

// Only Card pools are ever multi-selection
pub const fn pool_is_cards(pool: CandidatePool) -> bool {
    matches!(
        pool,
        CandidatePool::CardPileHand
            | CandidatePool::CardPileDiscover
            | CandidatePool::CardPileDeck
            | CandidatePool::CardPileDraw
            | CandidatePool::CardPileDiscard
            | CandidatePool::CardPileExhaust
            | CandidatePool::CardPileEventRoll
    )
}

// Input selections above one pick several entities, which only Card pools hold
pub const fn is_multi_selection(selection_kind: SelectionKind) -> bool {
    match selection_kind {
        SelectionKind::Input { count } | SelectionKind::InputUpTo { count } => count > 1,
        _ => false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CandidateFilter {
    // Compare against `Entity` fields
    Upgradeable,
    CardKindAttack,
    CardKindSkill,
    CardKindPower,
    CardKindCurse,
    Costed,
    NotBottled,
    NotBoundCurse,

    // Compare against the `Target::Resolve` context
    NotSource,
    NotSourceUnlessAlone,

    // Compare against `Entity` modifiers
    NotIntangible,
    NotMinion,

    // Starter-Card predicates (Vampires, Back to Basics, Pandora's Box)
    Starter, // Strike or Defend
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SelectionKind {
    All,
    Single,
    Random { count: u8 },
    // At count 0, a pick with nothing left to choose: it resolves to the picked ids, in pick order, without reading the pool or filters
    Input { count: u16 },
    InputUpTo { count: u16 },
}

// How an effect finds its targets at dequeue: the pool and filters against live state, then the selection kind; a pick at count 0 takes its picked ids instead
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetRule {
    pub candidate_pool: CandidatePool,
    // Left to right, Costed and NotSourceUnlessAlone last; an empty list keeps every candidate
    pub filters: &'static [CandidateFilter],
    pub selection_kind: SelectionKind,
}

// A queued effect's target: an entity known at queue time (Direct), or a TargetRule run against live state at dequeue
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    Direct(usize),
    Resolve(TargetRule),
}

// An effect as content defines it; it can't name an entity
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectTemplate {
    pub effect_kind: EffectKind,
    pub target_rule: Option<TargetRule>, // None when it resolves no target: the kind takes none, or its queuer aims it (Distilled Chaos)
}

// A unit of work, as entities store it and the queue runs it
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effect {
    pub effect_kind: EffectKind,
    pub target: Option<Target>, // None still dispatches, with no targets; a Resolve that finds none dispatches nothing
}

// A template as a unit of work; its target rule resolves at dequeue
pub const fn effect_from_template(effect_template: EffectTemplate) -> Effect {
    Effect {
        effect_kind: effect_template.effect_kind,
        target: match effect_template.target_rule {
            Some(target_rule) => Some(Target::Resolve(target_rule)),
            None => None,
        },
    }
}

// A template's list as an Entity's Effect array, EFFECT_ZERO past the list
pub const fn effects_from_templates<const N: usize>(
    effect_templates: &[EffectTemplate],
) -> [Effect; N] {
    let mut effects = [EFFECT_ZERO; N];
    let mut idx = 0;
    while idx < effect_templates.len() {
        effects[idx] = effect_from_template(effect_templates[idx]);
        idx += 1;
    }

    effects
}

// Filler for the slots of an Entity's Effect arrays past their lengths
pub const EFFECT_ZERO: Effect = Effect {
    effect_kind: EffectKind::NoOp,
    target: None,
};

// Filler for the slots of a template's EffectTemplate arrays past their lengths
pub const EFFECT_TEMPLATE_ZERO: EffectTemplate = EffectTemplate {
    effect_kind: EffectKind::NoOp,
    target_rule: None,
};

// The TargetRule shapes static defs use almost everywhere
pub const TARGET_CHARACTER: TargetRule = TargetRule {
    candidate_pool: CandidatePool::Character,
    filters: &[],
    selection_kind: SelectionKind::Single,
};

// Accuracy's sweep of one pool: every Shiv in it resets to its printed damage plus Accuracy
pub const fn effect_accuracy_resync(candidate_pool: CandidatePool) -> Effect {
    Effect {
        effect_kind: EffectKind::AccuracyResync,
        target: Some(Target::Resolve(TargetRule {
            candidate_pool,
            filters: &[],
            selection_kind: SelectionKind::All,
        })),
    }
}

pub const EFFECT_ACCURACY_RESYNC_HAND: Effect = effect_accuracy_resync(CandidatePool::CardPileHand);

// Du-Vu Doll's recount, queued by its pickup and by every Card landing in or purged from the deck
pub const EFFECT_DU_VU_DOLL_RECOUNT: Effect = Effect {
    effect_kind: EffectKind::DuVuDollRecount,
    target: None,
};

// Discover selection: choose 1 of the rolled Cards, or none if skippable; cost break, destination and copies vary by caller
pub const fn effect_discover_select(
    cost_zero: Option<CostScope>,
    pile: CardPile,
    copies: u8,
    skippable: bool,
) -> EffectTemplate {
    let selection_kind = if skippable {
        SelectionKind::InputUpTo { count: 1 }
    } else {
        SelectionKind::Input { count: 1 }
    };
    EffectTemplate {
        effect_kind: EffectKind::CardDiscoverSelect {
            cost_zero,
            card_pile: pile,
            copies,
        },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDiscover,
            filters: &[],
            selection_kind,
        }),
    }
}

// The selection outlives the roster slot, so a lethal hit still resolves a target
pub const TARGET_MONSTER_SELECTED: TargetRule = TargetRule {
    candidate_pool: CandidatePool::MonsterSelected,
    filters: &[],
    selection_kind: SelectionKind::Single,
};

pub const TARGET_SOURCE: TargetRule = TargetRule {
    candidate_pool: CandidatePool::Source,
    filters: &[],
    selection_kind: SelectionKind::Single,
};

pub const TARGET_MONSTERS_ALL: TargetRule = TargetRule {
    candidate_pool: CandidatePool::Monsters,
    filters: &[],
    selection_kind: SelectionKind::All,
};
