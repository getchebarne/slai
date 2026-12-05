use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every 3rd reshuffle grants 2 energy; counter persists across combats
// See:
//    - `process_effect_shuffle_relic_hooks.rs`
pub static SUNDIAL: RelicTemplate = RelicTemplate {
    name: RelicName::Sundial,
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
        effect_kind: EffectKind::EnergyDelta {
            sign: DeltaSign::Gain,
            amount: 2,
        },
        target_rule: None,
    }],
};
