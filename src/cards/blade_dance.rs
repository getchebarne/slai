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

pub static BLADE_DANCE: CardTemplate = make_card_template(
    CardName::BladeDance,
    CardKind::Skill,
    CardColor::Green,
    CardRarity::Common,
    1,
    CardCostKind::Fixed,
    false,
    false,
    false,
    false,
    &[EffectTemplate {
        effect_kind: EffectKind::CardAdd {
            card_name: CardName::Shiv,
            card_pile: CardPile::Hand,
            count: 3,
            upgraded: false,
        },
        target_rule: None,
    }],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded
pub static BLADE_DANCE_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = BLADE_DANCE.effect_templates_play;
        effect_templates[0].effect_kind = EffectKind::CardAdd {
            card_name: CardName::Shiv,
            card_pile: CardPile::Hand,
            count: 4, // +1 shiv
            upgraded: false,
        };
        effect_templates
    },
    ..BLADE_DANCE
};
