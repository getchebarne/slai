use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Playing an Attack, a Skill, and a Power in one turn removes all debuffs; each kind played since its last trigger sets a flag on the Combat
// See:
//    - `process_card_play.rs`
//    - `process_effect_turn_start_character.rs`
pub static ORANGE_PELLETS: RelicTemplate = RelicTemplate {
    name: RelicName::OrangePellets,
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
