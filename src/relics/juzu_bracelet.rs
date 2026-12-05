use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Unknown Rooms can no longer be Monster fights
// See:
//    - `process_effect_room_enter.rs`
pub static JUZU_BRACELET: RelicTemplate = RelicTemplate {
    name: RelicName::JuzuBracelet,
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
