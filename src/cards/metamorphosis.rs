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
use crate::types::CostScope;

pub static METAMORPHOSIS: CardTemplate = make_card_template(
    CardName::Metamorphosis,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Rare,
    2,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::CardAddRandom {
            color: CardColor::Green,
            card_kind: Some(CardKind::Attack),
            card_pile: CardPile::Draw,
            count: 3,
            cost_zero: Some(CostScope::Combat),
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
pub static METAMORPHOSIS_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = METAMORPHOSIS.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::CardAddRandom {
            color: CardColor::Green,
            card_kind: Some(CardKind::Attack),
            card_pile: CardPile::Draw,
            count: 5, // +2 Cards
            cost_zero: Some(CostScope::Combat),
            upgraded: false,
            rarity: None,
        };
        effect_templates
    },
    ..METAMORPHOSIS
};
