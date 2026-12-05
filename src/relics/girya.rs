use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Lift at rest sites (max 3); combats open with Strength equal to lifts
// See:
//    - `action.rs`
//    - `process_effect_girya_lift.rs`
//    - `process_effect_combat_start.rs`
pub static GIRYA: RelicTemplate = RelicTemplate {
    name: RelicName::Girya,
    tier: RelicTier::Rare,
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
