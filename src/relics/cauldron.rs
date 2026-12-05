use crate::consts::CAULDRON_POTION_COUNT;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::RewardRollTrigger;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// On purchase, brews 5 Potions staged as a reward over the shop; its Card roll is discarded
// See:
//    - `process_effect_relic_adopt.rs`
pub static CAULDRON: RelicTemplate = RelicTemplate {
    name: RelicName::Cauldron,
    tier: RelicTier::Shop,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[
        EffectTemplate {
            effect_kind: EffectKind::RewardRollPotions {
                count: CAULDRON_POTION_COUNT as u8,
                trigger: RewardRollTrigger::Cauldron,
            },
            target_rule: None,
        },
        EffectTemplate {
            effect_kind: EffectKind::RewardRollCards {
                bundles: 1,
                trigger: RewardRollTrigger::Cauldron,
            },
            target_rule: None,
        },
    ],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
