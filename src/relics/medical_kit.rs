use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Status Cards are playable and exhaust when played
// See:
//    - `entity.rs`
//    - `process_card_play.rs`
pub static MEDICAL_KIT: RelicTemplate = RelicTemplate {
    name: RelicName::MedicalKit,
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
