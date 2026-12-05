use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// No engine effect: the FFI gives every draw-pile Card its `draw_depth`
pub static FROZEN_EYE: RelicTemplate = RelicTemplate {
    name: RelicName::FrozenEye,
    tier: RelicTier::Shop,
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
