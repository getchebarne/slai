use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// The Character can no longer become Weakened
// See:
//    - `process_effect_modifier_delta.rs`
pub static GINGER: RelicTemplate = RelicTemplate {
    name: RelicName::Ginger,
    tier: RelicTier::Rare,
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
