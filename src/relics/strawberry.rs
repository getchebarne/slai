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
    effects_combat_start: &[],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[EffectTemplate {
        kind: EffectKind::MaxHealthDelta {
            sign: DeltaSign::Gain,
            amount: Amount::Absolute(7),
        },
        target: Some(TARGET_CHARACTER),
    }],
    effects_rest: &[],
    effects_counter: &[],
};
