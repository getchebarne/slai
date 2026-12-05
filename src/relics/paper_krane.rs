use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Weakened enemies deal 40 percent less damage instead of 25
// See:
//    - `process_effect_damage_physical.rs`
pub static PAPER_KRANE: RelicTemplate = RelicTemplate {
    name: RelicName::PaperKrane,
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
