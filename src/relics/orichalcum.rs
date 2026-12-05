use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Ending the turn with 0 block grants 6 block
// See:
//    - `process_effect_turn_end_character.rs`
pub static ORICHALCUM: RelicTemplate = RelicTemplate {
    name: RelicName::Orichalcum,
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
