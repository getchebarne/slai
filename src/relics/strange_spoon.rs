use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Cards that would exhaust on play are discarded instead 50% of the time
// See:
//    - `process_effect_card_play_relocate.rs`
pub static STRANGE_SPOON: RelicTemplate = RelicTemplate {
    name: RelicName::StrangeSpoon,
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
