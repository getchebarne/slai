use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Entering any Room grants 12 gold until gold is spent at a shop
// See:
//    - `process_effect_gold_delta.rs`
//    - `process_effect_room_enter.rs`
pub static MAW_BANK: RelicTemplate = RelicTemplate {
    name: RelicName::MawBank,
    tier: RelicTier::Common,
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
