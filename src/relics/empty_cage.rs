use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::Resolve;
use crate::effect::SelectionKind;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup, remove 2 Cards from the deck
// See:
//    - `process_effect_relic_adopt.rs`
pub static EMPTY_CAGE: RelicTemplate = RelicTemplate {
    name: RelicName::EmptyCage,
    tier: RelicTier::Boss,
    counter_init: 0,
    counter_reset: 0,
    effects_combat_start: &[],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[EffectTemplate {
        kind: EffectKind::CardPurge,
        target: Some(Resolve {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[CandidateFilter::NotBoundCurse],
            selection_kind: SelectionKind::Input { count: 2 },
        }),
    }],
    effects_rest: &[],
    effects_counter: &[],
};
