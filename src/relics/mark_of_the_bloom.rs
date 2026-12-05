use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// The Character can't heal, and nothing revives it; granted by Mind Bloom's I am Awake
// See:
//    - `process_effect_health_delta.rs`
//    - `process_effect_death.rs`
pub static MARK_OF_THE_BLOOM: RelicTemplate = RelicTemplate {
    name: RelicName::MarkOfTheBloom,
    tier: RelicTier::Special,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
