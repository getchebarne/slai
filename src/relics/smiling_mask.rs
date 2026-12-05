use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// The shop Card-removal service always costs 50 gold
// See:
//    - `process_effect_shop_build.rs`
pub static SMILING_MASK: RelicTemplate = RelicTemplate {
    name: RelicName::SmilingMask,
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
