use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Manually discarding a Card grants 3 block
// See:
//    - `process_effect_card_discard.rs`
pub static TOUGH_BANDAGES: RelicTemplate = RelicTemplate {
    name: RelicName::ToughBandages,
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
