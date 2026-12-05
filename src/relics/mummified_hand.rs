use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Playing a Power makes a random cost>0 Card in hand free for the turn
// See:
//    - `process_card_play.rs`
pub static MUMMIFIED_HAND: RelicTemplate = RelicTemplate {
    name: RelicName::MummifiedHand,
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
