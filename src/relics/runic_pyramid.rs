use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// The hand is kept at end of turn; ethereal still exhausts
// See:
//    - `process_effect_turn_end_character.rs`
pub static RUNIC_PYRAMID: RelicTemplate = RelicTemplate {
    name: RelicName::RunicPyramid,
    tier: RelicTier::Boss,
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
