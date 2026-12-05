use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// If no Attack was used this turn, gain 1 energy next turn; the counter latches 1 at the turn's first Attack
// See:
//    - `process_card_play.rs`
//    - `process_effect_turn_start_character.rs`
pub static ART_OF_WAR: RelicTemplate = RelicTemplate {
    name: RelicName::ArtOfWar,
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
