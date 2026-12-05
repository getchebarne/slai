use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// A Card reward may be skipped for +2 max HP (no heal)
// See:
//    - `action.rs`
//    - `process_effect_singing_bowl_proc.rs`
pub static SINGING_BOWL: RelicTemplate = RelicTemplate {
    name: RelicName::SingingBowl,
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
