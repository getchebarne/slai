use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::RelicName;
use crate::types::RelicTier;

// The first Attack costing 2+ each turn is played twice; grants Necronomicurse on pickup
// See:
//    - `process_card_play.rs`
//    - `process_effect_relic_adopt.rs`
//    - `process_effect_relic_lose.rs`
pub static NECRONOMICON: RelicTemplate = RelicTemplate {
    name: RelicName::Necronomicon,
    tier: RelicTier::Special,
    counter_init: 0,
    counter_reset: 0,
    effect_templates_combat_start: &[],
    effect_templates_turn_start: &[],
    effect_templates_turn_end: &[],
    effect_templates_combat_end: &[],
    effect_templates_pickup: &[EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Necronomicurse,
            card_pile: CardPile::Deck,
            count: 1,
            upgraded: false,
        },
        target_rule: None,
    }],
    effect_templates_rest: &[],
    effect_templates_counter: &[],
};
