use crate::effect::CandidateFilter;
use crate::effect::CandidatePool;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::SelectionKind;
use crate::effect::TargetRule;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup, bottle a Skill; it starts every combat in the opening hand
// See:
//    - `process_effect_relic_adopt.rs`
//    - `process_effect_card_bottle.rs`
//    - `process_effect_combat_start.rs`
pub static BOTTLED_LIGHTNING: RelicTemplate = RelicTemplate {
    name: RelicName::BottledLightning,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        effect_kind: EffectKind::CardBottle,
        target_rule: Some(TargetRule {
            candidate_pool: CandidatePool::CardPileDeck,
            filters: &[CandidateFilter::CardKindSkill],
            selection_kind: SelectionKind::Input { count: 1 },
        }),
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
