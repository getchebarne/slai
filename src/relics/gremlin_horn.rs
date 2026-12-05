use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// An enemy death mid-combat grants 1 energy and draws 1 Card
// See:
//    - `process_effect_death.rs`
pub static GREMLIN_HORN: RelicTemplate = RelicTemplate {
    name: RelicName::GremlinHorn,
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
