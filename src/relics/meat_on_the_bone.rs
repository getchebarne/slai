use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Ending combat at half HP or less heals 12 HP
// See:
//    - `process_effect_combat_end.rs`
pub static MEAT_ON_THE_BONE: RelicTemplate = RelicTemplate {
    name: RelicName::MeatOnTheBone,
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
