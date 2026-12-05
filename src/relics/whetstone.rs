use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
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
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        effect_kind: EffectKind::CardUpgrade,
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[
                CandidateFilter::Upgradeable,
                CandidateFilter::CardKindAttack,
            ],
            selection_kind: SelectionKind::Random { count: 2 },
        }),
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
