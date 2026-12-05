use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup, choose 3 Cards to transform; the results are upgraded
// See:
//    - `process_effect_relic_adopt.rs`
//    - `process_effect_astrolabe_transform.rs`
pub static ASTROLABE: RelicTemplate = RelicTemplate {
    name: RelicName::Astrolabe,
    tier: RelicTier::Boss,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        effect_kind: EffectKind::CardTransform { upgraded: true },
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[CandidateFilter::NotBoundCurse],
            selection_kind: SelectionKind::Input { count: 3 },
        }),
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
