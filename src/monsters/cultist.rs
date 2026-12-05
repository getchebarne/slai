use crate::modifier::ModifierKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::move_attack;
use crate::monsters::move_buff;
use crate::types::MonsterKind;
use crate::types::MonsterName;

static MOVE_DARK_STRIKE: MonsterMoveTemplate = move_attack("Dark Strike", 6, 1);
static MOVE_INCANTATION_3: MonsterMoveTemplate = move_buff("Incantation", ModifierKind::Ritual, 3);
static MOVE_INCANTATION_4: MonsterMoveTemplate = move_buff("Incantation", ModifierKind::Ritual, 4);
static MOVE_INCANTATION_5: MonsterMoveTemplate = move_buff("Incantation", ModifierKind::Ritual, 5);
static MOVES_ASC0: [MonsterMoveTemplate; 2] = [MOVE_INCANTATION_3, MOVE_DARK_STRIKE];
static MOVES_ASC2: [MonsterMoveTemplate; 2] = [MOVE_INCANTATION_4, MOVE_DARK_STRIKE];
static MOVES_ASC17: [MonsterMoveTemplate; 2] = [MOVE_INCANTATION_5, MOVE_DARK_STRIKE];

const IDX_MOVE_INCANTATION: usize = 0;
const IDX_MOVE_DARK_STRIKE: usize = 1;

pub static CULTIST: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Cultist,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (48, 54)), (7, (50, 56))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_cultist(move_current: Option<usize>) -> usize {
    if move_current.is_none() {
        IDX_MOVE_INCANTATION
    } else {
        IDX_MOVE_DARK_STRIKE
    }
}
