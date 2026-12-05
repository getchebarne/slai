use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_CHARACTER;
use crate::modifier::ModifierKind;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_card_play.rs`
pub static SHURIKEN: RelicTemplate = RelicTemplate {
    name: RelicName::Shuriken,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 3,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Strength,
            stacks: 1,
        },
        target_rule: Some(TARGET_CHARACTER),
    }],
};
