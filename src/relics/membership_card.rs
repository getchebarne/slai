use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Shop prices are halved
// See:
//    - `process_effect_shop_build.rs`
//    - `process_effect_shop_buy_relic.rs`
pub static MEMBERSHIP_CARD: RelicTemplate = RelicTemplate {
    name: RelicName::MembershipCard,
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
