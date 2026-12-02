use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::Resolve;
use crate::effect::SelectionKind;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

pub static WARPED_TONGS: RelicTemplate = RelicTemplate {
    name: RelicName::WarpedTongs,
    tier: RelicTier::Special,
    counter_init: 0,
    counter_reset: 0,
    effects_combat_start: &[],
    effects_turn_start: &[EffectTemplate {
        kind: EffectKind::CardUpgrade,
        target: Some(Resolve {
            candidate_pool: CandidatePool::CardPileHand,
            filters: &[CandidateFilter::Upgradeable],
            selection_kind: SelectionKind::Random { count: 1 },
        }),
    }],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[],
    effects_rest: &[],
    effects_counter: &[],
};
