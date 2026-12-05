use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::relics::RelicTemplate;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_combat_end.rs` (+1 max HP after each combat)
pub static FACE_OF_CLERIC: RelicTemplate = RelicTemplate {
    name: RelicName::FaceOfCleric,
    tier: RelicTier::Special,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[EffectTemplate {
        effect_kind: EffectKind::MaxHealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Absolute(1),
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
