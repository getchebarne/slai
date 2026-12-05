use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// After a rest site, start the next combat with 2 extra energy
// See:
//    - `process_effect_combat_start.rs`
//    - `process_effect_room_enter.rs`
pub static ANCIENT_TEA_SET: RelicTemplate = RelicTemplate {
    name: RelicName::AncientTeaSet,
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
