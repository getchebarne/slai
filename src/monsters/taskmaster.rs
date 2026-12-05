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
use crate::monsters::move_attack_card_add;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::MonsterKind;
use crate::types::MonsterName;

// A18+ Scouring Whip also ramps Strength every turn
static MOVE_SCOURING_WHIP_A18: MonsterMoveTemplate = make_monster_move_template(
    "Scouring Whip",
    &[
        EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: 7,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::CardAdd {
                card_name: CardName::Wound,
                card_pile: CardPile::Discard,
                count: 3,
                upgraded: false,
            },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Strength,
                stacks: 1,
            },
            target_rule: Some(TARGET_SOURCE),
        },
    ],
    IntentKind::AttackDebuff,
);

static MOVE_SCOURING_WHIP_W1: MonsterMoveTemplate =
    move_attack_card_add("Scouring Whip", 7, CardName::Wound, 1, false);
static MOVE_SCOURING_WHIP_W2: MonsterMoveTemplate =
    move_attack_card_add("Scouring Whip", 7, CardName::Wound, 2, false);

static MOVES_ASC0: [MonsterMoveTemplate; 1] = [MOVE_SCOURING_WHIP_W1];
static MOVES_ASC3: [MonsterMoveTemplate; 1] = [MOVE_SCOURING_WHIP_W2];
static MOVES_ASC18: [MonsterMoveTemplate; 1] = [MOVE_SCOURING_WHIP_A18];

pub static TASKMASTER: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Taskmaster,
    kind: MonsterKind::Elite,
    health_tiers: &[(0, (54, 60)), (8, (57, 64))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (3, &[&MOVES_ASC3]),
        (18, &[&MOVES_ASC18]),
    ],
    modifier_tiers: &[],
};

// Doesn't have an AI: always uses Scouring Whip
