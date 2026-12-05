use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Exhausting a Card conjures a random Card into the hand
// See:
//    - `process_effect_card_exhaust.rs`
pub static DEAD_BRANCH: RelicTemplate = RelicTemplate {
    name: RelicName::DeadBranch,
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
