use crate::consts::HEXAGHOST_DIVIDER_HITS;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_SOURCE;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::move_attack;
use crate::monsters::move_attack_card_add;
use crate::types::CardName;
use crate::types::MonsterKind;
use crate::types::MonsterName;

const INFERNO_HITS: u8 = 6;

// Inferno: six hits then the burn upgrade
const fn move_inferno(damage: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Inferno",
        &[
            EffectTemplate {
                effect_kind: EffectKind::DamagePhysical {
                    amount: damage,
                    instances: INFERNO_HITS as u16,
                    lifesteal: false,
                    if_poisoned: false,
                    block_from_hit: false,
                    scaled_at: ScaledAt::Now,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::HexaghostBurnIncrease { count: 3 },
                target_rule: None,
            },
        ],
        IntentKind::AttackDebuff,
    )
}

// First move: essentially a no-op
static MOVE_ACTIVATE: MonsterMoveTemplate =
    make_monster_move_template("Activate", &[], IntentKind::Unknown);

// Divider damage (HP/12+1 x 6); the 0 damage is a placeholder, locked in at move selection
static MOVE_DIVIDER: MonsterMoveTemplate = move_attack("Divider", 0, HEXAGHOST_DIVIDER_HITS);

static MOVE_SEAR_BURN_1_NORMAL: MonsterMoveTemplate =
    move_attack_card_add("Sear", 6, CardName::Burn, 1, false);
static MOVE_SEAR_BURN_1_UPGRADED: MonsterMoveTemplate =
    move_attack_card_add("Sear", 6, CardName::Burn, 1, true);
static MOVE_SEAR_BURN_2_NORMAL: MonsterMoveTemplate =
    move_attack_card_add("Sear", 6, CardName::Burn, 2, false);
static MOVE_SEAR_BURN_2_UPGRADED: MonsterMoveTemplate =
    move_attack_card_add("Sear", 6, CardName::Burn, 2, true);

static MOVE_TACKLE_5: MonsterMoveTemplate = move_attack("Tackle", 5, 2);
static MOVE_TACKLE_6: MonsterMoveTemplate = move_attack("Tackle", 6, 2);

static MOVE_INFLAME_2: MonsterMoveTemplate = make_monster_move_template(
    "Inflame",
    &[
        EffectTemplate {
            effect_kind: EffectKind::BlockGain { amount: 12 },
            target_rule: Some(TARGET_SOURCE),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Strength,
                stacks: 2,
            },
            target_rule: Some(TARGET_SOURCE),
        },
    ],
    IntentKind::BlockBuff,
);
static MOVE_INFLAME_3: MonsterMoveTemplate = make_monster_move_template(
    "Inflame",
    &[
        EffectTemplate {
            effect_kind: EffectKind::BlockGain { amount: 12 },
            target_rule: Some(TARGET_SOURCE),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Strength,
                stacks: 3,
            },
            target_rule: Some(TARGET_SOURCE),
        },
    ],
    IntentKind::BlockBuff,
);

// Inferno: 6 hits + Burn increase (upgrade existing Burns + add 3 upgraded)
static MOVE_INFERNO_2: MonsterMoveTemplate = move_inferno(2);
static MOVE_INFERNO_3: MonsterMoveTemplate = move_inferno(3);

// Asc 0-3: Tackle 5, Inferno 2, Sear 1 Burn, Inflame +2 Str
static MOVES_ASC0: [MonsterMoveTemplate; 7] = [
    MOVE_ACTIVATE,
    MOVE_DIVIDER,
    MOVE_SEAR_BURN_1_NORMAL,
    MOVE_SEAR_BURN_1_UPGRADED,
    MOVE_TACKLE_5,
    MOVE_INFLAME_2,
    MOVE_INFERNO_2,
];
// Asc 4-18: Tackle 6, Inferno 3 (HP shifts to 264 at Asc 9 — moves unchanged)
static MOVES_ASC4: [MonsterMoveTemplate; 7] = [
    MOVE_ACTIVATE,
    MOVE_DIVIDER,
    MOVE_SEAR_BURN_1_NORMAL,
    MOVE_SEAR_BURN_1_UPGRADED,
    MOVE_TACKLE_6,
    MOVE_INFLAME_2,
    MOVE_INFERNO_3,
];
// Asc 19+: Sear 2 Burns, Inflame +3 Str
static MOVES_ASC19: [MonsterMoveTemplate; 7] = [
    MOVE_ACTIVATE,
    MOVE_DIVIDER,
    MOVE_SEAR_BURN_2_NORMAL,
    MOVE_SEAR_BURN_2_UPGRADED,
    MOVE_TACKLE_6,
    MOVE_INFLAME_3,
    MOVE_INFERNO_3,
];

const IDX_MOVE_ACTIVATE: usize = 0;
pub const IDX_MOVE_DIVIDER: usize = 1;
pub const IDX_MOVE_SEAR_PRE: usize = 2;
pub const IDX_MOVE_SEAR_POST: usize = 3;
const IDX_MOVE_TACKLE: usize = 4;
const IDX_MOVE_INFLAME: usize = 5;
const IDX_MOVE_INFERNO: usize = 6;

pub static HEXAGHOST: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Hexaghost,
    kind: MonsterKind::Boss,
    health_tiers: &[(0, (250, 250)), (9, (264, 264))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (4, &[&MOVES_ASC4]),
        (19, &[&MOVES_ASC19]),
    ],
    modifier_tiers: &[],
};

// Cycle slot -> move idx, with Sear variant chosen by `has_inferno`
fn cycle_slot(slot: usize, has_inferno: bool) -> usize {
    let sear = if has_inferno {
        IDX_MOVE_SEAR_POST
    } else {
        IDX_MOVE_SEAR_PRE
    };
    match slot {
        0 | 2 | 5 => sear,
        1 | 4 => IDX_MOVE_TACKLE,
        3 => IDX_MOVE_INFLAME,
        6 => IDX_MOVE_INFERNO,
        _ => unreachable!("Hexaghost cycle slot out of range: {slot}"),
    }
}

pub fn get_next_move_hexaghost(move_current: Option<usize>, move_history: &[u8]) -> usize {
    if move_current.is_none() {
        return IDX_MOVE_ACTIVATE;
    }
    let move_last = *move_history
        .last()
        .expect("`move_history` cannot be empty here") as usize;

    if move_last == IDX_MOVE_ACTIVATE {
        return IDX_MOVE_DIVIDER;
    }

    // Calculate if Inferno has already occured
    let has_inferno = move_history
        .iter()
        .any(|&idx_move| idx_move == IDX_MOVE_INFERNO as u8);

    // Cycle start
    if move_last == IDX_MOVE_DIVIDER || move_last == IDX_MOVE_INFERNO {
        return cycle_slot(0, has_inferno);
    }

    // Mid-cycle: walk back to most recent Divider/Inferno anchor; `slot` = moves since
    let mut slot = 0usize;
    for &move_ in move_history.iter().rev() {
        if move_ == IDX_MOVE_DIVIDER as u8 || move_ == IDX_MOVE_INFERNO as u8 {
            break;
        }
        slot += 1;
    }
    cycle_slot(slot, has_inferno)
}
