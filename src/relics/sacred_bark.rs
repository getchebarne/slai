use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Potions made while Bark is held, or in the belt when it is picked up, are their doubled variant for good
// See:
//    - `potions/mod.rs`
//    - `process_effect_relic_adopt.rs`
pub static SACRED_BARK: RelicTemplate = RelicTemplate {
    name: RelicName::SacredBark,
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
