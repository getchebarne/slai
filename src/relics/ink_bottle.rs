use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::RelicName;
use crate::types::RelicTier;

// Every 10th Card played draws 1 Card; counter persists across turns and combats
// See:
//    - `process_card_play.rs`
pub static INK_BOTTLE: RelicTemplate = RelicTemplate {
    name: RelicName::InkBottle,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 10,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[],
    effect_templates_rest: &[],
    effect_templates_counter: &[EffectTemplate {
        effect_kind: EffectKind::CardDraw { count: 1 },
        target_rule: None,
    }],
};
