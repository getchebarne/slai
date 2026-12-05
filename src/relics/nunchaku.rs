use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::DeltaSign;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every 10th Attack played grants 1 energy; counter persists across turns and combats
// See:
//    - `process_card_play.rs`
pub static NUNCHAKU: RelicTemplate = RelicTemplate {
    name: RelicName::Nunchaku,
    tier: RelicTier::Common,
    counter_init: 0,
    counter_reset: 10,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[EffectTemplate {
        effect_kind: EffectKind::EnergyDelta {
            sign: DeltaSign::Gain,
            amount: 1,
        },
        target_rule: None,
    }],
};
