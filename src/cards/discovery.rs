use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::effect_discover_select;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardPile;
use crate::types::CardRarity;
use crate::types::CostScope;

pub static DISCOVERY: CardTemplate = make_card_template(
    CardName::Discovery,
    CardKind::Skill,
    CardColor::Colorless,
    CardRarity::Uncommon,
    1,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::CardDiscoverRoll {
                card_kind: None,
                color: CardColor::Green,
                exclude: &[],
                count: 3,
            },
            target_rule: None,
        },
        effect_discover_select(Some(CostScope::Turn), CardPile::Hand, 1, false),
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static DISCOVERY_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    exhaust: false, // Doesn't exhaust
    ..DISCOVERY
};
