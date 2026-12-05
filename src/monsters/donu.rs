use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::modifier_fixed;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;

// Circle of Power: 3 Strength to every living Monster, Donu included
static MOVE_CIRCLE_OF_POWER: MonsterMoveTemplate = make_monster_move_template(
    "Circle of Power",
    &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Strength,
            stacks: 3,
        },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
    IntentKind::Buff,
);
static MOVE_BEAM_10: MonsterMoveTemplate = move_attack("Beam", 10, 2);
static MOVE_BEAM_12: MonsterMoveTemplate = move_attack("Beam", 12, 2);

static MOVES_ASC0: [MonsterMoveTemplate; 2] = [MOVE_CIRCLE_OF_POWER, MOVE_BEAM_10];
static MOVES_ASC4: [MonsterMoveTemplate; 2] = [MOVE_CIRCLE_OF_POWER, MOVE_BEAM_12];

const IDX_MOVE_CIRCLE_OF_POWER: usize = 0;
const IDX_MOVE_BEAM: usize = 1;

pub static DONU: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Donu,
    kind: MonsterKind::Boss,
    health_tiers: &[(0, (250, 250)), (9, (265, 265))],
    block_tiers: &[],
    move_tiers: &[(0, &[&MOVES_ASC0]), (4, &[&MOVES_ASC4])],
    modifier_tiers: &[
        (0, &[modifier_fixed(ModifierKind::Artifact, 2)]),
        (19, &[modifier_fixed(ModifierKind::Artifact, 3)]),
    ],
};

// Strict alternation that opens with Circle of Power
pub fn get_next_move_donu(move_current: Option<usize>) -> usize {
    if move_current == Some(IDX_MOVE_CIRCLE_OF_POWER) {
        IDX_MOVE_BEAM
    } else {
        IDX_MOVE_CIRCLE_OF_POWER
    }
}
