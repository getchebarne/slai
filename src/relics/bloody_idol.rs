use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Heal 5 HP whenever gold is gained
// See:
//    - `process_effect_gold_delta.rs`
pub static BLOODY_IDOL: RelicTemplate = RelicTemplate {
    name: RelicName::BloodyIdol,
    tier: RelicTier::Special,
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
