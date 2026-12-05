use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_combat_start.rs`
pub static LANTERN: RelicTemplate = RelicTemplate {
    name: RelicName::Lantern,
    tier: RelicTier::Common,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[EffectTemplate {
        kind: EffectKind::EnergyDelta {
            sign: DeltaSign::Gain,
            amount: 1,
        },
        target: None,
    }],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
