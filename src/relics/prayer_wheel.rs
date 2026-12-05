use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Normal Monster fights drop a second Card bundle
// See:
//    - `process_effect_reward_roll_combat.rs`
pub static PRAYER_WHEEL: RelicTemplate = RelicTemplate {
    name: RelicName::PrayerWheel,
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
