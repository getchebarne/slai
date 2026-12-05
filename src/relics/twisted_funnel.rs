use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::TARGET_MONSTERS_ALL;
use crate::modifier::ModifierKind;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_combat_start.rs`
pub static TWISTED_FUNNEL: RelicTemplate = RelicTemplate {
    name: RelicName::TwistedFunnel,
    tier: RelicTier::Shop,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[EffectTemplate {
        effect_kind: EffectKind::ModifierDelta {
            modifier_kind: ModifierKind::Poison,
            stacks: 4,
        },
        target_rule: Some(TARGET_MONSTERS_ALL),
    }],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
