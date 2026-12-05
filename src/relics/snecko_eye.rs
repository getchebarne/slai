use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_turn_start_character.rs` (the +2 hand size)
pub static SNECKO_EYE: RelicTemplate = RelicTemplate {
    name: RelicName::SneckoEye,
    tier: RelicTier::Boss,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[EffectTemplate {
        kind: EffectKind::ModifierDelta {
            kind: ModifierKind::Confusion,
            stacks: 1,
        },
        target: Some(TARGET_CHARACTER),
    }],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
