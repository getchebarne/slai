use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_relic_grant_specific.rs`
//    - `utils.rs`
pub static CIRCLET: RelicTemplate = RelicTemplate {
    name: RelicName::Circlet,
    tier: RelicTier::Special,
    counter_init: 1,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
