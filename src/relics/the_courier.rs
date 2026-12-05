use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Purchased shop stock restocks; 20% shop discount
// See:
//    - `process_effect_shop_build.rs`
//    - `process_effect_shop_buy_card.rs`
//    - `process_effect_shop_buy_relic.rs`
//    - `process_effect_shop_buy_potion.rs`
pub static THE_COURIER: RelicTemplate = RelicTemplate {
    name: RelicName::TheCourier,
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
