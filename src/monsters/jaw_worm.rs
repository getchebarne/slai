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
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::monsters::move_block_buff;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

static MOVE_CHOMP_11: MonsterMoveTemplate = move_attack("Chomp", 11, 1);
static MOVE_CHOMP_12: MonsterMoveTemplate = move_attack("Chomp", 12, 1);
static MOVE_THRASH: MonsterMoveTemplate = make_monster_move_template(
    "Thrash",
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
            effect_kind: EffectKind::BlockGain { amount: 5 },
            target_rule: Some(TARGET_SOURCE),
        },
    ],
    IntentKind::AttackBlock,
);
static MOVE_BELLOW_3_6: MonsterMoveTemplate = move_block_buff("Bellow", 6, 3);
static MOVE_BELLOW_4_6: MonsterMoveTemplate = move_block_buff("Bellow", 6, 4);
static MOVE_BELLOW_5_9: MonsterMoveTemplate = move_block_buff("Bellow", 9, 5);
static MOVES_ASC0: [MonsterMoveTemplate; 3] = [MOVE_CHOMP_11, MOVE_BELLOW_3_6, MOVE_THRASH];
static MOVES_ASC2: [MonsterMoveTemplate; 3] = [MOVE_CHOMP_12, MOVE_BELLOW_4_6, MOVE_THRASH];
static MOVES_ASC17: [MonsterMoveTemplate; 3] = [MOVE_CHOMP_12, MOVE_BELLOW_5_9, MOVE_THRASH];

const IDX_MOVE_CHOMP: usize = 0;
const IDX_MOVE_BELLOW: usize = 1;
const IDX_MOVE_THRASH: usize = 2;

pub static JAW_WORM: MonsterTemplate = MonsterTemplate {
    name: MonsterName::JawWorm,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (40, 44)), (7, (42, 46))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[],
};

// The Jaw Worm Horde's worm: the Jaw Worm spawned with its Bellow's Strength and block
pub static JAW_WORM_HARD: MonsterTemplate = MonsterTemplate {
    name: MonsterName::JawWormHard,
    kind: MonsterKind::Normal,
    health_tiers: JAW_WORM.health_tiers,
    block_tiers: &[(0, 6), (17, 9)],
    move_tiers: JAW_WORM.move_tiers,
    modifier_tiers: &[
        (0, &[modifier_fixed(ModifierKind::Strength, 3)]),
        (2, &[modifier_fixed(ModifierKind::Strength, 4)]),
        (17, &[modifier_fixed(ModifierKind::Strength, 5)]),
    ],
};

pub fn get_next_move_jaw_worm(
    move_current: Option<usize>,
    move_history: &[u8],
    rng: &mut impl Rng,
) -> usize {
    if move_current.is_none() {
        return IDX_MOVE_CHOMP;
    }

    get_next_move_jaw_worm_hard(move_history, rng)
}

// No opening Chomp: the first move rolls on an empty history, which has no last move
pub fn get_next_move_jaw_worm_hard(move_history: &[u8], rng: &mut impl Rng) -> usize {
    let roll = rng.random_range(0..=99);
    let move_last = move_history.last().copied();

    if roll < 25 {
        if move_last == Some(IDX_MOVE_CHOMP as u8) {
            return if rng.random_bool(0.5625) {
                IDX_MOVE_BELLOW
            } else {
                IDX_MOVE_THRASH
            };
        }
        IDX_MOVE_CHOMP
    } else if roll < 55 {
        if move_history.ends_with(&[IDX_MOVE_THRASH as u8, IDX_MOVE_THRASH as u8]) {
            return if rng.random_bool(0.357) {
                IDX_MOVE_CHOMP
            } else {
                IDX_MOVE_BELLOW
            };
        }
        IDX_MOVE_THRASH
    } else {
        if move_last == Some(IDX_MOVE_BELLOW as u8) {
            return if rng.random_bool(0.416) {
                IDX_MOVE_CHOMP
            } else {
                IDX_MOVE_THRASH
            };
        }
        IDX_MOVE_BELLOW
    }
}
