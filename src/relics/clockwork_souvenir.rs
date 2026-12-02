use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_combat_start.rs`
pub static CLOCKWORK_SOUVENIR: RelicTemplate = RelicTemplate {
    name: RelicName::ClockworkSouvenir,
    tier: RelicTier::Shop,
    counter_init: 0,
    counter_reset: 0,
    effects_combat_start: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Artifact,
            stacks: 1,
        },
        target: Some(TARGET_CHARACTER),
    }],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[],
    effects_rest: &[],
    effects_counter: &[],
};
