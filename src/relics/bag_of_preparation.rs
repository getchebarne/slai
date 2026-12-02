use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_combat_start.rs`
pub static BAG_OF_PREPARATION: RelicTemplate = RelicTemplate {
    name: RelicName::BagOfPreparation,
    tier: RelicTier::Common,
    counter_init: 0,
    counter_reset: 0,
    effects_combat_start: &[EffectTemplate {
        kind: EffectKind::CardDraw { count: 2 },
        target: None,
    }],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[],
    effects_rest: &[],
    effects_counter: &[],
};
