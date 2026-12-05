use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::move_attack;
use crate::monsters::move_attack_debuff;
use crate::monsters::move_debuff;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

// A17+ Tail Whip also applies Weak
static MOVE_TAIL_WHIP_10_A17: MonsterMoveTemplate = make_monster_move_template(
    "Tail Whip",
    &[
        EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: 10,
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
                stacks: 2,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Vulnerable,
                stacks: 2,
            },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
    IntentKind::AttackDebuff,
);

static MOVE_GLARE: MonsterMoveTemplate = move_debuff(
    "Perplexing Glare",
    ModifierKind::Confusion,
    1,
    IntentKind::DebuffPowerful,
);
static MOVE_BITE_15: MonsterMoveTemplate = move_attack("Bite", 15, 1);
static MOVE_BITE_18: MonsterMoveTemplate = move_attack("Bite", 18, 1);
static MOVE_TAIL_WHIP_8: MonsterMoveTemplate =
    move_attack_debuff("Tail Whip", 8, ModifierKind::Vulnerable, 2);
static MOVE_TAIL_WHIP_10: MonsterMoveTemplate =
    move_attack_debuff("Tail Whip", 10, ModifierKind::Vulnerable, 2);

static MOVES_ASC0: [MonsterMoveTemplate; 3] = [MOVE_GLARE, MOVE_BITE_15, MOVE_TAIL_WHIP_8];
static MOVES_ASC2: [MonsterMoveTemplate; 3] = [MOVE_GLARE, MOVE_BITE_18, MOVE_TAIL_WHIP_10];
static MOVES_ASC17: [MonsterMoveTemplate; 3] = [MOVE_GLARE, MOVE_BITE_18, MOVE_TAIL_WHIP_10_A17];

const IDX_MOVE_GLARE: usize = 0;
const IDX_MOVE_BITE: usize = 1;
const IDX_MOVE_TAIL_WHIP: usize = 2;

pub static SNECKO: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Snecko,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (114, 120)), (7, (120, 125))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_snecko(
    move_current: Option<usize>,
    move_history: &[u8],
    rng: &mut impl Rng,
) -> usize {
    if move_current.is_none() {
        return IDX_MOVE_GLARE;
    }
    if rng.random_range(0..=99) < 40
        || move_history.ends_with(&[IDX_MOVE_BITE as u8, IDX_MOVE_BITE as u8])
    {
        IDX_MOVE_TAIL_WHIP
    } else {
        IDX_MOVE_BITE
    }
}
