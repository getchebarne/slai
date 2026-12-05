use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Card rewards roll Rares three times as often
// See:
//    - `utils.rs::roll_card_rewards`
pub static NLOTHS_GIFT: RelicTemplate = RelicTemplate {
    name: RelicName::NlothsGift,
    tier: RelicTier::Special,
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
