use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// At the start of turn 2 each combat, gain 14 block
// See:
//    - `process_effect_turn_start_character.rs`
pub static HORN_CLEAT: RelicTemplate = RelicTemplate {
    name: RelicName::HornCleat,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 2,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[EffectTemplate {
        effect_kind: EffectKind::BlockGain { amount: 14 },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
