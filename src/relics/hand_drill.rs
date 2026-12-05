use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Breaking an enemy's block applies 2 Vulnerable
// See:
//    - `process_effect_damage_deal.rs`
pub static HAND_DRILL: RelicTemplate = RelicTemplate {
    name: RelicName::HandDrill,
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
