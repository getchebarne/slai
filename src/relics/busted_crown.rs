use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// +1 energy; combat Card rewards offer 2 fewer Cards
// See:
//    - `process_effect_combat_start.rs`
//    - `utils.rs`
pub static BUSTED_CROWN: RelicTemplate = RelicTemplate {
    name: RelicName::BustedCrown,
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
