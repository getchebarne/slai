use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Attack Cards are obtained upgraded
// See:
//    - `process_effect_card_adopt.rs`
//    - `utils.rs`
pub static EGG_MOLTEN: RelicTemplate = RelicTemplate {
    name: RelicName::EggMolten,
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
