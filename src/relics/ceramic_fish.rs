use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Adding a Card to the deck grants 9 gold
// See:
//    - `process_effect_card_adopt.rs`
pub static CERAMIC_FISH: RelicTemplate = RelicTemplate {
    name: RelicName::CeramicFish,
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
