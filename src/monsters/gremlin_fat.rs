use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::move_attack_debuff;
use crate::types::MonsterKind;
use crate::types::MonsterName;

static MOVE_SMASH_4_W1: MonsterMoveTemplate = move_attack_debuff("Smash", 4, ModifierKind::Weak, 1);
static MOVE_SMASH_5_W1: MonsterMoveTemplate = move_attack_debuff("Smash", 5, ModifierKind::Weak, 1);
static MOVE_SMASH_5_W1_F1: MonsterMoveTemplate = make_monster_move_template(
    "Smash",
    &[
        EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: 5,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Weak,
                stacks: 1,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Frail,
                stacks: 1,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
    IntentKind::AttackDebuff,
);
static MOVES_ASC0: [MonsterMoveTemplate; 1] = [MOVE_SMASH_4_W1];
static MOVES_ASC2: [MonsterMoveTemplate; 1] = [MOVE_SMASH_5_W1];
static MOVES_ASC17: [MonsterMoveTemplate; 1] = [MOVE_SMASH_5_W1_F1];

pub static GREMLIN_FAT: MonsterTemplate = MonsterTemplate {
    name: MonsterName::GremlinFat,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (13, 17)), (7, (14, 18))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[],
};
