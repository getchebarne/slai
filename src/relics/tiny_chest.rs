use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every 4th unknown Room is a Treasure Room
// See:
//    - `process_effect_room_enter.rs`
pub static TINY_CHEST: RelicTemplate = RelicTemplate {
    name: RelicName::TinyChest,
    tier: RelicTier::Common,
    counter_init: 0,
    counter_reset: 4,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
