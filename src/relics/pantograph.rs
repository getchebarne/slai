use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Boss combats start with a 25 HP heal
// See:
//    - `process_effect_combat_start.rs`
pub static PANTOGRAPH: RelicTemplate = RelicTemplate {
    name: RelicName::Pantograph,
    tier: RelicTier::Uncommon,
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
