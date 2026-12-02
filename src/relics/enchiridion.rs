use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::relics::RelicTemplate;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardPile;
use crate::types::CostScope;
use crate::types::RelicName;
use crate::types::RelicTier;

// Combat start: a random Power lands in hand, costing 0 for the turn
pub static ENCHIRIDION: RelicTemplate = RelicTemplate {
    name: RelicName::Enchiridion,
    tier: RelicTier::Special,
    counter_init: 0,
    counter_reset: 0,
    effects_combat_start: &[EffectTemplate {
        kind: EffectKind::CardAddRandom {
            color: CardColor::Green,
            kind: Some(CardKind::Power),
            card_pile: CardPile::Hand,
            count: 1,
            cost_zero: Some(CostScope::Turn),
            upgraded: false,
            rarity: None,
        },
        target: None,
    }],
    effects_turn_start: &[],
    effects_turn_end: &[],
    effects_combat_end: &[],
    effects_pickup: &[],
    effects_rest: &[],
    effects_counter: &[],
};
