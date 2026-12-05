use crate::consts::MAX_MONSTERS;
use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::entity::IntentKind;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

// Defend: block onto a random other Monster
const fn move_defend(block: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Defend",
        &[EffectTemplate {
            effect_kind: EffectKind::BlockGain { amount: block },
            target_rule: Some(TargetRule {
                candidate_pool: CandidatePool::Monsters,
                filters: &[CandidateFilter::NotSourceUnlessAlone],
                selection_kind: SelectionKind::Random { count: 1 },
            }),
        }],
        IntentKind::Block,
    )
}

static MOVE_SLASH_12: MonsterMoveTemplate = move_attack("Slash", 12, 1);
static MOVE_SLASH_14: MonsterMoveTemplate = move_attack("Slash", 14, 1);
static MOVE_FURY_6: MonsterMoveTemplate = move_attack("Fury", 6, 3);
static MOVE_FURY_7: MonsterMoveTemplate = move_attack("Fury", 7, 3);
static MOVE_DEFEND_15: MonsterMoveTemplate = move_defend(15);
static MOVE_DEFEND_20: MonsterMoveTemplate = move_defend(20);

static MOVES_ASC0: [MonsterMoveTemplate; 3] = [MOVE_SLASH_12, MOVE_FURY_6, MOVE_DEFEND_15];
static MOVES_ASC2: [MonsterMoveTemplate; 3] = [MOVE_SLASH_14, MOVE_FURY_7, MOVE_DEFEND_15];
static MOVES_ASC17: [MonsterMoveTemplate; 3] = [MOVE_SLASH_14, MOVE_FURY_7, MOVE_DEFEND_20];

const IDX_MOVE_SLASH: usize = 0;
const IDX_MOVE_FURY: usize = 1;
const IDX_MOVE_DEFEND: usize = 2;

pub static CENTURION: MonsterTemplate = MonsterTemplate {
    name: MonsterName::Centurion,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (76, 80)), (7, (78, 83))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_centurion(
    move_history: &[u8],
    entity_id: usize,
    id_monsters: &[Option<usize>; MAX_MONSTERS],
    rng: &mut impl Rng,
) -> usize {
    // Fury only ever fires once the Centurion stands alone
    let alone = !id_monsters.iter().flatten().any(|&id| id != entity_id);
    let defend_or_fury = if alone {
        IDX_MOVE_FURY
    } else {
        IDX_MOVE_DEFEND
    };

    let roll = rng.random_range(0..=99);
    if (roll >= 65
        && !move_history.ends_with(&[IDX_MOVE_DEFEND as u8, IDX_MOVE_DEFEND as u8])
        && !move_history.ends_with(&[IDX_MOVE_FURY as u8, IDX_MOVE_FURY as u8]))
        || move_history.ends_with(&[IDX_MOVE_SLASH as u8, IDX_MOVE_SLASH as u8])
    {
        defend_or_fury
    } else {
        IDX_MOVE_SLASH
    }
}
