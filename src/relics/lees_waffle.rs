use crate::effect::Amount;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ReadAt;
use crate::effect::Rounding;
use crate::effect::TARGET_CHARACTER;
use crate::relics::RelicTemplate;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup, gain 7 max HP and heal to full
// See:
//    - `process_effect_relic_adopt.rs`
pub static LEES_WAFFLE: RelicTemplate = RelicTemplate {
    name: RelicName::LeesWaffle,
    tier: RelicTier::Shop,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[
        EffectTemplate {
            effect_kind: EffectKind::MaxHealthDelta {
                sign: DeltaSign::Gain,
                amount: Amount::Absolute(7),
            },
            target_rule: Some(TARGET_CHARACTER),
        },
        EffectTemplate {
            effect_kind: EffectKind::HealthDelta {
                sign: DeltaSign::Gain,
                amount: Amount::Relative {
                    numerator: 1,
                    denominator: 1,
                    rounding: Rounding::Truncate,
                    read_at: ReadAt::Now,
                },
            },
            target_rule: Some(TARGET_CHARACTER),
        },
    ],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
