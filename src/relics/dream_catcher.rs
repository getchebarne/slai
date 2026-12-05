use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::RewardRollTrigger;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Resting at a rest site also offers a Card reward
// See:
//    - `action.rs`
//    - `process_effect_reward_roll_cards.rs`
pub static DREAM_CATCHER: RelicTemplate = RelicTemplate {
    name: RelicName::DreamCatcher,
    tier: RelicTier::Common,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[EffectTemplate {
        effect_kind: EffectKind::RewardRollCards {
            bundles: 1,
            trigger: RewardRollTrigger::DreamCatcher,
        },
        target_rule: None,
    }],
    effect_templates_counter: &[],
};
