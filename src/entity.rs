use crate::consts::MAX_EFFECTS_PER_CARD;
use crate::consts::MAX_EFFECTS_PER_CARD_DISCARD;
use crate::consts::MAX_EFFECTS_PER_CARD_DRAW;
use crate::consts::MAX_EFFECTS_PER_EVENT_OPTION;
use crate::consts::MAX_EFFECTS_PER_MOVE;
use crate::consts::MAX_EFFECTS_PER_POTION;
use crate::consts::MAX_EFFECTS_PER_RELIC_COMBAT_END;
use crate::consts::MAX_EFFECTS_PER_RELIC_COMBAT_START;
use crate::consts::MAX_EFFECTS_PER_RELIC_COUNTER;
use crate::consts::MAX_EFFECTS_PER_RELIC_ON_PICKUP;
use crate::consts::MAX_EFFECTS_PER_RELIC_ON_REST;
use crate::consts::MAX_EFFECTS_PER_RELIC_TURN_END;
use crate::consts::MAX_EFFECTS_PER_RELIC_TURN_START;
use crate::consts::MAX_MONSTER_MOVES;
use crate::consts::MAX_MOVE_HISTORY;
use crate::effect::EFFECT_ZERO;
use crate::effect::Effect;
use crate::modifier::MODIFIERS_ZERO;
use crate::modifier::Modifiers;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;
use crate::types::CostScope;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use crate::types::PotionName;
use crate::types::PotionRarity;
use crate::types::RelicName;
use crate::types::RelicTier;
use crate::types::RoomKind;
use crate::types::VITALS_ZERO;
use crate::types::Vitals;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityKind {
    Character,
    Monster,
    Card,
    Room,
    Relic,
    Potion,
    EventOption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayRestriction {
    Always,                // Standard Cards. Playable iff the energy cost is met
    Never,                 // Permanently unplayable (curses, statuses, Reflex, Tactician, etc.)
    CardPileDrawEmpty,     // Playable iff the draw pile is empty (Grand Finale only)
    CardPileDrawHasAttack, // Playable iff the draw pile holds an Attack (Secret Weapon only)
    CardPileDrawHasSkill,  // Playable iff the draw pile holds a Skill (Secret Technique only)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CostOverride {
    pub amount: u16,
    pub scope: CostScope,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardCostKind {
    Fixed,
    MinusDiscardsThisTurn,
    GrowsOnDamageInstanceTaken,
    XCost { offset: i8 }, // offset is consumed by the per-play multiplier in `process_card_play`
}

// The kind a move's intent shows; an attack's numbers are its DamagePhysical's
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IntentKind {
    Attack,
    AttackBlock,
    AttackBuff,
    AttackDebuff,
    Block,
    BlockBuff,
    BlockDebuff,
    Buff,
    Debuff,
    DebuffPowerful,
    Escape,
    Sleep,
    Stunned,
    Unknown,
}

// A Monster's own move, made from its template's at spawn
#[derive(Debug, Clone, Copy)]
pub struct MonsterMove {
    pub effects: [Effect; MAX_EFFECTS_PER_MOVE],
    pub effects_len: u8,
    pub intent: IntentKind,
}

// Filler for the slots of a Monster's move array past its length
pub const MONSTER_MOVE_ZERO: MonsterMove = MonsterMove {
    effects: [EFFECT_ZERO; MAX_EFFECTS_PER_MOVE],
    effects_len: 0,
    intent: IntentKind::Unknown,
};

// Fat Entity
#[derive(Debug, Clone, Copy)]
pub struct Entity {
    pub kind: EntityKind,

    // Combatant: Character or Monster
    pub vitals: Vitals,
    pub modifiers: Modifiers,
    pub dead: bool,

    // Shop stock: Card, Relic or Potion. Some while the Shop offers it
    pub price: Option<u16>,

    // Character-only
    pub character_name: &'static str,
    pub character_reward_roll_offset: i8,
    pub character_gold: u16,

    // Monster-only
    pub monster_name: MonsterName,
    pub monster_kind: MonsterKind,
    pub monster_moves: [MonsterMove; MAX_MONSTER_MOVES],
    pub monster_moves_len: u8,
    pub monster_move_current: Option<usize>,
    pub monster_move_effects: [Effect; MAX_EFFECTS_PER_MOVE], // The current move's effects, with the values it locked when chosen (Divider's damage, Multi-Stab's and Nom's hits, Twin Slam's Mode Shift)
    pub monster_move_effects_len: u8,
    pub monster_move_history: [u8; MAX_MOVE_HISTORY],
    pub monster_move_history_exec: [bool; MAX_MOVE_HISTORY], // Per history entry: the chosen move executed; a replaced one never does
    pub monster_move_history_len: u8,
    pub monster_move_uses: [u8; MAX_MONSTER_MOVES],
    pub monster_gold_stolen: u16, // Only used by "Looter" and "Mugger"
    pub monster_curl_up_triggered: bool, // Only used by "Green Louse" and "Red Louse"
    pub monster_half_dead: bool, // At 0 HP but still in its slot and taking its turns; no Card, hit, HP loss or Power reaches it until its rebirth or its next Death

    // Card-only
    pub card_name: CardName,
    pub card_kind: CardKind,
    pub card_color: CardColor,
    pub card_rarity: CardRarity,
    pub card_cost: u16,
    pub card_upgraded: bool,
    pub card_exhaust: bool,
    pub card_ethereal: bool,
    pub card_innate: bool,
    pub card_bottled: bool,
    pub card_retain: bool,
    pub card_play_restriction: PlayRestriction,
    pub card_cost_kind: CardCostKind,
    pub card_cost_override: Option<CostOverride>,
    pub card_free_to_play_once: bool, // Setup / Forethought: the Card's next play costs 0, whatever its cost
    pub card_draw_visible: bool,      // Its draw depth is known; read only while in the draw pile
    pub card_effects_play: [Effect; MAX_EFFECTS_PER_CARD],
    pub card_effects_play_len: u8,
    pub card_effects_discard: [Effect; MAX_EFFECTS_PER_CARD_DISCARD],
    pub card_effects_discard_len: u8,
    pub card_effects_draw: [Effect; MAX_EFFECTS_PER_CARD_DRAW],
    pub card_effects_draw_len: u8,

    // Room-only
    pub room_y: usize,
    pub room_x: usize,
    pub room_kind: RoomKind,
    pub room_edges: u8,
    pub room_burning: bool, // The act's burning elite: marked with the map, and marked until the act ends

    // Relic-only
    pub relic_name: RelicName,
    pub relic_tier: RelicTier,
    pub relic_counter: i16,
    pub relic_used_up: bool,
    pub relic_seq: u16,

    pub relic_effects_combat_start: [Effect; MAX_EFFECTS_PER_RELIC_COMBAT_START],
    pub relic_effects_combat_start_len: u8,
    pub relic_effects_turn_start: [Effect; MAX_EFFECTS_PER_RELIC_TURN_START],
    pub relic_effects_turn_start_len: u8,
    pub relic_effects_turn_end: [Effect; MAX_EFFECTS_PER_RELIC_TURN_END],
    pub relic_effects_turn_end_len: u8,
    pub relic_effects_combat_end: [Effect; MAX_EFFECTS_PER_RELIC_COMBAT_END],
    pub relic_effects_combat_end_len: u8,
    pub relic_effects_on_rest: [Effect; MAX_EFFECTS_PER_RELIC_ON_REST],
    pub relic_effects_on_rest_len: u8,
    pub relic_effects_on_pickup: [Effect; MAX_EFFECTS_PER_RELIC_ON_PICKUP],
    pub relic_effects_on_pickup_len: u8,
    pub relic_counter_reset: i16,
    pub relic_effects_counter: [Effect; MAX_EFFECTS_PER_RELIC_COUNTER],
    pub relic_effects_counter_len: u8,

    // Potion-only
    pub potion_name: PotionName,
    pub potion_rarity: PotionRarity,
    pub potion_combat_only: bool,
    pub potion_doubled: bool,
    pub potion_effects: [Effect; MAX_EFFECTS_PER_POTION],
    pub potion_effects_len: u8,

    // EventOption-only
    pub event_option_effects: [Effect; MAX_EFFECTS_PER_EVENT_OPTION],
    pub event_option_effects_len: u8,
}

// Zero-fill sentinel; used by const constructors and unused arena slots
pub const ENTITY_ZERO: Entity = Entity {
    kind: EntityKind::Character,
    vitals: VITALS_ZERO,
    modifiers: MODIFIERS_ZERO,
    character_name: "",
    character_reward_roll_offset: 0,
    character_gold: 0,
    monster_gold_stolen: 0,
    monster_curl_up_triggered: false,
    monster_half_dead: false,
    monster_name: MonsterName::Cultist,
    monster_kind: MonsterKind::Normal,
    monster_moves: [MONSTER_MOVE_ZERO; MAX_MONSTER_MOVES],
    monster_moves_len: 0,
    monster_move_current: None,
    monster_move_effects: [EFFECT_ZERO; MAX_EFFECTS_PER_MOVE],
    monster_move_effects_len: 0,
    monster_move_history: [0; MAX_MOVE_HISTORY],
    monster_move_history_exec: [false; MAX_MOVE_HISTORY],
    monster_move_history_len: 0,
    monster_move_uses: [0; MAX_MONSTER_MOVES],
    dead: false,
    price: None,
    card_name: CardName::Strike,
    card_kind: CardKind::Attack,
    card_color: CardColor::Colorless,
    card_rarity: CardRarity::Basic,
    card_cost: 0,
    card_upgraded: false,
    card_exhaust: false,
    card_ethereal: false,
    card_innate: false,
    card_bottled: false,
    card_retain: false,
    card_play_restriction: PlayRestriction::Always,
    card_cost_kind: CardCostKind::Fixed,
    card_cost_override: None,
    card_free_to_play_once: false,
    card_draw_visible: false,
    card_effects_play: [EFFECT_ZERO; MAX_EFFECTS_PER_CARD],
    card_effects_play_len: 0,
    card_effects_discard: [EFFECT_ZERO; MAX_EFFECTS_PER_CARD_DISCARD],
    card_effects_discard_len: 0,
    card_effects_draw: [EFFECT_ZERO; MAX_EFFECTS_PER_CARD_DRAW],
    card_effects_draw_len: 0,
    room_y: 0,
    room_x: 0,
    room_kind: RoomKind::CombatBoss,
    room_edges: 0,
    room_burning: false,
    relic_name: RelicName::RingOfTheSnake,
    relic_tier: RelicTier::Starter,
    relic_counter: 0,
    relic_used_up: false,
    relic_seq: 0,
    relic_effects_combat_start: [EFFECT_ZERO; MAX_EFFECTS_PER_RELIC_COMBAT_START],
    relic_effects_combat_start_len: 0,
    relic_effects_turn_start: [EFFECT_ZERO; MAX_EFFECTS_PER_RELIC_TURN_START],
    relic_effects_turn_start_len: 0,
    relic_effects_turn_end: [EFFECT_ZERO; MAX_EFFECTS_PER_RELIC_TURN_END],
    relic_effects_turn_end_len: 0,
    relic_effects_combat_end: [EFFECT_ZERO; MAX_EFFECTS_PER_RELIC_COMBAT_END],
    relic_effects_combat_end_len: 0,
    relic_effects_on_rest: [EFFECT_ZERO; MAX_EFFECTS_PER_RELIC_ON_REST],
    relic_effects_on_rest_len: 0,
    relic_effects_on_pickup: [EFFECT_ZERO; MAX_EFFECTS_PER_RELIC_ON_PICKUP],
    relic_effects_on_pickup_len: 0,
    relic_counter_reset: 0,
    relic_effects_counter: [EFFECT_ZERO; MAX_EFFECTS_PER_RELIC_COUNTER],
    relic_effects_counter_len: 0,
    potion_name: PotionName::Energy,
    potion_rarity: PotionRarity::Common,
    potion_combat_only: true,
    potion_doubled: false,
    potion_effects: [EFFECT_ZERO; MAX_EFFECTS_PER_POTION],
    potion_effects_len: 0,
    event_option_effects: [EFFECT_ZERO; MAX_EFFECTS_PER_EVENT_OPTION],
    event_option_effects_len: 0,
};
