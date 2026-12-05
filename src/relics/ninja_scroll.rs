use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::RelicName;
use crate::types::RelicTier;

// See:
//    - `process_effect_combat_start.rs`
pub static NINJA_SCROLL: RelicTemplate = RelicTemplate {
    name: RelicName::NinjaScroll,
    tier: RelicTier::Uncommon,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Shiv,
            card_pile: CardPile::Hand,
            count: 3,
            upgraded: false,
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
