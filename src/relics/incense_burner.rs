use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every 6th turn start grants 1 Intangible; counter persists across combats
// See:
//    - `process_effect_turn_start_character.rs`
pub static INCENSE_BURNER: RelicTemplate = RelicTemplate {
    name: RelicName::IncenseBurner,
    tier: RelicTier::Rare,
    counter_init: 0,
    counter_reset: 6,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Intangible,
            stacks: 1,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
