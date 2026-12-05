use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Strike-tagged Cards deal 3 more damage
// See:
//    - `process_effect_damage_physical.rs`
pub static STRIKE_DUMMY: RelicTemplate = RelicTemplate {
    name: RelicName::StrikeDummy,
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
