use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// At the start of turn 3 each combat, gain 18 block
// See:
//    - `process_effect_turn_start_character.rs`
pub static CAPTAINS_WHEEL: RelicTemplate = RelicTemplate {
    name: RelicName::CaptainsWheel,
    tier: RelicTier::Rare,
    counter_init: 0,
    counter_reset: 3,
    effects_combat_start: &[],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[],
    effects_rest: &[],
    effects_counter: &[EffectTemplate {
        kind: EffectKind::BlockGain { amount: 18 },
        target: Some(TARGET_CHARACTER),
    }],
};
