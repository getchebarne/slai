use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Unspent energy carries over between turns
// See:
//    - `process_effect_turn_start_character.rs`
pub static ICE_CREAM: RelicTemplate = RelicTemplate {
    name: RelicName::IceCream,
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
