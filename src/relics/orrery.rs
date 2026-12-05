use crate::consts::ORRERY_BUNDLE_COUNT;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::RewardRollTrigger;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// On purchase, stages 5 Card bundles in the shop
// See:
//    - `process_effect_relic_adopt.rs`
pub static ORRERY: RelicTemplate = RelicTemplate {
    name: RelicName::Orrery,
    tier: RelicTier::Shop,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        effect_kind: EffectKind::RewardRollCards {
            bundles: ORRERY_BUNDLE_COUNT as u8,
            trigger: RewardRollTrigger::Orrery,
        },
        target_rule: None,
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
