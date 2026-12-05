use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_CHARACTER;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::monsters::move_attack_debuff;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

const PLATED_ARMOR_START: i16 = 14;

const fn move_suck(damage: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Suck",
        &[EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: damage,
                instances: 1,
                lifesteal: true,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_CHARACTER),
        }],
        IntentKind::AttackBuff,
    )
}

static MOVE_FELL_18: MonsterMoveTemplate = move_attack_debuff("Fell", 18, ModifierKind::Frail, 2);
static MOVE_FELL_21: MonsterMoveTemplate = move_attack_debuff("Fell", 21, ModifierKind::Frail, 2);
static MOVE_DOUBLE_STRIKE_6: MonsterMoveTemplate = move_attack("Double Strike", 6, 2);
static MOVE_DOUBLE_STRIKE_7: MonsterMoveTemplate = move_attack("Double Strike", 7, 2);
static MOVE_SUCK_10: MonsterMoveTemplate = move_suck(10);
static MOVE_SUCK_12: MonsterMoveTemplate = move_suck(12);
static MOVE_STUNNED: MonsterMoveTemplate =
    make_monster_move_template("Stunned", &[], IntentKind::Stunned);

static MOVES_ASC0: [MonsterMoveTemplate; 4] = [
    MOVE_FELL_18,
    MOVE_DOUBLE_STRIKE_6,
    MOVE_SUCK_10,
    MOVE_STUNNED,
];
static MOVES_ASC2: [MonsterMoveTemplate; 4] = [
    MOVE_FELL_21,
    MOVE_DOUBLE_STRIKE_7,
    MOVE_SUCK_12,
    MOVE_STUNNED,
];

const IDX_MOVE_FELL: usize = 0;
const IDX_MOVE_DOUBLE_STRIKE: usize = 1;
const IDX_MOVE_SUCK: usize = 2;
pub const IDX_MOVE_STUNNED: usize = 3;

pub static SHELLED_PARASITE: MonsterTemplate = MonsterTemplate {
    name: MonsterName::ShelledParasite,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (68, 72)), (7, (70, 75))],
    block_tiers: &[(0, PLATED_ARMOR_START as u16)],
    move_tiers: &[(0, &[&MOVES_ASC0]), (2, &[&MOVES_ASC2])],
    modifier_tiers: &[(
        0,
        &[modifier_fixed(
            ModifierKind::PlatedArmor,
            PLATED_ARMOR_START,
        )],
    )],
};

pub fn get_next_move_shelled_parasite(
    move_current: Option<usize>,
    move_history: &[u8],
    ascension_level: u8,
    rng: &mut impl Rng,
) -> usize {
    if move_current.is_none() {
        return if ascension_level >= 17 {
            IDX_MOVE_FELL
        } else if rng.random_bool(0.5) {
            IDX_MOVE_DOUBLE_STRIKE
        } else {
            IDX_MOVE_SUCK
        };
    }
    let move_last = *move_history
        .last()
        .expect("`move_history` cannot be empty here") as usize;

    // The armor-break Stunned turn stamps Fell into the history and rolls again
    let move_last = if move_last == IDX_MOVE_STUNNED {
        IDX_MOVE_FELL
    } else {
        move_last
    };

    // Fell never repeats: a low roll re-rolls into the upper range instead
    let mut roll = rng.random_range(0..=99);
    if roll < 20 && move_last == IDX_MOVE_FELL {
        roll = rng.random_range(20..=99);
    }

    if roll < 20 {
        IDX_MOVE_FELL
    } else if roll < 60 {
        if move_history.ends_with(&[IDX_MOVE_DOUBLE_STRIKE as u8, IDX_MOVE_DOUBLE_STRIKE as u8]) {
            IDX_MOVE_SUCK
        } else {
            IDX_MOVE_DOUBLE_STRIKE
        }
    } else if move_history.ends_with(&[IDX_MOVE_SUCK as u8, IDX_MOVE_SUCK as u8]) {
        IDX_MOVE_DOUBLE_STRIKE
    } else {
        IDX_MOVE_SUCK
    }
}
