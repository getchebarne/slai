use crate::consts::MAX_MONSTER_MOVES;
use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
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

static MOVE_STASIS: MonsterMoveTemplate = make_monster_move_template(
    "Stasis",
    &[EffectTemplate {
        effect_kind: EffectKind::CardStasisSteal,
        target_rule: None,
    }],
    IntentKind::DebuffPowerful,
);

// Support Beam: block onto the Automaton (the one non-Minion on the field)
static MOVE_SUPPORT_BEAM: MonsterMoveTemplate = make_monster_move_template(
    "Support Beam",
    &[EffectTemplate {
        effect_kind: EffectKind::BlockGain { amount: 12 },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::Monsters,
            filters: &[CandidateFilter::NotMinion],
            selection_kind: SelectionKind::All,
        }),
    }],
    IntentKind::Block,
);
static MOVE_BEAM: MonsterMoveTemplate = move_attack("Beam", 8, 1);

static MOVES: [MonsterMoveTemplate; 3] = [MOVE_STASIS, MOVE_BEAM, MOVE_SUPPORT_BEAM];

pub const IDX_MOVE_STASIS: usize = 0;
const IDX_MOVE_BEAM: usize = 1;
const IDX_MOVE_SUPPORT_BEAM: usize = 2;

pub static BRONZE_ORB: MonsterTemplate = MonsterTemplate {
    name: MonsterName::BronzeOrb,
    kind: MonsterKind::Normal,
    health_tiers: &[(0, (52, 58)), (9, (54, 60))],
    block_tiers: &[],
    move_tiers: &[(0, &[&MOVES])],
    modifier_tiers: &[(0, &[modifier_fixed(ModifierKind::Minion, 1)])],
};

pub fn get_next_move_bronze_orb(
    move_history: &[u8],
    move_uses: &[u8; MAX_MONSTER_MOVES],
    rng: &mut impl Rng,
) -> usize {
    let used_stasis = move_uses[IDX_MOVE_STASIS] > 0;
    let roll = rng.random_range(0..=99);

    if !used_stasis && roll >= 25 {
        IDX_MOVE_STASIS
    } else if roll >= 70
        && !move_history.ends_with(&[IDX_MOVE_SUPPORT_BEAM as u8, IDX_MOVE_SUPPORT_BEAM as u8])
    {
        IDX_MOVE_SUPPORT_BEAM
    } else if move_history.ends_with(&[IDX_MOVE_BEAM as u8, IDX_MOVE_BEAM as u8]) {
        IDX_MOVE_SUPPORT_BEAM
    } else {
        IDX_MOVE_BEAM
    }
}
