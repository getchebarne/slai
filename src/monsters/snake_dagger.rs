use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ReadAt;
use crate::effect::Rounding;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::effect::TARGET_SOURCE;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack_card_add;
use crate::types::CardName;
use crate::types::DeltaSign;
use crate::types::MonsterKind;
use crate::types::MonsterName;

static MOVE_STAB: MonsterMoveTemplate = move_attack_card_add("Stab", 9, CardName::Wound, 1, false);

// Explode: the hit, then the dagger loses its whole health
static MOVE_EXPLODE: MonsterMoveTemplate = make_monster_move_template(
    "Explode",
    &[
        EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: 25,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::HealthDelta {
                sign: DeltaSign::Loss,
                amount: Amount::Relative {
                    numerator: 1,
                    denominator: 1,
                    rounding: Rounding::Truncate,
                    read_at: ReadAt::Now,
                },
            },
            target_rule: Some(TARGET_SOURCE),
        },
    ],
    IntentKind::Attack,
);

static MOVES: [MonsterMoveTemplate; 2] = [MOVE_STAB, MOVE_EXPLODE];

const IDX_MOVE_STAB: usize = 0;
const IDX_MOVE_EXPLODE: usize = 1;

pub static SNAKE_DAGGER: MonsterTemplate = MonsterTemplate {
    name: MonsterName::SnakeDagger,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (20, 25))],
    block_tiers: &[],
    move_tiers: &[(0, &[&MOVES])],
    modifier_tiers: &[(0, &[modifier_fixed(ModifierKind::Minion, 1)])],
};

// Stab first, Explode after
pub fn get_next_move_snake_dagger(move_history: &[u8]) -> usize {
    if move_history.is_empty() {
        IDX_MOVE_STAB
    } else {
        IDX_MOVE_EXPLODE
    }
}
