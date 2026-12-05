use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Dig at rest sites: a random Relic, staged as a reward the player may leave
// See:
//    - `action.rs`
//    - `process_effect_rest_dig.rs`
pub static SHOVEL: RelicTemplate = RelicTemplate {
    name: RelicName::Shovel,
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
