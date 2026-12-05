use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// At combat start, discard any number of Cards, then draw that many
// See:
//    - `process_effect_gamble.rs`
pub static GAMBLING_CHIP: RelicTemplate = RelicTemplate {
    name: RelicName::GamblingChip,
    tier: RelicTier::Rare,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[EffectTemplate {
        effect_kind: EffectKind::Gamble {
            choose_discards: true,
        },
        target_rule: None,
    }],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
