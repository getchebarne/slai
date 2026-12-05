use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Player attacks leaving a 1-4 HP remainder deal 5 instead
// See:
//    - `process_effect_damage_deal.rs`
pub static BOOT: RelicTemplate = RelicTemplate {
    name: RelicName::Boot,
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
