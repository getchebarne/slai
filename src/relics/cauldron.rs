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
    effects_combat_start: &[],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[
        EffectTemplate {
            kind: EffectKind::RewardRollPotions {
                count: CAULDRON_POTION_COUNT as u8,
                trigger: RewardRollTrigger::Cauldron,
            },
            target: None,
        },
        EffectTemplate {
            kind: EffectKind::RewardRollCards {
                bundles: 1,
                trigger: RewardRollTrigger::Cauldron,
            },
            target: None,
        },
    ],
    effects_rest: &[],
    effects_counter: &[],
};
