use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every 3rd Attack played each turn grants 4 block
// See:
//    - `process_card_play.rs`
pub static ORNAMENTAL_FAN: RelicTemplate = RelicTemplate {
    name: RelicName::OrnamentalFan,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 3,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[EffectTemplate {
        effect_kind: EffectKind::BlockGain { amount: 4 },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
