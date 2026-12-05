use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// An empty hand during your turn draws 1 Card
// See:
//    - `engine/mod.rs`
//    - `engine/process_effect_turn_end_character.rs`
//    - `engine/process_effect_unceasing_top_draw.rs`
//    - `utils.rs`
pub static UNCEASING_TOP: RelicTemplate = RelicTemplate {
    name: RelicName::UnceasingTop,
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
