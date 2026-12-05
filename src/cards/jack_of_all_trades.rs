use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::CardRarity;

pub static JACK_OF_ALL_TRADES: CardTemplate = make_card_template(
    CardName::JackOfAllTrades,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    0,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::CardAddRandom {
            color: CardColor::Colorless,
            card_kind: None,
            card_pile: CardPile::Hand,
            count: 1,
            cost_zero: None,
            upgraded: false,
            rarity: None,
        },
        target_rule: None,
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static JACK_OF_ALL_TRADES_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = JACK_OF_ALL_TRADES.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::CardAddRandom {
            color: CardColor::Colorless,
            card_kind: None,
            card_pile: CardPile::Hand,
            count: 2, // +1 Card
            cost_zero: None,
            upgraded: false,
            rarity: None,
        };
        effect_templates
    },
    ..JACK_OF_ALL_TRADES
};
