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

// Protect: block onto a random other Monster
const fn move_protect(block: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Protect",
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

static MOVE_PROTECT_7: MonsterMoveTemplate = move_protect(7);
static MOVE_PROTECT_8: MonsterMoveTemplate = move_protect(8);
static MOVE_PROTECT_11: MonsterMoveTemplate = move_protect(11);
static MOVE_BASH_6: MonsterMoveTemplate = move_attack("Shield Bash", 6, 1);
static MOVE_BASH_8: MonsterMoveTemplate = move_attack("Shield Bash", 8, 1);

static MOVES_ASC0: [MonsterMoveTemplate; 2] = [MOVE_PROTECT_7, MOVE_BASH_6];
static MOVES_ASC2: [MonsterMoveTemplate; 2] = [MOVE_PROTECT_7, MOVE_BASH_8];
static MOVES_ASC7: [MonsterMoveTemplate; 2] = [MOVE_PROTECT_8, MOVE_BASH_8];
static MOVES_ASC17: [MonsterMoveTemplate; 2] = [MOVE_PROTECT_11, MOVE_BASH_8];

const IDX_MOVE_PROTECT: usize = 0;
const IDX_MOVE_BASH: usize = 1;

pub static GREMLIN_TSUNDERE: MonsterTemplate = MonsterTemplate {
    name: MonsterName::GremlinTsundere,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (12, 15)), (7, (13, 17))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (2, &[&MOVES_ASC2]),
        (7, &[&MOVES_ASC7]),
        (17, &[&MOVES_ASC17]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_gremlin_tsundere(move_current: Option<usize>, other_alive_count: u8) -> usize {
    if move_current.is_none() {
        return IDX_MOVE_PROTECT;
    }
    let last = move_current.unwrap();
    if last == IDX_MOVE_BASH {
        return IDX_MOVE_BASH;
    }
    // Last was Protect
    if other_alive_count > 0 {
        IDX_MOVE_PROTECT
    } else {
        IDX_MOVE_BASH
    }
}
