use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Elite combats start with 2 Strength
// See:
//    - `process_effect_combat_start.rs`
pub static SLING_OF_COURAGE: RelicTemplate = RelicTemplate {
    name: RelicName::SlingOfCourage,
    tier: RelicTier::Shop,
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
