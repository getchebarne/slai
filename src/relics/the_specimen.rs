use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// An enemy dying with Poison passes it to a random enemy
// See:
//    - `process_effect_death.rs`
pub static THE_SPECIMEN: RelicTemplate = RelicTemplate {
    name: RelicName::TheSpecimen,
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
