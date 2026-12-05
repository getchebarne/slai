use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Entering a rest site heals 3 HP per 5 deck Cards
// See:
//    - `process_effect_room_enter.rs`
pub static ETERNAL_FEATHER: RelicTemplate = RelicTemplate {
    name: RelicName::EternalFeather,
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
