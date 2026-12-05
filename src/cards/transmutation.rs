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

pub static TRANSMUTATION: CardTemplate = make_card_template(
    CardName::Transmutation,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Rare,
    0,
    CardCostKind::XCost { offset: 0 },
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
            cost_zero: Some(CostScope::Turn),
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
pub static TRANSMUTATION_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = TRANSMUTATION.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::CardAddRandom {
            color: CardColor::Colorless,
            card_kind: None,
            card_pile: CardPile::Hand,
            count: 1,
            cost_zero: Some(CostScope::Turn),
            upgraded: true, // Added Cards are upgraded
            rarity: None,
        };
        effect_templates
    },
    ..TRANSMUTATION
};
