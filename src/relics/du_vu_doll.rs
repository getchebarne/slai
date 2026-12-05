use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Combat starts with 1 Strength per Curse in the deck; the counter holds the deck's Curses
// See:
//    - `process_effect_du_vu_doll_recount.rs`
//    - `process_effect_combat_start.rs`
pub static DU_VU_DOLL: RelicTemplate = RelicTemplate {
    name: RelicName::DuVuDoll,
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
