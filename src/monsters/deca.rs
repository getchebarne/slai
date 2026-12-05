use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::MonsterKind;
use crate::types::MonsterName;

// Beam: two hits, then 2 Dazed into the discard pile
const fn move_beam(damage: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Beam",
        &[
            EffectTemplate {
                effect_kind: EffectKind::DamagePhysical {
                    amount: damage,
                    instances: 2,
                    lifesteal: false,
                    if_poisoned: false,
                    block_from_hit: false,
                    scaled_at: ScaledAt::Now,
                },
                target_rule: Some(TARGET_CHARACTER),
            },
            EffectTemplate {
                effect_kind: EffectKind::CardAdd {
                    card_name: CardName::Dazed,
                    card_pile: CardPile::Discard,
                    count: 2,
                    upgraded: false,
                },
                target_rule: None,
            },
        ],
        IntentKind::AttackDebuff,
    )
}

static MOVE_BEAM_10: MonsterMoveTemplate = move_beam(10);
static MOVE_BEAM_12: MonsterMoveTemplate = move_beam(12);

// Square of Protection: 16 block to every living Monster, Deca included
static MOVE_SQUARE_OF_PROTECTION: MonsterMoveTemplate = make_monster_move_template(
    "Square of Protection",
    &[EffectTemplate {
        effect_kind: EffectKind::BlockGain { amount: 16 },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
    IntentKind::Block,
);

// The A19 Square: the block, then 3 Plated Armor to every living Monster
static MOVE_SQUARE_OF_PROTECTION_PLATED_ARMOR: MonsterMoveTemplate = make_monster_move_template(
    "Square of Protection",
    &[
        EffectTemplate {
            effect_kind: EffectKind::BlockGain { amount: 16 },
            target_rule: Some(TARGET_MONSTERS_ALL),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::PlatedArmor,
                stacks: 3,
            },
            target_rule: Some(TARGET_MONSTERS_ALL),
        },
    ],
    IntentKind::BlockBuff,
);

static MOVES_ASC0: [MonsterMoveTemplate; 2] = [MOVE_BEAM_10, MOVE_SQUARE_OF_PROTECTION];
static MOVES_ASC4: [MonsterMoveTemplate; 2] = [MOVE_BEAM_12, MOVE_SQUARE_OF_PROTECTION];
static MOVES_ASC19: [MonsterMoveTemplate; 2] =
    [MOVE_BEAM_12, MOVE_SQUARE_OF_PROTECTION_PLATED_ARMOR];

const IDX_MOVE_BEAM: usize = 0;
const IDX_MOVE_SQUARE_OF_PROTECTION: usize = 1;

pub static DECA: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Deca,
    kind: MonsterKind::Boss,
    health_tiers: &[(0, (250, 250)), (9, (265, 265))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (4, &[&MOVES_ASC4]),
        (19, &[&MOVES_ASC19]),
    ],
    modifier_tiers: &[
        (0, &[modifier_fixed(ModifierKind::Artifact, 2)]),
        (19, &[modifier_fixed(ModifierKind::Artifact, 3)]),
    ],
};

// Strict alternation that opens with Beam
pub fn get_next_move_deca(move_current: Option<usize>) -> usize {
    if move_current == Some(IDX_MOVE_BEAM) {
        IDX_MOVE_SQUARE_OF_PROTECTION
    } else {
        IDX_MOVE_BEAM
    }
}
