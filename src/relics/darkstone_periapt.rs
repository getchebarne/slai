use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Obtaining a Curse raises max HP by 6 and heals 6
// See:
//    - `process_effect_card_adopt.rs`
pub static DARKSTONE_PERIAPT: RelicTemplate = RelicTemplate {
    name: RelicName::DarkstonePeriapt,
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
