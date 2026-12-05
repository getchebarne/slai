use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Inert (flavor only); a Face Trader trade outcome
pub static CULTIST_HEADPIECE: RelicTemplate = RelicTemplate {
    name: RelicName::CultistHeadpiece,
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
