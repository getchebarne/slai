use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// The first HP loss each combat draws 3 Cards
// See:
//    - `process_effect_health_delta.rs`
pub static CENTENNIAL_PUZZLE: RelicTemplate = RelicTemplate {
    name: RelicName::CentennialPuzzle,
    tier: RelicTier::Common,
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
