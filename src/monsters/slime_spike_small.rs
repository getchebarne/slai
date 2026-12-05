use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;

static MOVE_TACKLE_5: MonsterMoveTemplate = move_attack("Tackle", 5, 1);
static MOVE_TACKLE_6: MonsterMoveTemplate = move_attack("Tackle", 6, 1);
static MOVES_ASC0: [MonsterMoveTemplate; 1] = [MOVE_TACKLE_5];
static MOVES_ASC2: [MonsterMoveTemplate; 1] = [MOVE_TACKLE_6];
static MOVES_ASC17: [MonsterMoveTemplate; 1] = [MOVE_TACKLE_6];

pub static SLIME_SPIKE_SMALL: MonsterTemplate = MonsterTemplate {
    name: MonsterName::SlimeSpikeSmall,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (10, 14)), (7, (11, 15))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[],
};
