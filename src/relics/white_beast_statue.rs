use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Potions always drop after combat, except at a burning elite with Black Star
// See:
//    - `process_effect_reward_roll_potions.rs`
pub static WHITE_BEAST_STATUE: RelicTemplate = RelicTemplate {
    name: RelicName::WhiteBeastStatue,
    tier: RelicTier::Uncommon,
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
