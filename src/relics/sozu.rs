use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// +1 energy; Potions can no longer be obtained
// See:
//    - `process_effect_combat_start.rs`
//    - `process_effect_potion_adopt.rs`
//    - `process_effect_shop_buy_potion.rs`
pub static SOZU: RelicTemplate = RelicTemplate {
    name: RelicName::Sozu,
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
