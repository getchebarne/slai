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
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        kind: EffectKind::CardPurge,
        target: Some(Resolve {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[CandidateFilter::NotBoundCurse],
            selection_kind: SelectionKind::Input { count: 2 },
        }),
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
