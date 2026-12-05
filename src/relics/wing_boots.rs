use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// 3 charges: move to any Room in the next row, ignoring paths
// See:
//    - `action.rs`
//    - `process_effect_room_select.rs`
pub static WING_BOOTS: RelicTemplate = RelicTemplate {
    name: RelicName::WingBoots,
    tier: RelicTier::Rare,
    counter_init: 3,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
