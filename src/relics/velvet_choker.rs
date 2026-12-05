use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// +1 energy; no more than 6 Cards can be played per turn; the counter holds the turn's plays
// See:
//    - `process_effect_combat_start.rs`
//    - `process_card_play.rs`
//    - `utils.rs` (`play_cap_reached`)
pub static VELVET_CHOKER: RelicTemplate = RelicTemplate {
    name: RelicName::VelvetChoker,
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
