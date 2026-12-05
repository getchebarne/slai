use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;

static MOVE_PUNCTURE_9: MonsterMoveTemplate = move_attack("Puncture", 9, 1);
static MOVE_PUNCTURE_10: MonsterMoveTemplate = move_attack("Puncture", 10, 1);
static MOVES_ASC0: [MonsterMoveTemplate; 1] = [MOVE_PUNCTURE_9];
static MOVES_ASC2: [MonsterMoveTemplate; 1] = [MOVE_PUNCTURE_10];
static MOVES_ASC17: [MonsterMoveTemplate; 1] = [MOVE_PUNCTURE_10];

pub static GREMLIN_THIEF: MonsterTemplate = MonsterTemplate {
    name: MonsterName::GremlinThief,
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
