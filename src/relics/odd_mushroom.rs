use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `utils.rs::vuln_factor` (Vulnerable deals x1.25 to the Character instead of x1.5)
pub static ODD_MUSHROOM: RelicTemplate = RelicTemplate {
    name: RelicName::OddMushroom,
    tier: RelicTier::Special,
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
