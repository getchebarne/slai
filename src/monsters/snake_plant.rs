use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

pub const MALLEABLE_BASE: i16 = 3;

// Enfeebling Spores: Frail and Weak together
static MOVE_SPORES: MonsterMoveTemplate = make_monster_move_template(
    "Enfeebling Spores",
    &[
        EffectTemplate {
            effect_kind: EffectKind::ModifierDelta {
                modifier_kind: ModifierKind::Frail,
                stacks: 2,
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
    ],
    IntentKind::DebuffPowerful,
);

static MOVE_CHOMP_7: MonsterMoveTemplate = move_attack("Chomp", 7, 3);
static MOVE_CHOMP_8: MonsterMoveTemplate = move_attack("Chomp", 8, 3);

static MOVES_ASC0: [MonsterMoveTemplate; 2] = [MOVE_CHOMP_7, MOVE_SPORES];
static MOVES_ASC2: [MonsterMoveTemplate; 2] = [MOVE_CHOMP_8, MOVE_SPORES];

const IDX_MOVE_CHOMP: usize = 0;
const IDX_MOVE_SPORES: usize = 1;

pub static SNAKE_PLANT: MonsterTemplate = MonsterTemplate {
    name: MonsterName::SnakePlant,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (75, 79)), (7, (78, 82))],
    block_tiers: &[],
    move_tiers: &[(0, &[&MOVES_ASC0]), (2, &[&MOVES_ASC2])],
    modifier_tiers: &[(
        0,
        &[modifier_fixed(ModifierKind::Malleable, MALLEABLE_BASE)],
    )],
};

pub fn get_next_move_snake_plant(
    move_history: &[u8],
    ascension_level: u8,
    rng: &mut impl Rng,
) -> usize {
    let roll = rng.random_range(0..=99);
    if roll < 65 {
        if move_history.ends_with(&[IDX_MOVE_CHOMP as u8, IDX_MOVE_CHOMP as u8]) {
            IDX_MOVE_SPORES
        } else {
            IDX_MOVE_CHOMP
        }
    } else {
        // A17+ spaces Spores further apart: neither of the last two may be Spores
        let lookback = if ascension_level >= 17 { 2 } else { 1 };
        let spores_blocked = move_history
            .iter()
            .rev()
            .take(lookback)
            .any(|&idx_move| idx_move == IDX_MOVE_SPORES as u8);
        if spores_blocked {
            IDX_MOVE_CHOMP
        } else {
            IDX_MOVE_SPORES
        }
    }
}
