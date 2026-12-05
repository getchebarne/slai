use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::relics::RelicTemplate;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::types::RelicTier;

// Resting heals 15 additional HP
// See:
//    - `action.rs`
pub static REGAL_PILLOW: RelicTemplate = RelicTemplate {
    name: RelicName::RegalPillow,
    tier: RelicTier::Common,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[EffectTemplate {
        effect_kind: EffectKind::HealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Absolute(15),
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    effect_templates_counter: &[],
};
