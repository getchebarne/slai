use crate::consts::MAX_MONSTERS;
use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::Summon;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::effect::TargetRule;
use crate::entity::IntentKind;
use crate::modifier::ModifierKind;
use crate::monsters::GREMLIN_POOL;
use crate::monsters::MonsterMoveTemplate;
use crate::monsters::MonsterTemplate;
use crate::monsters::make_monster_move_template;
use crate::monsters::move_attack;
use crate::types::MonsterKind;
use crate::types::MonsterName;
use rand::Rng;

// The three gremlin posts' slots, in fill order, all left of the Leader's slot 3
const GREMLIN_POSTS: [usize; 3] = [1, 2, 0];

// One gremlin off the weighted pool into the first free post, as a Minion
static SUMMON_GREMLIN: Summon = Summon {
    pool: &GREMLIN_POOL,
    posts: &GREMLIN_POSTS,
    minion: true,
};

// The Leader's two opening summons and Rally's two
pub const EFFECT_GREMLIN_SUMMON: EffectTemplate = EffectTemplate {
    effect_kind: EffectKind::MonsterSummon {
        summon: &SUMMON_GREMLIN,
    },
    target_rule: None,
};

// Rally: two summons off the weighted gremlin pool
static MOVE_RALLY: MonsterMoveTemplate = make_monster_move_template(
    "Rally!",
    &[EFFECT_GREMLIN_SUMMON, EFFECT_GREMLIN_SUMMON],
    IntentKind::Unknown,
);

// Encourage: Strength to everyone, block to the others
const fn move_encourage(strength: i16, block: u16) -> MonsterMoveTemplate {
    make_monster_move_template(
        "Encourage",
        &[
            EffectTemplate {
                effect_kind: EffectKind::ModifierDelta {
                    modifier_kind: ModifierKind::Strength,
                    stacks: strength,
                },
                target_rule: Some(TARGET_MONSTERS_ALL),
            },
            EffectTemplate {
                effect_kind: EffectKind::BlockGain { amount: block },
                target_rule: Some(TargetRule {
                    candidate_pool: CandidatePool::Monsters,
                    filters: &[CandidateFilter::NotSource],
                    selection_kind: SelectionKind::All,
                }),
            },
        ],
        IntentKind::BlockBuff,
    )
}

static MOVE_ENCOURAGE_3: MonsterMoveTemplate = move_encourage(3, 6);
static MOVE_ENCOURAGE_4: MonsterMoveTemplate = move_encourage(4, 6);
static MOVE_ENCOURAGE_5: MonsterMoveTemplate = move_encourage(5, 10);
static MOVE_STAB: MonsterMoveTemplate = move_attack("Stab", 6, 3);

static MOVES_ASC0: [MonsterMoveTemplate; 3] = [MOVE_RALLY, MOVE_ENCOURAGE_3, MOVE_STAB];
static MOVES_ASC3: [MonsterMoveTemplate; 3] = [MOVE_RALLY, MOVE_ENCOURAGE_4, MOVE_STAB];
static MOVES_ASC18: [MonsterMoveTemplate; 3] = [MOVE_RALLY, MOVE_ENCOURAGE_5, MOVE_STAB];

const IDX_MOVE_RALLY: usize = 0;
const IDX_MOVE_ENCOURAGE: usize = 1;
const IDX_MOVE_STAB: usize = 2;

pub static GREMLIN_LEADER: MonsterTemplate = MonsterTemplate {
    name: MonsterName::GremlinLeader,
    kind: MonsterKind::Elite,
    health_tiers: &[(0, (140, 148)), (8, (145, 155))],
    block_tiers: &[],
    move_tiers: &[
        (0, &[&MOVES_ASC0]),
        (3, &[&MOVES_ASC3]),
        (18, &[&MOVES_ASC18]),
    ],
    modifier_tiers: &[],
};

pub fn get_next_move_gremlin_leader(
    move_history: &[u8],
    entity_id: usize,
    id_monsters: &[Option<usize>; MAX_MONSTERS],
    rng: &mut impl Rng,
) -> usize {
    let gremlins_alive = id_monsters
        .iter()
        .flatten()
        .filter(|&&id| id != entity_id)
        .count();
    let move_last = move_history
        .last()
        .copied()
        .map(|idx_move| idx_move as usize);
    let roll = rng.random_range(0..=99);

    if gremlins_alive == 1 {
        // A repeat-blocked band re-rolls into the complementary range (source recursion)
        let roll = if roll < 50 {
            if move_last != Some(IDX_MOVE_RALLY) {
                return IDX_MOVE_RALLY;
            }
            rng.random_range(50..=99)
        } else {
            roll
        };
        return if roll < 80 {
            if move_last == Some(IDX_MOVE_ENCOURAGE) {
                IDX_MOVE_STAB
            } else {
                IDX_MOVE_ENCOURAGE
            }
        } else if move_last == Some(IDX_MOVE_STAB) {
            if rng.random_range(0..=79) < 50 {
                IDX_MOVE_RALLY
            } else {
                IDX_MOVE_ENCOURAGE
            }
        } else {
            IDX_MOVE_STAB
        };
    }

    // Alone the Leader favors Rally; with a full posse, Encourage
    let (threshold, primary) = if gremlins_alive == 0 {
        (75, IDX_MOVE_RALLY)
    } else {
        (66, IDX_MOVE_ENCOURAGE)
    };
    if roll < threshold {
        if move_last == Some(primary) {
            IDX_MOVE_STAB
        } else {
            primary
        }
    } else if move_last == Some(IDX_MOVE_STAB) {
        primary
    } else {
        IDX_MOVE_STAB
    }
}
