use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::RewardRollTrigger;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// On pickup, gain Curse of the Bell and a Common, Uncommon and Rare Relic; its Card roll is discarded
// See:
//    - `process_effect_relic_adopt.rs`
pub static CALLING_BELL: RelicTemplate = RelicTemplate {
    name: RelicName::CallingBell,
    tier: RelicTier::Boss,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        effect_kind: EffectKind::RewardRollCards {
            bundles: 1,
            trigger: RewardRollTrigger::CallingBell,
        },
        target_rule: None,
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
