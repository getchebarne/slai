use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Playing 3 or fewer Cards in a turn draws 3 extra Cards next turn; the counter holds the turn's plays
// See:
//    - `process_card_play.rs`
//    - `process_effect_turn_start_character.rs`
pub static POCKETWATCH: RelicTemplate = RelicTemplate {
    name: RelicName::Pocketwatch,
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
