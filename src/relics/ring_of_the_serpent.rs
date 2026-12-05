use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Replaces Ring of the Snake; draw 1 additional Card each turn
// See:
//    - `process_effect_relic_adopt.rs`
//    - `process_effect_turn_start_character.rs`
pub static RING_OF_THE_SERPENT: RelicTemplate = RelicTemplate {
    name: RelicName::RingOfTheSerpent,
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
