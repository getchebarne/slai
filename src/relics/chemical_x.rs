use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// X-cost Cards resolve with X+2; energy spent is unchanged
// See:
//    - `process_card_play.rs`
pub static CHEMICAL_X: RelicTemplate = RelicTemplate {
    name: RelicName::ChemicalX,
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
