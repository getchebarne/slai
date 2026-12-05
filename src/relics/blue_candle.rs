use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Curses are playable; playing one costs 1 HP and exhausts it
// See:
//    - `entity.rs`
//    - `process_card_play.rs`
pub static BLUE_CANDLE: RelicTemplate = RelicTemplate {
    name: RelicName::BlueCandle,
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
