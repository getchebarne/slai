use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Gain 6 block whenever the discard pile is shuffled into the draw pile
// See:
//    - `process_effect_shuffle_relic_hooks.rs`
pub static ABACUS: RelicTemplate = RelicTemplate {
    name: RelicName::Abacus,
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
