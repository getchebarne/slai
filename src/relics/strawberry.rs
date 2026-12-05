use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::relics::RelicTemplate;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup, gain 7 max HP
// See:
//    - `process_effect_relic_adopt.rs`
pub static STRAWBERRY: RelicTemplate = RelicTemplate {
    name: RelicName::Strawberry,
    tier: RelicTier::Common,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        effect_kind: EffectKind::MaxHealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Absolute(7),
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
