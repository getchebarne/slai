use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_chest_open.rs` (the next non-boss chest opened loses its first Relic and the Sapphire Key linked to it, and keeps its gold)
pub static NLOTHS_HUNGRY_FACE: RelicTemplate = RelicTemplate {
    name: RelicName::NlothsHungryFace,
    tier: RelicTier::Special,
    counter_init: 1, // Its one charge; used up at 0 charges
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
