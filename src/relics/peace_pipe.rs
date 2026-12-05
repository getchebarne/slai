use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Toke at rest sites: purge a Card from the deck
// See:
//    - `action.rs`
pub static PEACE_PIPE: RelicTemplate = RelicTemplate {
    name: RelicName::PeacePipe,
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
