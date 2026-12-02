use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::Resolve;
use crate::effect::SelectionKind;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup, upgrade 2 random Attacks
// See:
//    - `process_effect_relic_adopt.rs`
pub static WHETSTONE: RelicTemplate = RelicTemplate {
    name: RelicName::Whetstone,
    tier: RelicTier::Common,
    counter_init: 0,
    counter_reset: 0,
    effects_combat_start: &[],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[EffectTemplate {
        kind: EffectKind::CardUpgrade,
        target: Some(Resolve {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[
                CandidateFilter::Upgradeable,
                CandidateFilter::CardKindAttack,
            ],
            selection_kind: SelectionKind::Random { count: 2 },
        }),
    }],
    effects_rest: &[],
    effects_counter: &[],
};
